import {
  escucharEventoTauri,
  extraerMensajeError,
  invocarTauri,
} from '@compartido/api/puente_tauri';
import type { InfoActualizacion, ProgresoActualizacion } from '@compartido/tipos/dominio';
import { useCallback, useEffect, useState } from 'react';

/**
 * Hook compartido para consultar, descargar e instalar actualizaciones firmadas de Nexo.
 */
export function useActualizador(
  alNotificar: (tipo: 'exito' | 'error' | 'info', texto: string) => void
) {
  const [versionActual, setVersionActual] = useState('0.1.0');
  const [info, setInfo] = useState<InfoActualizacion | null>(null);
  const [buscando, setBuscando] = useState(false);
  const [instalando, setInstalando] = useState(false);
  const [progreso, setProgreso] = useState<ProgresoActualizacion | null>(null);
  const [oculto, setOculto] = useState(false);

  const buscarActualizacion = useCallback(
    async (manual: boolean) => {
      setBuscando(true);
      try {
        const resp = await invocarTauri<InfoActualizacion>('buscar_actualizacion');
        setVersionActual(resp.version_actual);
        setInfo(resp);
        if (resp.disponible) {
          setOculto(false);
          if (manual) {
            alNotificar('info', `Nueva versión v${resp.version_nueva ?? ''} disponible.`);
          }
        } else if (manual) {
          alNotificar('exito', `Ya tienes la última versión instalada (v${resp.version_actual}).`);
        }
      } catch (err) {
        if (manual) {
          alNotificar('error', extraerMensajeError(err));
        }
      } finally {
        setBuscando(false);
      }
    },
    [alNotificar]
  );

  const instalarActualizacion = useCallback(async () => {
    setInstalando(true);
    setProgreso({ fase: 'descargando', descargados: 0, total: null, porcentaje: null });
    try {
      await invocarTauri<void>('instalar_actualizacion');
      setProgreso({ fase: 'instalando', descargados: 0, total: null, porcentaje: 100 });
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
      setInstalando(false);
      setProgreso(null);
    }
  }, [alNotificar]);

  useEffect(() => {
    let cancelarEvento: (() => void) | null = null;

    void invocarTauri<string>('obtener_version_app')
      .then((v) => setVersionActual(v))
      .catch(() => {});

    void escucharEventoTauri<ProgresoActualizacion>('nexo:progreso-actualizacion', (ev) => {
      setProgreso(ev);
    }).then((unlisten) => {
      cancelarEvento = unlisten;
    });

    // Comprobación silenciosa inicial (si no hay red o no hay releases aún, no molesta al usuario).
    const temporizador = window.setTimeout(() => {
      void buscarActualizacion(false);
    }, 3000);

    return () => {
      window.clearTimeout(temporizador);
      if (cancelarEvento) cancelarEvento();
    };
  }, [buscarActualizacion]);

  return {
    versionActual,
    info,
    buscando,
    instalando,
    progreso,
    oculto,
    buscarActualizacion,
    instalarActualizacion,
    ocultarBanner: () => setOculto(true),
  };
}
