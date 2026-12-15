//! Punto de entrada binario de `nexo-servidor` para despliegue en VPS.

use nexo_servidor::configuracion::ConfiguracionServidor;
use nexo_servidor::estado::inicializar_estado;
use std::net::SocketAddr;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("nexo_servidor=info,tower_http=info")),
        )
        .init();

    let config = match ConfiguracionServidor::desde_entorno() {
        Ok(c) => c,
        Err(err) => {
            tracing::error!("Configuración inválida: {err}");
            std::process::exit(1);
        }
    };

    let direccion_texto = format!("{}:{}", config.host, config.puerto);
    let estado = match inicializar_estado(config).await {
        Ok(e) => e,
        Err(err) => {
            tracing::error!("No se pudo inicializar el servidor: {err}");
            std::process::exit(1);
        }
    };

    let app = nexo_servidor::construir_aplicacion(estado);
    let listener = match tokio::net::TcpListener::bind(&direccion_texto).await {
        Ok(l) => l,
        Err(err) => {
            tracing::error!("No se pudo abrir el puerto {direccion_texto}: {err}");
            std::process::exit(1);
        }
    };

    let direccion_local: SocketAddr = listener
        .local_addr()
        .unwrap_or_else(|_| SocketAddr::from(([0, 0, 0, 0], 4810)));
    tracing::info!("nexo-servidor escuchando en http://{direccion_local}");

    if let Err(err) = axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(senal_apagado())
    .await
    {
        tracing::error!("Error en el servidor HTTP: {err}");
        std::process::exit(1);
    }
}

async fn senal_apagado() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminar = async {
        use tokio::signal::unix::{signal, SignalKind};
        if let Ok(mut sigterm) = signal(SignalKind::terminate()) {
            sigterm.recv().await;
        } else {
            std::future::pending::<()>().await;
        }
    };

    #[cfg(not(unix))]
    let terminar = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminar => {},
    }

    tracing::info!("Señal de apagado recibida, cerrando nexo-servidor...");
}
