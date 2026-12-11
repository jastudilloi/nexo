import {
  InsigniaEstadoTicket,
  InsigniaPrioridadTicket,
  InsigniaTipoTicket,
} from '@compartido/componentes/InsigniaEstado';
import type { AppProduccion, EstadoTicket, Ticket } from '@compartido/tipos/dominio';
import { ETIQUETA_ESTADO_TICKET, formatearFechaCorta } from '@compartido/utilidades/formatos';
import { DetalleTicketOficina } from '@oficina/componentes/DetalleTicketOficina';
import { Paperclip, PlusCircle, RefreshCw, Search } from 'lucide-react';
import { useMemo, useState } from 'react';

interface PropsListaTicketsOficina {
  tickets: Ticket[];
  apps: AppProduccion[];
  ticketSeleccionadoId: number | null;
  alSeleccionarTicket: (id: number) => void;
  alRefrescar: () => Promise<void>;
  alNuevoTicket: () => void;
  alNotificar: (tipo: 'exito' | 'error' | 'info', texto: string) => void;
}

export function ListaTicketsOficina({
  tickets,
  apps,
  ticketSeleccionadoId,
  alSeleccionarTicket,
  alRefrescar,
  alNuevoTicket,
  alNotificar,
}: PropsListaTicketsOficina) {
  const [busqueda, setBusqueda] = useState('');
  const [filtroApp, setFiltroApp] = useState('todas');
  const [filtroEstado, setFiltroEstado] = useState<'todos' | EstadoTicket>('todos');
  const [refrescando, setRefrescando] = useState(false);

  const filtrados = useMemo(() => {
    const q = busqueda.trim().toLowerCase();
    return tickets.filter((t) => {
      if (filtroApp !== 'todas' && t.app_clave_sync !== filtroApp) return false;
      if (filtroEstado !== 'todos' && t.estado !== filtroEstado) return false;
      if (
        q &&
        !t.codigo.toLowerCase().includes(q) &&
        !t.titulo.toLowerCase().includes(q) &&
        !t.app_nombre.toLowerCase().includes(q)
      ) {
        return false;
      }
      return true;
    });
  }, [busqueda, filtroApp, filtroEstado, tickets]);

  const idActivo =
    ticketSeleccionadoId && tickets.some((t) => t.id === ticketSeleccionadoId)
      ? ticketSeleccionadoId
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
    <div className="grid min-h-0 flex-1 grid-cols-12 gap-4 overflow-hidden p-4">
      <div className="vidrio-tarjeta col-span-12 flex min-h-0 flex-col overflow-hidden rounded-2xl lg:col-span-4">
        <div className="space-y-2.5 border-b border-white/10 p-3">
          <div className="flex items-center justify-between gap-2">
            <h2 className="text-xs font-semibold uppercase tracking-wider text-zinc-300">
              Tickets ({filtrados.length})
            </h2>
            <div className="flex items-center gap-1.5">
              <button
                type="button"
                onClick={() => void refrescar()}
                className="vidrio-pildora rounded-lg p-1.5 text-zinc-300"
                title="Actualizar"
              >
                <RefreshCw className={`h-3.5 w-3.5 ${refrescando ? 'animate-spin' : ''}`} />
              </button>
              <button
                type="button"
                onClick={alNuevoTicket}
                className="nexo-btn-primario inline-flex items-center gap-1 rounded-lg px-2.5 py-1 text-[11px] font-medium"
              >
                <PlusCircle className="h-3.5 w-3.5" />
                Nuevo
              </button>
            </div>
          </div>

          <div className="relative">
            <Search className="pointer-events-none absolute top-2 left-2.5 h-3.5 w-3.5 text-zinc-400" />
            <input
              value={busqueda}
              onChange={(ev) => setBusqueda(ev.target.value)}
              placeholder="Buscar TK-..., asunto..."
              className="vidrio-entrada w-full rounded-xl py-1.5 pr-2.5 pl-8 text-xs"
            />
          </div>

          <div className="grid grid-cols-2 gap-1.5">
            <select
              value={filtroApp}
              onChange={(ev) => setFiltroApp(ev.target.value)}
              className="vidrio-entrada rounded-lg px-2 py-1 text-[11px]"
            >
              <option value="todas">Todas las apps</option>
              {apps.map((a) => (
                <option key={a.clave_sync} value={a.clave_sync}>
                  {a.nombre}
                </option>
              ))}
            </select>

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
          </div>
        </div>

        <div className="flex-1 space-y-1.5 overflow-y-auto p-2.5">
          {filtrados.length === 0 ? (
            <p className="p-6 text-center text-xs text-zinc-500">
              No hay tickets registrados todavía.
            </p>
          ) : (
            filtrados.map((t) => {
              const activo = t.id === idActivo;
              return (
                <button
                  key={t.id}
                  type="button"
                  onClick={() => alSeleccionarTicket(t.id)}
                  className={`flex w-full flex-col gap-1.5 rounded-xl p-3 text-left transition ${
                    activo
                      ? 'nexo-pildora-activa'
                      : 'vidrio-interno vidrio-interno-interactivo'
                  }`}
                >
                  <div className="flex items-center justify-between gap-2">
                    <span className="nexo-acento-texto font-mono text-[11px] font-semibold">
                      {t.codigo}
                    </span>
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
                    {t.cantidad_adjuntos > 0 && (
                      <span className="inline-flex items-center gap-0.5 text-[10px] text-zinc-400">
                        <Paperclip className="h-3 w-3" />
                        {t.cantidad_adjuntos}
                      </span>
                    )}
                  </div>
                </button>
              );
            })
          )}
        </div>
      </div>

      <div className="col-span-12 min-h-0 lg:col-span-8">
        {idActivo ? (
          <DetalleTicketOficina
            ticketId={idActivo}
            alActualizado={alRefrescar}
            alNotificar={alNotificar}
          />
        ) : (
          <div className="vidrio-tarjeta flex h-full flex-col items-center justify-center rounded-2xl p-6 text-center">
            <p className="text-sm font-medium text-zinc-200">
              Selecciona un ticket o crea uno nuevo
            </p>
            <p className="mt-1 text-xs text-zinc-400">
              Aquí verás las respuestas del equipo de desarrollo en tiempo real.
            </p>
          </div>
        )}
      </div>
    </div>
  );
}
