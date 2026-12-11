//! Hook de estado para `Nexo Oficina.exe` (tema Liquid Cyan + escucha SSE en tiempo real).

import { escucharEventoTauri, extraerMensajeError } from '@compartido/api/puente_tauri';
import type { MensajeToast } from '@compartido/componentes/NotificacionToast';
import type { AppProduccion, EventoTiempoReal, Ticket } from '@compartido/tipos/dominio';
import { AJUSTES_POR_DEFECTO, aplicarAjustesAlDom } from '@compartido/utilidades/temas';
import {
  comandosOficina,
  type ConfigOficina,
  type EstadoSesionOficina,
} from '@oficina/servicios/comandos_oficina';
import { useCallback, useEffect, useState } from 'react';

export type VistaOficina = 'catalogo' | 'tickets';

export function useNexoOficina() {
  const [vista, setVista] = useState<VistaOficina>('catalogo');
  const [config, setConfig] = useState<ConfigOficina>({
    url_servidor: '',
    ultimo_usuario: '',
    ultimo_nombre: '',
    ultima_area: '',
  });
  const [sesion, setSesion] = useState<EstadoSesionOficina>({
    autenticada: false,
    url_servidor: '',
    usuario: null,
  });
  const [apps, setApps] = useState<AppProduccion[]>([]);
  const [tickets, setTickets] = useState<Ticket[]>([]);
  const [cargando, setCargando] = useState(true);
  const [toasts, setToasts] = useState<MensajeToast[]>([]);

  const notificar = useCallback((tipo: MensajeToast['tipo'], texto: string) => {
    const id = Date.now() + Math.floor(Math.random() * 1000);
    setToasts((prev) => [...prev.slice(-3), { id, tipo, texto }]);
    setTimeout(() => {
      setToasts((prev) => prev.filter((t) => t.id !== id));
    }, 4500);
  }, []);

  const cerrarToast = useCallback((id: number) => {
    setToasts((prev) => prev.filter((t) => t.id !== id));
  }, []);

  // Aplicar identidad visual Liquid Cyan al iniciar
  useEffect(() => {
    aplicarAjustesAlDom({
      ...AJUSTES_POR_DEFECTO,
      acento_rgb: '6, 182, 212',
      acento_suave_rgb: '56, 189, 248',
      tinte_rgb: '5, 11, 16',
      opacidad_fondo: 0.56,
    });
  }, []);

  const recargarDatos = useCallback(async () => {
    const [listaApps, listaTickets] = await Promise.all([
      comandosOficina.listarAppsProduccion(),
      comandosOficina.listarTickets(),
    ]);
    setApps(listaApps);
    setTickets(listaTickets);
  }, []);

  const inicializar = useCallback(async () => {
    setCargando(true);
    try {
      const [cfg, est] = await Promise.all([
        comandosOficina.obtenerConfig(),
        comandosOficina.estadoSesion(),
      ]);
      setConfig(cfg);
      setSesion(est);
      if (est.autenticada) {
        await recargarDatos();
      }
    } catch (err) {
      notificar('error', extraerMensajeError(err));
    } finally {
      setCargando(false);
    }
  }, [notificar, recargarDatos]);

  useEffect(() => {
    void inicializar();
  }, [inicializar]);

  useEffect(() => {
    let desuscribir: (() => void) | null = null;
    void escucharEventoTauri<EventoTiempoReal>('nexo-oficina://evento-vps', (ev) => {
      if (ev.tipo === 'ticket_actualizado') {
        notificar('info', `Ticket ${ev.codigo} actualizado.`);
      } else if (ev.tipo === 'comentario_creado') {
        notificar('info', `Nuevo mensaje de ${ev.autor_nombre}.`);
      }
      if (sesion.autenticada) {
        void recargarDatos();
      }
    }).then((fn) => {
      desuscribir = fn;
    });

    return () => {
      if (desuscribir) desuscribir();
    };
  }, [notificar, recargarDatos, sesion.autenticada]);

  const ticketsAbiertos = tickets.filter(
    (t) => t.estado === 'nuevo' || t.estado === 'en_revision' || t.estado === 'en_progreso'
  ).length;

  return {
    vista,
    setVista,
    config,
    setConfig,
    sesion,
    setSesion,
    apps,
    tickets,
    ticketsAbiertos,
    cargando,
    toasts,
    notificar,
    cerrarToast,
    recargarDatos,
  };
}
