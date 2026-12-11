import {
  InsigniaEstadoTicket,
  InsigniaPrioridadTicket,
  InsigniaTipoTicket,
} from '@compartido/componentes/InsigniaEstado';
import type {
  EstadoConexionVps,
  EstadoTicket,
  PrioridadTicket,
  Proyecto,
  Ticket,
  TipoTicket,
} from '@compartido/tipos/dominio';
import {
  ETIQUETA_ESTADO_TICKET,
  ETIQUETA_PRIORIDAD_TICKET,
  ETIQUETA_TIPO_TICKET,
  formatearFechaCorta,
} from '@compartido/utilidades/formatos';
import { DetalleTicketPanel } from '@dev/componentes/tickets/DetalleTicketPanel';
import { GitBranch, Inbox, Paperclip, RefreshCw, Search, Server } from 'lucide-react';
import { useMemo, useState } from 'react';

interface PropsBandejaTickets {
  tickets: Ticket[];
  desdeCache: boolean;
  conexionVps: EstadoConexionVps;
  proyectos: Proyecto[];
  alRefrescar: () => Promise<void>;
  alAbrirConfigVps: () => void;
  alNotificar: (tipo: 'exito' | 'error' | 'info', texto: string) => void;
}

export function BandejaTickets({
  tickets,
  desdeCache,
  conexionVps,
  proyectos,
  alRefrescar,
  alAbrirConfigVps,
  alNotificar,
}: PropsBandejaTickets) {
  const [seleccionadoId, setSeleccionadoId] = useState<number | null>(
    () => tickets[0]?.id ?? null
  );
  const [busqueda, setBusqueda] = useState('');
  const [filtroEstado, setFiltroEstado] = useState<'todos' | EstadoTicket>('todos');
  const [filtroTipo, setFiltroTipo] = useState<'todos' | TipoTicket>('todos');
  const [filtroPrioridad, setFiltroPrioridad] = useState<'todos' | PrioridadTicket>('todos');
  const [refrescando, setRefrescando] = useState(false);

  const filtrados = useMemo(() => {
    const q = busqueda.trim().toLowerCase();
    return tickets.filter((t) => {
      if (filtroEstado !== 'todos' && t.estado !== filtroEstado) return false;
      if (filtroTipo !== 'todos' && t.tipo !== filtroTipo) return false;
      if (filtroPrioridad !== 'todos' && t.prioridad !== filtroPrioridad) return false;
      if (
        q &&
        !t.codigo.toLowerCase().includes(q) &&
        !t.titulo.toLowerCase().includes(q) &&
        !t.app_nombre.toLowerCase().includes(q) &&
        !t.reportado_por.toLowerCase().includes(q)
      ) {
        return false;
      }
      return true;
    });
  }, [busqueda, filtroEstado, filtroPrioridad, filtroTipo, tickets]);

  const idActivo =
    seleccionadoId && tickets.some((t) => t.id === seleccionadoId)
      ? seleccionadoId
      : filtrados[0]?.id ?? null;

  async function refrescar() {
    setRefrescando(true);
    try {
      await alRefrescar();
    } finally {
      setRefrescando(false);
    }
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-hidden p-4">
      <div className="vidrio-tarjeta flex flex-wrap items-center justify-between gap-3 rounded-2xl px-4 py-3">
        <div className="flex items-center gap-2.5">
          <Inbox className="nexo-acento-texto h-5 w-5" />
          <div>
            <h1 className="text-sm font-semibold text-zinc-100">
              Bandeja de Tickets de Oficina ({filtrados.length})
            </h1>
            <p className="text-[11px] text-zinc-400">
              {desdeCache
                ? 'Mostrando copia en caché local (sin conexión en vivo con la VPS).'
                : `Sincronizado en tiempo real con ${conexionVps.url_servidor}`}
            </p>
          </div>
        </div>

        <div className="flex items-center gap-2">
          {!conexionVps.conectada && (
            <button
              type="button"
              onClick={alAbrirConfigVps}
              className="nexo-btn-primario inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-medium"
            >
              <Server className="h-3.5 w-3.5" />
              Conectar a la VPS
            </button>
          )}
          <button
            type="button"
            onClick={() => void refrescar()}
            className="vidrio-pildora inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs text-zinc-200"
          >
            <RefreshCw className={`h-3.5 w-3.5 ${refrescando ? 'animate-spin' : ''}`} />
            Actualizar
          </button>
        </div>
      </div>

      <div className="grid min-h-0 flex-1 grid-cols-12 gap-4 overflow-hidden">
        <div className="vidrio-tarjeta col-span-12 flex min-h-0 flex-col overflow-hidden rounded-2xl lg:col-span-4">
          <div className="space-y-2 border-b border-white/10 p-3">
            <div className="relative">
              <Search className="pointer-events-none absolute top-2 left-2.5 h-3.5 w-3.5 text-zinc-400" />
              <input
                value={busqueda}
                onChange={(ev) => setBusqueda(ev.target.value)}
                placeholder="Buscar TK-..., app o solicitante..."
                className="vidrio-entrada w-full rounded-xl py-1.5 pr-2.5 pl-8 text-xs"
              />
            </div>

            <div className="grid grid-cols-3 gap-1.5">
              <select
                value={filtroEstado}
                onChange={(ev) => setFiltroEstado(ev.target.value as 'todos' | EstadoTicket)}
                className="vidrio-entrada rounded-lg px-2 py-1 text-[11px]"
              >
                <option value="todos">Estado: Todos</option>
                {(Object.keys(ETIQUETA_ESTADO_TICKET) as EstadoTicket[]).map((e) => (
                  <option key={e} value={e}>
                    {ETIQUETA_ESTADO_TICKET[e]}
                  </option>
                ))}
              </select>

              <select
                value={filtroTipo}
                onChange={(ev) => setFiltroTipo(ev.target.value as 'todos' | TipoTicket)}
                className="vidrio-entrada rounded-lg px-2 py-1 text-[11px]"
              >
                <option value="todos">Tipo: Todos</option>
                {(Object.keys(ETIQUETA_TIPO_TICKET) as TipoTicket[]).map((tp) => (
                  <option key={tp} value={tp}>
                    {ETIQUETA_TIPO_TICKET[tp]}
                  </option>
                ))}
              </select>

              <select
                value={filtroPrioridad}
                onChange={(ev) =>
                  setFiltroPrioridad(ev.target.value as 'todos' | PrioridadTicket)
                }
                className="vidrio-entrada rounded-lg px-2 py-1 text-[11px]"
              >
                <option value="todos">Prioridad: Todas</option>
                {(Object.keys(ETIQUETA_PRIORIDAD_TICKET) as PrioridadTicket[]).map((pr) => (
                  <option key={pr} value={pr}>
                    {ETIQUETA_PRIORIDAD_TICKET[pr]}
                  </option>
                ))}
              </select>
            </div>
          </div>

          <div className="flex-1 space-y-1.5 overflow-y-auto p-2.5">
            {filtrados.length === 0 ? (
              <p className="p-6 text-center text-xs text-zinc-500">
                No hay tickets que coincidan con los filtros actuales.
              </p>
            ) : (
              filtrados.map((t) => {
                const activo = t.id === idActivo;
                return (
                  <button
                    key={t.id}
                    type="button"
                    onClick={() => setSeleccionadoId(t.id)}
                    className={`flex w-full flex-col gap-1.5 rounded-xl p-3 text-left transition ${
                      activo
                        ? 'nexo-pildora-activa'
                        : 'vidrio-interno vidrio-interno-interactivo'
                    }`}
                  >
                    <div className="flex items-center justify-between gap-2">
                      <div className="flex items-center gap-1.5">
                        <span className="nexo-acento-texto font-mono text-[11px] font-semibold">
                          {t.codigo}
                        </span>
                        <span className="text-[11px] text-zinc-400">· {t.app_nombre}</span>
                      </div>
                      <span className="text-[10px] text-zinc-500">
                        {formatearFechaCorta(t.creado_en)}
                      </span>
                    </div>

                    <p className="line-clamp-1 text-xs font-medium text-zinc-100">{t.titulo}</p>

                    <div className="flex flex-wrap items-center justify-between gap-1.5">
                      <div className="flex flex-wrap items-center gap-1">
                        <InsigniaTipoTicket tipo={t.tipo} />
                        <InsigniaEstadoTicket estado={t.estado} />
                        <InsigniaPrioridadTicket prioridad={t.prioridad} />
                      </div>
                      <div className="flex items-center gap-2 text-[10px] text-zinc-400">
                        {t.cantidad_adjuntos > 0 && (
                          <span className="inline-flex items-center gap-0.5">
                            <Paperclip className="h-3 w-3" />
                            {t.cantidad_adjuntos}
                          </span>
                        )}
                        {t.github_issue_numero && (
                          <span className="inline-flex items-center gap-0.5 text-emerald-300">
                            <GitBranch className="h-3 w-3" />#{t.github_issue_numero}
                          </span>
                        )}
                      </div>
                    </div>
                  </button>
                );
              })
            )}
          </div>
        </div>

        <div className="col-span-12 min-h-0 lg:col-span-8">
          {idActivo ? (
            <DetalleTicketPanel
              ticketId={idActivo}
              conectadaVps={conexionVps.conectada}
              proyectos={proyectos}
              alActualizado={alRefrescar}
              alNotificar={alNotificar}
            />
          ) : (
            <div className="vidrio-tarjeta flex h-full items-center justify-center rounded-2xl p-6 text-center text-xs text-zinc-500">
              Selecciona un ticket de la lista para revisar capturas, responder o crear un GitHub
              Issue.
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
