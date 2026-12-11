//! Cliente HTTP/SSE exclusivo de `Nexo Oficina.exe` hacia la VPS de la empresa.

use crate::configuracion::{
    cargar_config_oficina, guardar_config_oficina, ruta_preconfig_junto_al_exe,
};
use crate::estado::EstadoOficina;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use futures_util::StreamExt;
use nexo_compartido::autenticacion::{
    RespuestaSesion, SolicitudAccesoOficina, SolicitudLogin, UsuarioPublico,
};
use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use nexo_compartido::proyecto::AppProduccion;
use nexo_compartido::ticket::{
    validar_crear_ticket, ComentarioTicket, CrearComentarioTicketDto, CrearTicketDto,
    DetalleTicket, EventoTiempoReal, FiltrosTickets, Ticket, MAX_ADJUNTOS_POR_TICKET,
    MAX_BYTES_ADJUNTO,
};
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use reqwest::multipart::{Form, Part};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tauri::Emitter;
use tauri_plugin_notification::NotificationExt;

/// Estado de sesión devuelto a la interfaz de oficina.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EstadoSesionOficina {
    pub autenticada: bool,
    pub url_servidor: String,
    pub usuario: Option<UsuarioPublico>,
}

/// Captura codificada en base64 enviada desde la interfaz para subir vía multipart.
#[derive(Debug, Clone, Deserialize)]
pub struct CapturaSubidaDto {
    pub nombre: String,
    pub tipo_mime: String,
    pub datos_base64: String,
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

/// Decodifica y valida tamaño de una captura enviada en base64 (acepta con o sin prefijo DataURL).
pub fn decodificar_captura_base64(dto: &CapturaSubidaDto) -> ResultadoDominio<Vec<u8>> {
    let raw = dto.datos_base64.trim();
    let b64 = raw
        .split_once(",")
        .map(|(_, resto)| resto)
        .unwrap_or(raw)
        .trim();

    if b64.is_empty() {
        return Err(ErrorDominio::Validacion(
            "La captura adjunta está vacía.".into(),
        ));
    }

    let bytes = BASE64.decode(b64).map_err(|_| {
        ErrorDominio::Validacion(format!(
            "No se pudo decodificar la captura '{}'.",
            dto.nombre
        ))
    })?;

    if bytes.is_empty() || bytes.len() > MAX_BYTES_ADJUNTO {
        return Err(ErrorDominio::Validacion(format!(
            "La captura '{}' supera el límite de 8 MB.",
            dto.nombre
        )));
    }

    Ok(bytes)
}

/// Comprueba conectividad básica con `GET /api/salud`.
pub async fn probar_salud_vps(http: &reqwest::Client, url_servidor: &str) -> ResultadoDominio<()> {
    let base = url_servidor.trim().trim_end_matches('/');
    if base.is_empty() {
        return Err(ErrorDominio::Validacion(
            "Ingresa la dirección del servidor de la empresa.".into(),
        ));
    }

    let resp = http
        .get(format!("{base}/api/salud"))
        .timeout(Duration::from_secs(6))
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("No se pudo contactar al servidor: {e}")))?;

    if !resp.status().is_success() {
        return Err(ErrorDominio::Externo(format!(
            "El servidor respondió con estado {}.",
            resp.status()
        )));
    }
    Ok(())
}

/// Inicia sesión con usuario y contraseña de oficina.
pub async fn login_cuenta_oficina(
    estado: &EstadoOficina,
    url_servidor: &str,
    usuario: &str,
    contrasena: &str,
) -> ResultadoDominio<EstadoSesionOficina> {
    let base = url_servidor.trim().trim_end_matches('/').to_string();
    if base.is_empty() {
        return Err(ErrorDominio::Validacion(
            "La URL del servidor es obligatoria.".into(),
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
        .map_err(|e| ErrorDominio::Externo(format!("No se pudo conectar al servidor: {e}")))?;

    if !resp.status().is_success() {
        return Err(extraer_error_http(resp, "No se pudo iniciar sesión").await);
    }

    let sesion: RespuestaSesion = resp
        .json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Respuesta inválida del servidor: {e}")))?;

    guardar_sesion_en_estado_y_config(estado, base, sesion, true).await
}

/// Inicia sesión usando la clave compartida de oficina + nombre y área.
pub async fn acceso_rapido_oficina(
    estado: &EstadoOficina,
    url_servidor: &str,
    clave_oficina: &str,
    nombre_mostrar: &str,
    area: &str,
) -> ResultadoDominio<EstadoSesionOficina> {
    let base = url_servidor.trim().trim_end_matches('/').to_string();
    if base.is_empty() {
        return Err(ErrorDominio::Validacion(
            "La URL del servidor es obligatoria.".into(),
        ));
    }

    let resp = estado
        .http
        .post(format!("{base}/api/auth/acceso-oficina"))
        .json(&SolicitudAccesoOficina {
            clave_oficina: clave_oficina.trim().to_string(),
            nombre_mostrar: nombre_mostrar.trim().to_string(),
            area: area.trim().to_string(),
        })
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("No se pudo conectar al servidor: {e}")))?;

    if !resp.status().is_success() {
        return Err(extraer_error_http(resp, "Acceso denegado").await);
    }

    let sesion: RespuestaSesion = resp
        .json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Respuesta inválida del servidor: {e}")))?;

    guardar_sesion_en_estado_y_config(estado, base, sesion, false).await
}

async fn guardar_sesion_en_estado_y_config(
    estado: &EstadoOficina,
    url_base: String,
    sesion: RespuestaSesion,
    es_cuenta_individual: bool,
) -> ResultadoDominio<EstadoSesionOficina> {
    let pre = ruta_preconfig_junto_al_exe();
    let mut cfg = cargar_config_oficina(&estado.ruta_datos, pre.as_deref());
    cfg.url_servidor = url_base.clone();
    if es_cuenta_individual {
        cfg.ultimo_usuario = sesion.usuario.usuario.clone();
    }
    cfg.ultimo_nombre = sesion.usuario.nombre_mostrar.clone();
    cfg.ultima_area = sesion.usuario.area.clone();
    let _ = guardar_config_oficina(&estado.ruta_datos, &cfg);

    {
        let mut guard = estado.sesion.write().await;
        guard.token = Some(sesion.token);
        guard.usuario = Some(sesion.usuario.clone());
        guard.url_servidor = Some(url_base.clone());
    }

    Ok(EstadoSesionOficina {
        autenticada: true,
        url_servidor: url_base,
        usuario: Some(sesion.usuario),
    })
}

/// Cierra la sesión actual de oficina.
pub async fn cerrar_sesion(estado: &EstadoOficina) -> EstadoSesionOficina {
    let pre = ruta_preconfig_junto_al_exe();
    let cfg = cargar_config_oficina(&estado.ruta_datos, pre.as_deref());
    let mut guard = estado.sesion.write().await;
    guard.token = None;
    guard.usuario = None;
    guard.url_servidor = None;

    EstadoSesionOficina {
        autenticada: false,
        url_servidor: cfg.url_servidor,
        usuario: None,
    }
}

/// Devuelve el estado actual de autenticación de la aplicación de oficina.
pub async fn obtener_estado_sesion(estado: &EstadoOficina) -> EstadoSesionOficina {
    let pre = ruta_preconfig_junto_al_exe();
    let cfg = cargar_config_oficina(&estado.ruta_datos, pre.as_deref());
    let guard = estado.sesion.read().await;

    if let (Some(_), Some(u), Some(url)) = (&guard.token, &guard.usuario, &guard.url_servidor) {
        EstadoSesionOficina {
            autenticada: true,
            url_servidor: url.clone(),
            usuario: Some(u.clone()),
        }
    } else {
        EstadoSesionOficina {
            autenticada: false,
            url_servidor: cfg.url_servidor,
            usuario: None,
        }
    }
}

async fn contexto_autenticado(estado: &EstadoOficina) -> ResultadoDominio<(String, String)> {
    let guard = estado.sesion.read().await;
    match (&guard.url_servidor, &guard.token) {
        (Some(url), Some(tok)) => Ok((url.clone(), tok.clone())),
        _ => Err(ErrorDominio::NoAutorizado(
            "Inicia sesión para conectarte con el servidor de la empresa.".into(),
        )),
    }
}

/// Obtiene el catálogo de aplicaciones en producción disponibles para la oficina.
pub async fn listar_apps_produccion(
    estado: &EstadoOficina,
) -> ResultadoDominio<Vec<AppProduccion>> {
    let (url, token) = contexto_autenticado(estado).await?;
    let resp = estado
        .http
        .get(format!("{url}/api/oficina/apps"))
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al cargar aplicaciones: {e}")))?;

    if !resp.status().is_success() {
        return Err(extraer_error_http(resp, "No se pudo obtener el catálogo").await);
    }

    resp.json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Respuesta inválida del servidor: {e}")))
}

/// Lista los tickets desde la VPS aplicando filtros opcionales.
pub async fn listar_tickets(
    estado: &EstadoOficina,
    filtros: &FiltrosTickets,
) -> ResultadoDominio<Vec<Ticket>> {
    let (url, token) = contexto_autenticado(estado).await?;
    let mut query: Vec<(&str, String)> = Vec::new();
    if let Some(app) = filtros
        .app_clave_sync
        .as_deref()
        .filter(|s| !s.trim().is_empty())
    {
        query.push(("app_clave_sync", app.trim().to_string()));
    }
    if let Some(est) = filtros.estado {
        query.push(("estado", est.como_str().to_string()));
    }
    if let Some(tipo) = filtros.tipo {
        query.push(("tipo", tipo.como_str().to_string()));
    }
    if let Some(prio) = filtros.prioridad {
        query.push(("prioridad", prio.como_str().to_string()));
    }

    let resp = estado
        .http
        .get(format!("{url}/api/tickets"))
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .query(&query)
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al listar tickets: {e}")))?;

    if !resp.status().is_success() {
        return Err(extraer_error_http(resp, "No se pudo consultar tickets").await);
    }

    resp.json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Respuesta inválida del servidor: {e}")))
}

/// Obtiene el detalle completo de un ticket con sus adjuntos y comentarios.
pub async fn obtener_detalle_ticket(
    estado: &EstadoOficina,
    ticket_id: i64,
) -> ResultadoDominio<DetalleTicket> {
    let (url, token) = contexto_autenticado(estado).await?;
    let resp = estado
        .http
        .get(format!("{url}/api/tickets/{ticket_id}"))
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Error al obtener ticket: {e}")))?;

    if !resp.status().is_success() {
        return Err(extraer_error_http(resp, "No se pudo cargar el ticket").await);
    }

    resp.json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Respuesta inválida del servidor: {e}")))
}

/// Envía un ticket nuevo con hasta 5 capturas de pantalla mediante `multipart/form-data`.
pub async fn crear_ticket_con_capturas(
    estado: &EstadoOficina,
    dto: &CrearTicketDto,
    capturas: Vec<CapturaSubidaDto>,
) -> ResultadoDominio<DetalleTicket> {
    validar_crear_ticket(dto)?;
    if capturas.len() > MAX_ADJUNTOS_POR_TICKET {
        return Err(ErrorDominio::Validacion(format!(
            "Máximo {MAX_ADJUNTOS_POR_TICKET} capturas por ticket."
        )));
    }

    let (url, token) = contexto_autenticado(estado).await?;
    let json_datos = serde_json::to_string(dto)
        .map_err(|e| ErrorDominio::Interno(format!("No se pudo serializar el ticket: {e}")))?;

    let mut form = Form::new().text("datos", json_datos);
    for cap in capturas {
        let bytes = decodificar_captura_base64(&cap)?;
        let mime = if cap.tipo_mime.trim().is_empty() {
            "image/png".to_string()
        } else {
            cap.tipo_mime.trim().to_string()
        };
        let nombre = if cap.nombre.trim().is_empty() {
            "captura.png".to_string()
        } else {
            cap.nombre.trim().to_string()
        };

        let parte = Part::bytes(bytes)
            .file_name(nombre)
            .mime_str(&mime)
            .map_err(|_| ErrorDominio::Validacion("Tipo MIME de captura inválido.".into()))?;
        form = form.part("capturas", parte);
    }

    let resp = estado
        .http
        .post(format!("{url}/api/tickets"))
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .multipart(form)
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("No se pudo enviar el ticket: {e}")))?;

    if !resp.status().is_success() {
        return Err(extraer_error_http(resp, "No se pudo crear el ticket").await);
    }

    resp.json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Respuesta inválida del servidor: {e}")))
}

/// Agrega un comentario de seguimiento desde la oficina al hilo de un ticket.
pub async fn comentar_ticket(
    estado: &EstadoOficina,
    ticket_id: i64,
    mensaje: &str,
) -> ResultadoDominio<ComentarioTicket> {
    let (url, token) = contexto_autenticado(estado).await?;
    let resp = estado
        .http
        .post(format!("{url}/api/tickets/{ticket_id}/comentarios"))
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .json(&CrearComentarioTicketDto {
            mensaje: mensaje.trim().to_string(),
        })
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("No se pudo enviar el mensaje: {e}")))?;

    if !resp.status().is_success() {
        return Err(extraer_error_http(resp, "No se pudo enviar el comentario").await);
    }

    resp.json()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("Respuesta inválida del servidor: {e}")))
}

/// Descarga una captura adjunta desde la VPS y la convierte a DataURL base64 para el WebView.
pub async fn obtener_captura_data_url(
    estado: &EstadoOficina,
    adjunto_id: i64,
) -> ResultadoDominio<String> {
    let (url, token) = contexto_autenticado(estado).await?;
    let resp = estado
        .http
        .get(format!("{url}/api/adjuntos/{adjunto_id}"))
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| ErrorDominio::Externo(format!("No se pudo cargar la imagen: {e}")))?;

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

/// Suscribe a eventos en tiempo real SSE mientras haya sesión de oficina activa.
pub fn iniciar_escucha_sse(app: tauri::AppHandle, estado: EstadoOficina) {
    tauri::async_runtime::spawn(async move {
        let Ok(cliente_sse) = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(6))
            .user_agent("Nexo-Oficina-SSE/0.1.0")
            .build()
        else {
            return;
        };

        loop {
            let Ok((url, token)) = contexto_autenticado(&estado).await else {
                tokio::time::sleep(Duration::from_secs(4)).await;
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
                if contexto_autenticado(&estado).await.is_err() {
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
                let _ = app.emit("nexo-oficina://evento-vps", &evento);
                match evento {
                    EventoTiempoReal::TicketActualizado { codigo, .. } => {
                        let _ = app
                            .notification()
                            .builder()
                            .title(format!("Actualización en ticket {codigo}"))
                            .body("El equipo de desarrollo actualizó el estado de tu ticket.")
                            .show();
                    }
                    EventoTiempoReal::ComentarioCreado { autor_nombre, .. } => {
                        let _ = app
                            .notification()
                            .builder()
                            .title("Nueva respuesta en tu ticket")
                            .body(format!("{autor_nombre} escribió un comentario."))
                            .show();
                    }
                    _ => {}
                }
            }
        }
    }
}
