//! Hook maestro de estado para `Nexo.exe` (offline-first + escucha SSE de la VPS).

import { escucharEventoTauri, extraerMensajeError } from '@compartido/api/puente_tauri';
import type { MensajeToast } from '@compartido/componentes/NotificacionToast';
import type {
  AjustesNexo,
  DatosTablero,
  EstadoAjustes,
  EstadoConexionVps,
  EventoCalendario,
  EventoTiempoReal,
  Proyecto,
  ProyectoConNotas,
  Ticket,
} from '@compartido/tipos/dominio';
import { AJUSTES_POR_DEFECTO, aplicarAjustesAlDom } from '@compartido/utilidades/temas';
import {
  comandosDev,
  type ActualizarAjustesPayload,
} from '@dev/servicios/comandos_dev';
import { useCallback, useEffect, useState } from 'react';

export type VistaPrincipal = 'inicio' | 'espacio' | 'tickets';

export function useNexoDev() {
  const [vista, setVista] = useState<VistaPrincipal>('inicio');
  const [proyectos, setProyectos] = useState<Proyecto[]>([]);
  const [proyectoActivo, setProyectoActivo] = useState<ProyectoConNotas | null>(null);
  const [tablero, setTablero] = useState<DatosTablero | null>(null);
  const [eventosCalendario, setEventosCalendario] = useState<EventoCalendario[]>([]);
  const [estadoAjustes, setEstadoAjustes] = useState<EstadoAjustes>({
    ajustes: AJUSTES_POR_DEFECTO,
    tiene_icono_personalizado: false,
    version_icono: 0,
    github_configurado: false,
  });
  const [iconoDataUrl, setIconoDataUrl] = useState<string | null>(null);
  const [conexionVps, setConexionVps] = useState<EstadoConexionVps>({
    habilitada: false,
    conectada: false,
    url_servidor: '',
    usuario: null,
    rol: null,
    mensaje: 'Modo personal offline.',
  });
  const [tickets, setTickets] = useState<Ticket[]>([]);
  const [ticketsDesdeCache, setTicketsDesdeCache] = useState(true);
  const [cargandoInicial, setCargandoInicial] = useState(true);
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

  const recargarProyectos = useCallback(async () => {
    const lista = await comandosDev.listarProyectos();
    setProyectos(lista);
    return lista;
  }, []);

  const recargarProyectoActivo = useCallback(async (id: number) => {
    const detalle = await comandosDev.obtenerProyecto(id);
    setProyectoActivo(detalle);
    return detalle;
  }, []);

  const recargarTablero = useCallback(async () => {
    const datos = await comandosDev.obtenerTablero();
    setTablero(datos);
    return datos;
  }, []);

  const recargarCalendario = useCallback(async () => {
    const evs = await comandosDev.listarEventosCalendario();
    setEventosCalendario(evs);
    return evs;
  }, []);

  const recargarTickets = useCallback(async () => {
    try {
      const resp = await comandosDev.listarTicketsOficina();
      setTickets(resp.tickets);
      setTicketsDesdeCache(resp.desde_cache);
    } catch {
      // No interrumpir flujo offline si falla caché
    }
  }, []);

  const recargarAjustes = useCallback(async () => {
    const est = await comandosDev.obtenerAjustes();
    setEstadoAjustes(est);
    aplicarAjustesAlDom(est.ajustes);
    if (est.tiene_icono_personalizado) {
      const dataUrl = await comandosDev.obtenerIconoPersonalizadoDataUrl();
      setIconoDataUrl(dataUrl);
    } else {
      setIconoDataUrl(null);
    }
    return est;
  }, []);

  const recargarEstadoVps = useCallback(async () => {
    const est = await comandosDev.estadoConexionVps();
    setConexionVps(est);
    return est;
  }, []);

  const recargarTodo = useCallback(async () => {
    setCargandoInicial(true);
    try {
      await Promise.all([
        recargarProyectos(),
        recargarTablero(),
        recargarCalendario(),
        recargarAjustes(),
        recargarEstadoVps(),
        recargarTickets(),
      ]);
    } catch (err) {
      notificar('error', extraerMensajeError(err));
    } finally {
      setCargandoInicial(false);
    }
  }, [
    notificar,
    recargarAjustes,
    recargarCalendario,
    recargarEstadoVps,
    recargarProyectos,
    recargarTablero,
    recargarTickets,
  ]);

  useEffect(() => {
    void recargarTodo();
  }, [recargarTodo]);

  // Escuchar eventos SSE en tiempo real enviados por `nexo-dev` desde la VPS
  useEffect(() => {
    let desuscribir: (() => void) | null = null;
    void escucharEventoTauri<EventoTiempoReal>('nexo://evento-vps', (ev) => {
      if (ev.tipo === 'ticket_creado') {
        notificar('info', `Nuevo ticket ${ev.codigo}: ${ev.titulo}`);
      }
      void recargarTickets();
      void recargarTablero();
    }).then((fn) => {
      desuscribir = fn;
    });

    return () => {
      if (desuscribir) desuscribir();
    };
  }, [notificar, recargarTablero, recargarTickets]);

  const abrirProyecto = useCallback(
    async (id: number) => {
      try {
        await recargarProyectoActivo(id);
        setVista('espacio');
      } catch (err) {
        notificar('error', extraerMensajeError(err));
      }
    },
    [notificar, recargarProyectoActivo]
  );

  const guardarAjustes = useCallback(
    async (parcial: ActualizarAjustesPayload) => {
      const siguiente = await comandosDev.actualizarAjustes(parcial);
      setEstadoAjustes(siguiente);
      aplicarAjustesAlDom(siguiente.ajustes);
      return siguiente;
    },
    []
  );

  const ajustes: AjustesNexo = estadoAjustes.ajustes;
  const ticketsAbiertos = tickets.filter(
    (t) => t.estado === 'nuevo' || t.estado === 'en_revision' || t.estado === 'en_progreso'
  ).length;

  return {
    vista,
    setVista,
    proyectos,
    proyectoActivo,
    setProyectoActivo,
    tablero,
    eventosCalendario,
    estadoAjustes,
    ajustes,
    iconoDataUrl,
    setIconoDataUrl,
    conexionVps,
    tickets,
    ticketsDesdeCache,
    ticketsAbiertos,
    cargandoInicial,
    toasts,
    notificar,
    cerrarToast,
    recargarProyectos,
    recargarProyectoActivo,
    recargarTablero,
    recargarCalendario,
    recargarTickets,
    recargarAjustes,
    recargarEstadoVps,
    abrirProyecto,
    guardarAjustes,
    setEstadoAjustes,
  };
}
