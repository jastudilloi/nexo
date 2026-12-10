//! Bus broadcast para emitir eventos SSE en tiempo real a clientes conectados.

use nexo_compartido::ticket::EventoTiempoReal;
use tokio::sync::broadcast;

/// Canal compartido de eventos en tiempo real.
#[derive(Clone, Debug)]
pub struct BusEventos {
    emisor: broadcast::Sender<EventoTiempoReal>,
}

impl BusEventos {
    /// Crea un nuevo bus con buffer para 256 eventos recientes.
    pub fn nuevo() -> Self {
        let (emisor, _) = broadcast::channel(256);
        Self { emisor }
    }

    /// Publica un evento a todos los suscriptores conectados (ignora si no hay oyentes).
    pub fn publicar(&self, evento: EventoTiempoReal) {
        let _ = self.emisor.send(evento);
    }

    /// Crea un receptor para consumir eventos en un stream SSE.
    pub fn suscribir(&self) -> broadcast::Receiver<EventoTiempoReal> {
        self.emisor.subscribe()
    }
}

impl Default for BusEventos {
    fn default() -> Self {
        Self::nuevo()
    }
}
