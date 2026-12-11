//! Cliente HTTP/SSE para sincronización selectiva con la VPS y gestión de tickets offline-first.

use crate::bd::{ajustes, cache_tickets, proyectos};
use crate::estado::EstadoLocal;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use futures_util::StreamExt;
use nexo_compartido::autenticacion::{
    ActualizarUsuarioOficinaDto, CrearUsuarioOficinaDto, RespuestaSesion, RolUsuario,
    SolicitudLogin, UsuarioPublico,
};
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use nexo_compartido::proyecto::{Proyecto, SincronizarAppProduccionDto};
use nexo_compartido::ticket::{
    ActualizarTicketAdminDto, ComentarioTicket, CrearComentarioTicketDto, DetalleTicket,
    EventoTiempoReal, FiltrosTickets, Ticket,
};
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tauri::Emitter;
use tauri_plugin_notification::NotificationExt;

/// Estado actual de la conexión entre `Nexo.exe` y el servidor VPS.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EstadoConexionVps {
    pub habilitada: bool,
    pub conectada: bool,
    pub url_servidor: String,
    pub usuario: Option<String>,
    pub rol: Option<RolUsuario>,
    pub mensaje: String,
}

/// Resultado de una sincronización manual o automática de aplicaciones en producción.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResultadoSincronizacion {
    pub sincronizados: usize,
    pub desactivados: usize,
    pub errores: Vec<String>,
}

/// Lista de tickets acompañada de un indicador de si se obtuvo en vivo o desde caché offline.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RespuestaTicketsOficina {
    pub desde_cache: bool,
    pub tickets: Vec<Ticket>,
}

#[derive(Debug, Deserialize)]
struct CuerpoErrorServidor {
    mensaje: Option<String>,
}

async fn extraer_error_http(resp: reqwest::Response, contexto: &str) -> ErrorDominio {
    let status = resp.status();
    let cuerpo = resp.text().await.unwrap_or_default();
    let msg = serde_json::from_str::<CuerpoErrorServidor>(&cuerpo)
        .ok()
        .and_then(|c| c.mensaje)
        .filter(|m| !m.trim().is_empty())
        .unwrap_or_else(|| format!("{contexto} ({status})"));

    match status.as_u16() {
        400 => ErrorDominio::Validacion(msg),
        401 => ErrorDominio::NoAutorizado(msg),
        403 => ErrorDominio::Prohibido(msg),
        404 => ErrorDominio::NoEncontrado(msg),
        409 => ErrorDominio::Conflicto(msg),
        _ => ErrorDominio::Externo(msg),
    }
}

/// Verifica si la URL de la VPS responde en `/api/salud`.
pub async fn probar_salud_vps(http: &reqwest::Client, url_servidor: &str) -> ResultadoDominio<()> {
    let base = url_servidor.trim().trim_end_matches('/');
    if base.is_empty() {
        return Err(ErrorDominio::Validacion(
            "Ingresa la URL del servidor VPS.".into(),
        ));
    }

    let resp = http
        .get(format!("{base}/api/salud"))
        .timeout(Duration::from_secs(6))
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("No se pudo conectar con la VPS: {e}")))?;

    if !resp.status().is_success() {
        return Err(ErrorDominio::Externo(format!(
            "El servidor VPS respondió con estado {}.",
            resp.status()
        )));
    }
    Ok(())
}

/// Inicia sesión como administrador en la VPS, guarda la URL y sincroniza apps pendientes.
pub async fn iniciar_sesion_vps(
    estado: &EstadoLocal,
    url_servidor: &str,
    usuario: &str,
    contrasena: &str,
) -> ResultadoDominio<EstadoConexionVps> {
    let base = url_servidor.trim().trim_end_matches('/').to_string();
    if base.is_empty() {
        return Err(ErrorDominio::Validacion(
            "La URL del servidor VPS es obligatoria.".into(),
        ));
    }

    let resp = estado
        .http
        .post(format!("{base}/api/auth/login"))
        .json(&SolicitudLogin {
            usuario: usuario.trim().to_string(),
            contrasena: contrasena.to_string(),
        })
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al conectar con la VPS: {e}")))?;

    if !resp.status().is_success() {
        return Err(extraer_error_http(resp, "No se pudo iniciar sesión en la VPS").await);
    }

    let sesion: RespuestaSesion = resp
        .json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Respuesta inválida de la VPS: {e}")))?;

    if sesion.usuario.rol != RolUsuario::Administrador {
        return Err(ErrorDominio::Prohibido(
            "Debes iniciar sesión con una cuenta de rol administrador.".into(),
        ));
    }

    let mut cfg = ajustes::obtener_config_vps(&estado.bd).await?;
    cfg.url_servidor = base.clone();
    cfg.habilitada = true;
    cfg.usuario_admin = sesion.usuario.usuario.clone();
    ajustes::guardar_config_vps(&estado.bd, &cfg).await?;

    {
        let mut guard = estado.sesion_vps.write().await;
        guard.token = Some(sesion.token);
        guard.usuario = Some(sesion.usuario.clone());
        guard.url_conectada = Some(base.clone());
    }

    let _ = sincronizar_todos_pendientes(estado).await;

    Ok(EstadoConexionVps {
        habilitada: true,
        conectada: true,
        url_servidor: base,
        usuario: Some(sesion.usuario.usuario),
        rol: Some(sesion.usuario.rol),
        mensaje: "Conectado a la VPS.".into(),
    })
}

/// Cierra la sesión actual de la VPS en memoria sin borrar proyectos ni caché offline.
pub async fn cerrar_sesion_vps(estado: &EstadoLocal) -> EstadoConexionVps {
    let cfg = ajustes::obtener_config_vps(&estado.bd)
        .await
        .unwrap_or_default();
    let mut guard = estado.sesion_vps.write().await;
    guard.token = None;
    guard.usuario = None;
    guard.url_conectada = None;

    EstadoConexionVps {
        habilitada: cfg.habilitada,
        conectada: false,
        url_servidor: cfg.url_servidor,
        usuario: None,
        rol: None,
        mensaje: "Modo offline activo.".into(),
    }
}

/// Devuelve el estado actual de conexión a la VPS.
pub async fn obtener_estado_conexion(estado: &EstadoLocal) -> EstadoConexionVps {
    let cfg = ajustes::obtener_config_vps(&estado.bd)
        .await
        .unwrap_or_default();
    let guard = estado.sesion_vps.read().await;

    if let (Some(_), Some(usuario), Some(url)) =
        (&guard.token, &guard.usuario, &guard.url_conectada)
    {
        EstadoConexionVps {
            habilitada: cfg.habilitada,
            conectada: true,
            url_servidor: url.clone(),
            usuario: Some(usuario.usuario.clone()),
            rol: Some(usuario.rol),
            mensaje: "Conectado a la VPS.".into(),
        }
    } else {
        EstadoConexionVps {
            habilitada: cfg.habilitada,
            conectada: false,
            url_servidor: cfg.url_servidor,
            usuario: None,
            rol: None,
            mensaje: if cfg.habilitada {
                "Sin sesión activa en la VPS (trabajando offline).".into()
            } else {
                "Modo personal offline.".into()
            },
        }
    }
}

async fn obtener_contexto_activo(estado: &EstadoLocal) -> Option<(String, String)> {
    let guard = estado.sesion_vps.read().await;
    match (&guard.url_conectada, &guard.token) {
        (Some(url), Some(tok)) => Some((url.clone(), tok.clone())),
        _ => None,
    }
}

/// Sincroniza un proyecto específico hacia la VPS si hay sesión activa (sin bloquear si está offline).
pub async fn sincronizar_proyecto(
    estado: &EstadoLocal,
    proyecto: &Proyecto,
) -> ResultadoDominio<()> {
    let Some((url, token)) = obtener_contexto_activo(estado).await else {
        return Ok(());
    };

    if proyecto.es_publicable_en_oficina() {
        let dto = SincronizarAppProduccionDto {
            nombre: proyecto.nombre.clone(),
            descripcion: proyecto.descripcion.clone(),
            version: proyecto.version.clone(),
            url_produccion: proyecto.url_produccion.clone(),
            repositorio_github: proyecto.repositorio_github.clone(),
            activa: true,
        };
        let resp = estado
            .http
            .put(format!("{url}/api/admin/apps/{}", proyecto.clave_sync))
            .header(AUTHORIZATION, format!("Bearer {token}"))
            .json(&dto)
            .send()
            .await
            .map_err(|e| ErrorDominio::Externo(format!("Error al sincronizar app en VPS: {e}")))?;

        if !resp.status().is_success() {
            return Err(extraer_error_http(resp, "No se pudo publicar la app en la VPS").await);
        }
    } else {
        let resp = estado
            .http
            .delete(format!("{url}/api/admin/apps/{}", proyecto.clave_sync))
            .header(AUTHORIZATION, format!("Bearer {token}"))
            .send()
            .await
            .map_err(|e| ErrorDominio::Externo(format!("Error al retirar app de VPS: {e}")))?;

        if !resp.status().is_success() && resp.status().as_u16() != 404 {
            return Err(extraer_error_http(resp, "Error al desactivar app en VPS").await);
        }
    }

    proyectos::marcar_sincronizado(&estado.bd, proyecto.id).await?;
    Ok(())
}

/// Retira una aplicación eliminada localmente del catálogo de la VPS si hay sesión activa.
pub async fn desactivar_proyecto_eliminado(estado: &EstadoLocal, clave_sync: &str) {
    let Some((url, token)) = obtener_contexto_activo(estado).await else {
        return;
    };
    let _ = estado
        .http
        .delete(format!("{url}/api/admin/apps/{clave_sync}"))
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .send()
        .await;
}

/// Sincroniza todos los proyectos publicados o pendientes hacia la VPS.
pub async fn sincronizar_todos_pendientes(
    estado: &EstadoLocal,
) -> ResultadoDominio<ResultadoSincronizacion> {
    if obtener_contexto_activo(estado).await.is_none() {
        return Err(ErrorDominio::NoAutorizado(
            "Inicia sesión en la VPS para sincronizar.".into(),
        ));
    }

    let lista = proyectos::listar_para_sincronizar(&estado.bd).await?;
    let mut res = ResultadoSincronizacion::default();

    for p in lista {
        let es_pub = p.es_publicable_en_oficina();
        match sincronizar_proyecto(estado, &p).await {
            Ok(()) => {
                if es_pub {
                    res.sincronizados += 1;
                } else {
                    res.desactivados += 1;
                }
            }
            Err(err) => res.errores.push(format!("{}: {err}", p.nombre)),
        }
    }

    Ok(res)
}

/// Lista tickets desde la VPS y actualiza caché local; si está offline devuelve caché local.
pub async fn listar_tickets_oficina(
    estado: &EstadoLocal,
    filtros: &FiltrosTickets,
) -> ResultadoDominio<RespuestaTicketsOficina> {
    if let Some((url, token)) = obtener_contexto_activo(estado).await {
        let mut query_params: Vec<(&str, String)> = Vec::new();
        if let Some(app) = filtros
            .app_clave_sync
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            query_params.push(("app_clave_sync", app.trim().to_string()));
        }
        if let Some(est) = filtros.estado {
            query_params.push(("estado", est.como_str().to_string()));
        }
        if let Some(tipo) = filtros.tipo {
            query_params.push(("tipo", tipo.como_str().to_string()));
        }
        if let Some(prio) = filtros.prioridad {
            query_params.push(("prioridad", prio.como_str().to_string()));
        }

        if let Ok(resp) = estado
            .http
            .get(format!("{url}/api/tickets"))
            .header(AUTHORIZATION, format!("Bearer {token}"))
            .query(&query_params)
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(tickets) = resp.json::<Vec<Ticket>>().await {
                    let _ = cache_tickets::guardar_lista_tickets(&estado.bd, &tickets).await;
                    return Ok(RespuestaTicketsOficina {
                        desde_cache: false,
                        tickets,
                    });
                }
            }
        }
    }

    let locales = cache_tickets::listar_tickets_cache(&estado.bd, filtros).await?;
    Ok(RespuestaTicketsOficina {
        desde_cache: true,
        tickets: locales,
    })
}

/// Obtiene el detalle de un ticket (en vivo si hay conexión, si no desde caché local).
pub async fn obtener_detalle_ticket(
    estado: &EstadoLocal,
    id: i64,
) -> ResultadoDominio<DetalleTicket> {
    if let Some((url, token)) = obtener_contexto_activo(estado).await {
        if let Ok(resp) = estado
            .http
            .get(format!("{url}/api/tickets/{id}"))
            .header(AUTHORIZATION, format!("Bearer {token}"))
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(detalle) = resp.json::<DetalleTicket>().await {
                    let _ = cache_tickets::guardar_detalle_ticket(&estado.bd, &detalle).await;
                    return Ok(detalle);
                }
            }
        }
    }

    cache_tickets::obtener_detalle_cache(&estado.bd, id)
        .await?
        .ok_or_else(|| {
            ErrorDominio::NoEncontrado(
                "No se encontró el ticket en la caché local y no hay conexión con la VPS.".into(),
            )
        })
}

/// Descarga una captura autenticada de la VPS y la devuelve como DataURL base64 para el WebView.
pub async fn obtener_captura_data_url(
    estado: &EstadoLocal,
    adjunto_id: i64,
) -> ResultadoDominio<String> {
    let Some((url, token)) = obtener_contexto_activo(estado).await else {
        return Err(ErrorDominio::NoAutorizado(
            "Conéctate a la VPS para descargar la captura.".into(),
        ));
    };

    let resp = estado
        .http
        .get(format!("{url}/api/adjuntos/{adjunto_id}"))
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al descargar captura: {e}")))?;

    if !resp.status().is_success() {
        return Err(extraer_error_http(resp, "No se pudo descargar la captura").await);
    }

    let mime = resp
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("image/png")
        .to_string();
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al leer imagen: {e}")))?;

    Ok(format!("data:{mime};base64,{}", BASE64.encode(bytes)))
}

/// Actualiza estado, prioridad o vínculo GitHub Issue de un ticket en la VPS.
pub async fn actualizar_ticket(
    estado: &EstadoLocal,
    ticket_id: i64,
    dto: &ActualizarTicketAdminDto,
) -> ResultadoDominio<Ticket> {
    let Some((url, token)) = obtener_contexto_activo(estado).await else {
        return Err(ErrorDominio::NoAutorizado(
            "Debes estar conectado a la VPS para actualizar el ticket.".into(),
        ));
    };

    let resp = estado
        .http
        .patch(format!("{url}/api/admin/tickets/{ticket_id}"))
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .json(dto)
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al actualizar ticket en VPS: {e}")))?;

    if !resp.status().is_success() {
        return Err(extraer_error_http(resp, "No se pudo actualizar el ticket").await);
    }

    let actualizado: Ticket = resp
        .json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Respuesta inválida de VPS: {e}")))?;

    let _ =
        cache_tickets::guardar_lista_tickets(&estado.bd, std::slice::from_ref(&actualizado)).await;
    Ok(actualizado)
}

/// Envía una respuesta del desarrollador al hilo de comentarios del ticket en la VPS.
pub async fn comentar_ticket(
    estado: &EstadoLocal,
    ticket_id: i64,
    mensaje: &str,
) -> ResultadoDominio<ComentarioTicket> {
    let Some((url, token)) = obtener_contexto_activo(estado).await else {
        return Err(ErrorDominio::NoAutorizado(
            "Debes estar conectado a la VPS para responder al ticket.".into(),
        ));
    };

    let resp = estado
        .http
        .post(format!("{url}/api/tickets/{ticket_id}/comentarios"))
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .json(&CrearComentarioTicketDto {
            mensaje: mensaje.trim().to_string(),
        })
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al enviar comentario a VPS: {e}")))?;

    if !resp.status().is_success() {
        return Err(extraer_error_http(resp, "No se pudo enviar el comentario").await);
    }

    resp.json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Respuesta inválida de VPS: {e}")))
}

/// Lista usuarios de oficina registrados en la VPS.
pub async fn listar_usuarios_oficina(
    estado: &EstadoLocal,
) -> ResultadoDominio<Vec<UsuarioPublico>> {
    let Some((url, token)) = obtener_contexto_activo(estado).await else {
        return Err(ErrorDominio::NoAutorizado(
            "Inicia sesión en la VPS para gestionar usuarios de oficina.".into(),
        ));
    };

    let resp = estado
        .http
        .get(format!("{url}/api/admin/usuarios"))
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al listar usuarios en VPS: {e}")))?;

    if !resp.status().is_success() {
        return Err(extraer_error_http(resp, "No se pudo listar usuarios").await);
    }

    resp.json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Respuesta inválida de VPS: {e}")))
}

/// Crea una cuenta de oficina en la VPS.
pub async fn crear_usuario_oficina(
    estado: &EstadoLocal,
    dto: &CrearUsuarioOficinaDto,
) -> ResultadoDominio<UsuarioPublico> {
    let Some((url, token)) = obtener_contexto_activo(estado).await else {
        return Err(ErrorDominio::NoAutorizado(
            "Inicia sesión en la VPS para crear usuarios de oficina.".into(),
        ));
    };

    let resp = estado
        .http
        .post(format!("{url}/api/admin/usuarios"))
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .json(dto)
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al crear usuario en VPS: {e}")))?;

    if !resp.status().is_success() {
        return Err(extraer_error_http(resp, "No se pudo crear usuario").await);
    }

    resp.json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Respuesta inválida de VPS: {e}")))
}

/// Actualiza o desactiva una cuenta de oficina en la VPS.
pub async fn actualizar_usuario_oficina(
    estado: &EstadoLocal,
    usuario_id: i64,
    dto: &ActualizarUsuarioOficinaDto,
) -> ResultadoDominio<UsuarioPublico> {
    let Some((url, token)) = obtener_contexto_activo(estado).await else {
        return Err(ErrorDominio::NoAutorizado(
            "Inicia sesión en la VPS para modificar usuarios de oficina.".into(),
        ));
    };

    let resp = estado
        .http
        .patch(format!("{url}/api/admin/usuarios/{usuario_id}"))
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .json(dto)
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al actualizar usuario en VPS: {e}")))?;

    if !resp.status().is_success() {
        return Err(extraer_error_http(resp, "No se pudo actualizar usuario").await);
    }

    resp.json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Respuesta inválida de VPS: {e}")))
}

/// Escucha eventos SSE en segundo plano mientras haya sesión activa en la VPS.
pub fn iniciar_escucha_sse(app: tauri::AppHandle, estado: EstadoLocal) {
    tauri::async_runtime::spawn(async move {
        let Ok(cliente_sse) = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(6))
            .user_agent("Nexo-SSE/0.1.0")
            .build()
        else {
            return;
        };

        loop {
            let Some((url, token)) = obtener_contexto_activo(&estado).await else {
                tokio::time::sleep(Duration::from_secs(5)).await;
                continue;
            };

            let Ok(resp) = cliente_sse
                .get(format!("{url}/api/eventos"))
                .header(AUTHORIZATION, format!("Bearer {token}"))
                .send()
                .await
            else {
                tokio::time::sleep(Duration::from_secs(8)).await;
                continue;
            };

            if !resp.status().is_success() {
                tokio::time::sleep(Duration::from_secs(10)).await;
                continue;
            }

            let mut flujo = resp.bytes_stream();
            let mut buffer = String::new();

            while let Some(Ok(trozo)) = flujo.next().await {
                if obtener_contexto_activo(&estado).await.is_none() {
                    break;
                }
                buffer.push_str(&String::from_utf8_lossy(&trozo));

                while let Some(pos) = buffer.find("\n\n") {
                    let bloque = buffer[..pos].to_string();
                    buffer.drain(..pos + 2);
                    procesar_bloque_sse(&app, &bloque);
                }
            }

            tokio::time::sleep(Duration::from_secs(4)).await;
        }
    });
}

fn procesar_bloque_sse(app: &tauri::AppHandle, bloque: &str) {
    for linea in bloque.lines() {
        if let Some(dato) = linea.strip_prefix("data:") {
            let limpio = dato.trim();
            if let Ok(evento) = serde_json::from_str::<EventoTiempoReal>(limpio) {
                let _ = app.emit("nexo://evento-vps", &evento);
                if let EventoTiempoReal::TicketCreado { codigo, titulo, .. } = evento {
                    let _ = app
                        .notification()
                        .builder()
                        .title(format!("Nuevo ticket de oficina ({codigo})"))
                        .body(titulo)
                        .show();
                }
            }
        }
    }
}
