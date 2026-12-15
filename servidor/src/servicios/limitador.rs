//! Limitador de tasa en memoria por IP para proteger endpoints de autenticación.

use nexo_compartido::errores::{ErrorDominio, ResultadoDominio};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MAX_CLAVES: usize = 4096;

/// Controla intentos fallidos de inicio de sesión dentro de una ventana deslizante por IP.
#[derive(Clone)]
pub struct LimitadorTasa {
    registros: Arc<Mutex<HashMap<String, VecDeque<Instant>>>>,
    max_intentos: usize,
    ventana: Duration,
}

impl LimitadorTasa {
    /// Crea un limitador que permite hasta `max_intentos` fallos dentro de `ventana`.
    pub fn nuevo(max_intentos: usize, ventana: Duration) -> Self {
        Self {
            registros: Arc::new(Mutex::new(HashMap::new())),
            max_intentos,
            ventana,
        }
    }

    /// Verifica si la clave (`ip`) aún puede intentar autenticarse sin exceder el límite.
    pub fn verificar_disponible(&self, clave: &str) -> ResultadoDominio<()> {
        let mut mapa = self
            .registros
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let ahora = Instant::now();

        if let Some(cola) = mapa.get_mut(clave) {
            depurar_vencidos(cola, ahora, self.ventana);
            if cola.len() >= self.max_intentos {
                return Err(ErrorDominio::DemasiadasSolicitudes(
                    "Demasiados intentos fallidos. Espera un minuto antes de volver a intentar."
                        .into(),
                ));
            }
            if cola.is_empty() {
                mapa.remove(clave);
            }
        }

        Ok(())
    }

    /// Registra un intento fallido asociado a la clave (`ip`).
    pub fn registrar_fallo(&self, clave: &str) {
        let mut mapa = self
            .registros
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let ahora = Instant::now();

        if mapa.len() >= MAX_CLAVES && !mapa.contains_key(clave) {
            mapa.retain(|_, cola| {
                depurar_vencidos(cola, ahora, self.ventana);
                !cola.is_empty()
            });
            if mapa.len() >= MAX_CLAVES {
                if let Some(clave_antigua) = mapa
                    .iter()
                    .min_by_key(|(_, cola)| cola.back().copied())
                    .map(|(k, _)| k.clone())
                {
                    mapa.remove(&clave_antigua);
                }
            }
        }

        let cola = mapa.entry(clave.to_string()).or_default();
        depurar_vencidos(cola, ahora, self.ventana);
        cola.push_back(ahora);
    }

    /// Limpia los intentos fallidos registrados cuando el inicio de sesión es exitoso.
    pub fn limpiar(&self, clave: &str) {
        let mut mapa = self
            .registros
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        mapa.remove(clave);
    }
}

fn depurar_vencidos(cola: &mut VecDeque<Instant>, ahora: Instant, ventana: Duration) {
    while let Some(&primero) = cola.front() {
        if ahora.saturating_duration_since(primero) >= ventana {
            cola.pop_front();
        } else {
            break;
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn bloquea_tras_max_fallos_y_libera_al_limpiar() {
        let limitador = LimitadorTasa::nuevo(3, Duration::from_secs(60));
        let ip = "192.168.1.25";

        assert!(limitador.verificar_disponible(ip).is_ok());
        limitador.registrar_fallo(ip);
        limitador.registrar_fallo(ip);
        assert!(limitador.verificar_disponible(ip).is_ok());
        limitador.registrar_fallo(ip);

        assert!(matches!(
            limitador.verificar_disponible(ip),
            Err(ErrorDominio::DemasiadasSolicitudes(_))
        ));
        assert!(limitador.verificar_disponible("192.168.1.26").is_ok());

        limitador.limpiar(ip);
        assert!(limitador.verificar_disponible(ip).is_ok());
    }
}
