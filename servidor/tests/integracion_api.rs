//! Pruebas de integración HTTP end-to-end para `nexo-servidor`.

use axum::body::Body;
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use nexo_compartido::autenticacion::{
    ActualizarUsuarioOficinaDto, CrearUsuarioOficinaDto, RespuestaSesion, RolUsuario,
    SolicitudAccesoOficina, SolicitudLogin, UsuarioPublico,
};
use nexo_compartido::proyecto::{AppProduccion, SincronizarAppProduccionDto};
use nexo_compartido::ticket::{
    ActualizarTicketAdminDto, ComentarioTicket, CrearComentarioTicketDto, DetalleTicket,
    EstadoTicket,
};
use nexo_servidor::configuracion::ConfiguracionServidor;
use nexo_servidor::estado::inicializar_estado;
use serde_json::Value;
use tempfile::TempDir;
use tower::ServiceExt;

struct EntornoPrueba {
    _dir: TempDir,
    app: Router,
}

async fn preparar_entorno(adjuntos_publicos: bool) -> EntornoPrueba {
    let dir = tempfile::tempdir().expect("crear directorio temporal");
    let config = ConfiguracionServidor {
        host: "127.0.0.1".into(),
        puerto: 0,
        ruta_bd: dir.path().join("nexo_test.db"),
        ruta_adjuntos: dir.path().join("adjuntos"),
        jwt_secreto: "secreto-super-largo-para-pruebas-nexo-123".into(),
        jwt_horas: 24,
        admin_usuario: "admin".into(),
        admin_contrasena: Some("AdminClave2026!".into()),
        admin_nombre: "Jota Dev".into(),
        clave_oficina: Some("OFICINA-2026".into()),
        adjuntos_publicos,
        cors_origenes: vec![],
    };

    let estado = inicializar_estado(config)
        .await
        .expect("inicializar estado de pruebas");
    let app = nexo_servidor::construir_aplicacion(estado);
    EntornoPrueba { _dir: dir, app }
}

async fn leer_json<T: serde::de::DeserializeOwned>(respuesta: axum::response::Response) -> T {
    let bytes = respuesta
        .into_body()
        .collect()
        .await
        .expect("leer cuerpo HTTP")
        .to_bytes();
    serde_json::from_slice(&bytes).expect("deserializar JSON de respuesta")
}

async fn login_admin(app: &Router) -> String {
    let cuerpo = serde_json::to_vec(&SolicitudLogin {
        usuario: "admin".into(),
        contrasena: "AdminClave2026!".into(),
    })
    .unwrap();

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/auth/login")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(cuerpo))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let sesion: RespuestaSesion = leer_json(resp).await;
    assert_eq!(sesion.usuario.rol, RolUsuario::Administrador);
    sesion.token
}

fn construir_multipart_ticket(
    boundary: &str,
    campos: &[(&str, &str)],
    archivo: Option<(&str, &str, &[u8])>,
) -> Vec<u8> {
    let mut cuerpo = Vec::new();
    for (nombre, valor) in campos {
        cuerpo.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"{nombre}\"\r\n\r\n{valor}\r\n"
            )
            .as_bytes(),
        );
    }

    if let Some((nombre_archivo, mime, bytes)) = archivo {
        cuerpo.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"captura\"; filename=\"{nombre_archivo}\"\r\nContent-Type: {mime}\r\n\r\n"
            )
            .as_bytes(),
        );
        cuerpo.extend_from_slice(bytes);
        cuerpo.extend_from_slice(b"\r\n");
    }

    cuerpo.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    cuerpo
}

#[tokio::test]
async fn salud_responde_ok() {
    let ent = preparar_entorno(false).await;
    let resp = ent
        .app
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/salud")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::OK);
    let json: Value = leer_json(resp).await;
    assert_eq!(json["estado"], "ok");
    assert_eq!(json["servicio"], "nexo-servidor");
}

#[tokio::test]
async fn autenticacion_y_control_de_roles() {
    let ent = preparar_entorno(false).await;

    // Sin token debe devolver 401
    let sin_token = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/oficina/apps")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sin_token.status(), StatusCode::UNAUTHORIZED);

    let token_admin = login_admin(&ent.app).await;

    // Admin crea cuenta de oficina
    let nuevo_usuario = serde_json::to_vec(&CrearUsuarioOficinaDto {
        usuario: "laura.ventas".into(),
        nombre_mostrar: "Laura Méndez".into(),
        area: "Ventas".into(),
        contrasena: "ClaveOficina123".into(),
    })
    .unwrap();

    let crear_resp = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/admin/usuarios")
                .header(AUTHORIZATION, format!("Bearer {token_admin}"))
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(nuevo_usuario))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(crear_resp.status(), StatusCode::CREATED);

    // Login con cuenta de oficina
    let login_ofi = serde_json::to_vec(&SolicitudLogin {
        usuario: "laura.ventas".into(),
        contrasena: "ClaveOficina123".into(),
    })
    .unwrap();
    let sesion_ofi_resp = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/auth/login")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(login_ofi))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sesion_ofi_resp.status(), StatusCode::OK);
    let sesion_ofi: RespuestaSesion = leer_json(sesion_ofi_resp).await;
    assert_eq!(sesion_ofi.usuario.rol, RolUsuario::Oficina);

    // Acceso rápido por clave compartida de oficina
    let acceso_rapido = serde_json::to_vec(&SolicitudAccesoOficina {
        clave_oficina: "OFICINA-2026".into(),
        nombre_mostrar: "Pedro".into(),
        area: "Soporte".into(),
    })
    .unwrap();
    let acceso_resp = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/auth/acceso-oficina")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(acceso_rapido))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(acceso_resp.status(), StatusCode::OK);

    // Usuario de oficina recibe 403 en rutas administrativas
    let intento_admin_usuarios = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/admin/usuarios")
                .header(AUTHORIZATION, format!("Bearer {}", sesion_ofi.token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(intento_admin_usuarios.status(), StatusCode::FORBIDDEN);

    let intento_sync_app = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri("/api/admin/apps/app-1")
                .header(AUTHORIZATION, format!("Bearer {}", sesion_ofi.token))
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&SincronizarAppProduccionDto {
                        nombre: "Test".into(),
                        descripcion: "".into(),
                        version: "v1.0.0".into(),
                        url_produccion: "".into(),
                        repositorio_github: "".into(),
                        activa: true,
                    })
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(intento_sync_app.status(), StatusCode::FORBIDDEN);

    let intento_patch_ticket = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PATCH)
                .uri("/api/admin/tickets/1")
                .header(AUTHORIZATION, format!("Bearer {}", sesion_ofi.token))
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&ActualizarTicketAdminDto {
                        estado: Some(EstadoTicket::Resuelto),
                        ..Default::default()
                    })
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(intento_patch_ticket.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn sincronizacion_catalogo_produccion_y_desactivacion() {
    let ent = preparar_entorno(false).await;
    let token_admin = login_admin(&ent.app).await;

    let payload = serde_json::to_vec(&SincronizarAppProduccionDto {
        nombre: "Portal Clientes".into(),
        descripcion: "Facturación y seguimiento".into(),
        version: "v2.3.1".into(),
        url_produccion: "https://portal.empresa.com".into(),
        repositorio_github: "empresa/portal-clientes".into(),
        activa: true,
    })
    .unwrap();

    let put_resp = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri("/api/admin/apps/portal-uuid")
                .header(AUTHORIZATION, format!("Bearer {token_admin}"))
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(payload))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(put_resp.status(), StatusCode::OK);

    let lista_resp = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/oficina/apps")
                .header(AUTHORIZATION, format!("Bearer {token_admin}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(lista_resp.status(), StatusCode::OK);
    let apps: Vec<AppProduccion> = leer_json(lista_resp).await;
    assert_eq!(apps.len(), 1);
    assert_eq!(apps[0].nombre, "Portal Clientes");

    // Desactivar aplicación
    let del_resp = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::DELETE)
                .uri("/api/admin/apps/portal-uuid")
                .header(AUTHORIZATION, format!("Bearer {token_admin}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(del_resp.status(), StatusCode::NO_CONTENT);

    let lista_despues = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/oficina/apps")
                .header(AUTHORIZATION, format!("Bearer {token_admin}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let apps_despues: Vec<AppProduccion> = leer_json(lista_despues).await;
    assert!(apps_despues.is_empty());
}

#[tokio::test]
async fn ciclo_completo_ticket_capturas_comentarios_y_github() {
    let ent = preparar_entorno(false).await;
    let token_admin = login_admin(&ent.app).await;

    // 1. Publicar app en producción
    let app_payload = serde_json::to_vec(&SincronizarAppProduccionDto {
        nombre: "ERP Inventario".into(),
        descripcion: "Control de bodega".into(),
        version: "v1.4.0".into(),
        url_produccion: "https://erp.empresa.local".into(),
        repositorio_github: "empresa/erp-inventario".into(),
        activa: true,
    })
    .unwrap();
    let _ = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri("/api/admin/apps/erp-uuid")
                .header(AUTHORIZATION, format!("Bearer {token_admin}"))
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(app_payload))
                .unwrap(),
        )
        .await
        .unwrap();

    // 2. Sesión de oficina por clave compartida
    let acceso_resp = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/auth/acceso-oficina")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&SolicitudAccesoOficina {
                        clave_oficina: "OFICINA-2026".into(),
                        nombre_mostrar: "Ana García".into(),
                        area: "Bodega".into(),
                    })
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let sesion_ofi: RespuestaSesion = leer_json(acceso_resp).await;

    // 3. Rechazar archivo falso (no es PNG/JPG/WEBP real)
    let boundary = "NexoBoundaryTest123";
    let cuerpo_invalido = construir_multipart_ticket(
        boundary,
        &[
            ("app_clave_sync", "erp-uuid"),
            ("titulo", "Fallo al registrar guía"),
            (
                "descripcion",
                "Al guardar la guía aparece un mensaje de error rojo.",
            ),
            ("tipo", "error"),
            ("prioridad", "alta"),
        ],
        Some(("falso.png", "image/png", b"esto no es una imagen png")),
    );
    let resp_invalido = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/tickets")
                .header(AUTHORIZATION, format!("Bearer {}", sesion_ofi.token))
                .header(
                    CONTENT_TYPE,
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(cuerpo_invalido))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp_invalido.status(), StatusCode::BAD_REQUEST);

    // 4. Crear ticket con PNG válido (magic bytes reales)
    let png_valido: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52,
    ];
    let cuerpo_valido = construir_multipart_ticket(
        boundary,
        &[
            ("app_clave_sync", "erp-uuid"),
            ("titulo", "Error al cerrar inventario"),
            (
                "descripcion",
                "El botón cerrar lote devuelve timeout tras 10 segundos.",
            ),
            ("tipo", "error"),
            ("prioridad", "urgente"),
        ],
        Some(("pantalla_error.png", "image/png", png_valido)),
    );
    let resp_creado = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/tickets")
                .header(AUTHORIZATION, format!("Bearer {}", sesion_ofi.token))
                .header(
                    CONTENT_TYPE,
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(cuerpo_valido))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp_creado.status(), StatusCode::CREATED);
    let detalle: DetalleTicket = leer_json(resp_creado).await;
    assert_eq!(detalle.ticket.codigo, "TK-0001");
    assert_eq!(detalle.adjuntos.len(), 1);
    let adjunto = &detalle.adjuntos[0];

    // 5. Descargar adjunto autenticado con bytes exactos y Content-Type image/png
    let resp_img = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!("/api/adjuntos/{}", adjunto.id))
                .header(AUTHORIZATION, format!("Bearer {token_admin}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp_img.status(), StatusCode::OK);
    assert_eq!(resp_img.headers().get(CONTENT_TYPE).unwrap(), "image/png");
    let bytes_descargados = resp_img.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(bytes_descargados.as_ref(), png_valido);

    // 6. Ruta pública debe devolver 404 cuando adjuntos_publicos = false
    let resp_publico = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!("/api/publico/adjuntos/{}", adjunto.token_acceso))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp_publico.status(), StatusCode::NOT_FOUND);

    // 7. Admin responde y vincula GitHub Issue
    let resp_comentario = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/tickets/{}/comentarios", detalle.ticket.id))
                .header(AUTHORIZATION, format!("Bearer {token_admin}"))
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&CrearComentarioTicketDto {
                        mensaje: "Ya lo estoy revisando, lo subí al repositorio.".into(),
                    })
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp_comentario.status(), StatusCode::CREATED);
    let comentario: ComentarioTicket = leer_json(resp_comentario).await;
    assert_eq!(comentario.autor_rol, "administrador");

    let resp_patch = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PATCH)
                .uri(format!("/api/admin/tickets/{}", detalle.ticket.id))
                .header(AUTHORIZATION, format!("Bearer {token_admin}"))
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&ActualizarTicketAdminDto {
                        estado: Some(EstadoTicket::EnProgreso),
                        prioridad: None,
                        github_issue_numero: Some(42),
                        github_issue_url: Some(
                            "https://github.com/empresa/erp-inventario/issues/42".into(),
                        ),
                    })
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp_patch.status(), StatusCode::OK);

    // 8. Oficina consulta el detalle y ve comentario + estado + issue vinculado
    let resp_final = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!("/api/tickets/{}", detalle.ticket.id))
                .header(AUTHORIZATION, format!("Bearer {}", sesion_ofi.token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp_final.status(), StatusCode::OK);
    let detalle_final: DetalleTicket = leer_json(resp_final).await;
    assert_eq!(detalle_final.ticket.estado, EstadoTicket::EnProgreso);
    assert_eq!(detalle_final.ticket.github_issue_numero, Some(42));
    assert_eq!(detalle_final.comentarios.len(), 1);
}

#[tokio::test]
async fn seguridad_revocacion_rate_limit_sse_cabeceras_y_suplantacion() {
    let ent = preparar_entorno(false).await;

    // 1. Cabeceras de seguridad HTTP en respuestas
    let salud = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/salud")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(salud.status(), StatusCode::OK);
    assert_eq!(
        salud.headers().get("x-content-type-options").unwrap(),
        "nosniff"
    );
    assert_eq!(salud.headers().get("x-frame-options").unwrap(), "DENY");
    assert_eq!(
        salud.headers().get("referrer-policy").unwrap(),
        "no-referrer"
    );

    let token_admin = login_admin(&ent.app).await;

    // Publicar app de prueba para permitir creación de tickets
    let _ = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri("/api/admin/apps/app-seg")
                .header(AUTHORIZATION, format!("Bearer {token_admin}"))
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&SincronizarAppProduccionDto {
                        nombre: "App Segura".into(),
                        descripcion: "Prueba".into(),
                        version: "v1.0.0".into(),
                        url_produccion: "".into(),
                        repositorio_github: "".into(),
                        activa: true,
                    })
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    // 2. Política de contraseñas >= 8 caracteres
    let clave_corta = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/admin/usuarios")
                .header(AUTHORIZATION, format!("Bearer {token_admin}"))
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&CrearUsuarioOficinaDto {
                        usuario: "clave.corta".into(),
                        nombre_mostrar: "Usuario Corto".into(),
                        area: "QA".into(),
                        contrasena: "1234567".into(),
                    })
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(clave_corta.status(), StatusCode::BAD_REQUEST);

    // 3. Crear usuario válido e iniciar sesión
    let crear_resp = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/admin/usuarios")
                .header(AUTHORIZATION, format!("Bearer {token_admin}"))
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&CrearUsuarioOficinaDto {
                        usuario: "carlos.finanzas".into(),
                        nombre_mostrar: "Carlos Ruiz".into(),
                        area: "Finanzas".into(),
                        contrasena: "ClaveSegura123".into(),
                    })
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(crear_resp.status(), StatusCode::CREATED);
    let usuario_carlos: UsuarioPublico = leer_json(crear_resp).await;

    let login_resp = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/auth/login")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&SolicitudLogin {
                        usuario: "carlos.finanzas".into(),
                        contrasena: "ClaveSegura123".into(),
                    })
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(login_resp.status(), StatusCode::OK);
    let sesion_carlos: RespuestaSesion = leer_json(login_resp).await;

    // 4. Anti-suplantación: reportado_por forzado al nombre real de la cuenta de oficina
    let boundary = "NexoSecBoundary";
    let cuerpo_suplantacion = construir_multipart_ticket(
        boundary,
        &[
            ("app_clave_sync", "app-seg"),
            ("titulo", "Intento de suplantación"),
            ("descripcion", "Verificando identidad del autor del ticket."),
            ("reportado_por", "Administrador Falso"),
            ("area_oficina", "Gerencia Falsa"),
        ],
        None,
    );
    let resp_ticket = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/tickets")
                .header(AUTHORIZATION, format!("Bearer {}", sesion_carlos.token))
                .header(
                    CONTENT_TYPE,
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(cuerpo_suplantacion))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp_ticket.status(), StatusCode::CREATED);
    let ticket_creado: DetalleTicket = leer_json(resp_ticket).await;
    assert_eq!(ticket_creado.ticket.reportado_por, "Carlos Ruiz");
    assert_eq!(ticket_creado.ticket.area_oficina, "Finanzas");

    // 5. SSE rechaza ?token= en query string sin cabecera Authorization
    let sse_query = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!("/api/eventos?token={token_admin}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sse_query.status(), StatusCode::UNAUTHORIZED);

    // 6. Revocación inmediata al desactivar la cuenta
    let desactivar = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PATCH)
                .uri(format!("/api/admin/usuarios/{}", usuario_carlos.id))
                .header(AUTHORIZATION, format!("Bearer {token_admin}"))
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&ActualizarUsuarioOficinaDto {
                        activo: Some(false),
                        ..Default::default()
                    })
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(desactivar.status(), StatusCode::OK);

    for uri in ["/api/oficina/apps", "/api/tickets", "/api/eventos"] {
        let revocado = ent
            .app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::GET)
                    .uri(uri)
                    .header(AUTHORIZATION, format!("Bearer {}", sesion_carlos.token))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            revocado.status(),
            StatusCode::FORBIDDEN,
            "La ruta {uri} debió rechazar al usuario desactivado"
        );
    }

    // 7. Rate limiting tras 10 intentos fallidos desde la misma IP
    for _ in 0..10 {
        let fallo = ent
            .app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/auth/login")
                    .header("x-forwarded-for", "10.20.30.40")
                    .header(CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&SolicitudLogin {
                            usuario: "admin".into(),
                            contrasena: "ClaveIncorrecta999".into(),
                        })
                        .unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(fallo.status(), StatusCode::UNAUTHORIZED);
    }

    let bloqueado = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/auth/login")
                .header("x-forwarded-for", "10.20.30.40")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&SolicitudLogin {
                        usuario: "admin".into(),
                        contrasena: "AdminClave2026!".into(),
                    })
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bloqueado.status(), StatusCode::TOO_MANY_REQUESTS);

    // Otra IP no queda afectada
    let otra_ip = ent
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/auth/login")
                .header("x-forwarded-for", "10.20.30.41")
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&SolicitudLogin {
                        usuario: "admin".into(),
                        contrasena: "AdminClave2026!".into(),
                    })
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(otra_ip.status(), StatusCode::OK);
}
