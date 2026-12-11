import { extraerMensajeError } from '@compartido/api/puente_tauri';
import {
  InsigniaEstadoTicket,
  InsigniaPrioridadTicket,
  InsigniaTipoTicket,
} from '@compartido/componentes/InsigniaEstado';
import { VisorCaptura } from '@compartido/componentes/VisorCaptura';
import type { DetalleTicket } from '@compartido/tipos/dominio';
import { formatearBytes, formatearFechaHora } from '@compartido/utilidades/formatos';
import { comandosOficina } from '@oficina/servicios/comandos_oficina';
import { CheckCircle2, Image as ImageIcon, MessageSquare, Send } from 'lucide-react';
import { useEffect, useState, type FormEvent } from 'react';

interface PropsDetalleTicketOficina {
  ticketId: number;
  alActualizado: () => Promise<void>;
  alNotificar: (tipo: 'exito' | 'error' | 'info', texto: string) => void;
}

export function DetalleTicketOficina({
  ticketId,
  alActualizado,
  alNotificar,
}: PropsDetalleTicketOficina) {
  const [detalle, setDetalle] = useState<DetalleTicket | null>(null);
  const [cargando, setCargando] = useState(true);
  const [capturasUrl, setCapturasUrl] = useState<Record<number, string>>({});
  const [visor, setVisor] = useState<{ titulo: string; src: string } | null>(null);
  const [mensaje, setMensaje] = useState('');
  const [enviando, setEnviando] = useState(false);

  async function cargar() {
    setCargando(true);
    try {
      const d = await comandosOficina.obtenerDetalleTicket(ticketId);
      setDetalle(d);

      if (d.adjuntos.length > 0) {
        const pares = await Promise.all(
          d.adjuntos.map(async (adj) => {
            try {
              const url = await comandosOficina.obtenerCapturaDataUrl(adj.id);
              return [adj.id, url] as const;
            } catch {
              return [adj.id, ''] as const;
            }
          })
        );
        const mapa: Record<number, string> = {};
        for (const [id, url] of pares) {
          if (url) mapa[id] = url;
        }
        setCapturasUrl(mapa);
      } else {
        setCapturasUrl({});
      }
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
    } finally {
      setCargando(false);
    }
  }

  useEffect(() => {
    void cargar();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [ticketId]);

  if (cargando && !detalle) {
    return (
      <div className="vidrio-tarjeta flex h-full items-center justify-center rounded-2xl text-xs text-zinc-400">
        Cargando detalle del ticket...
      </div>
    );
  }

  if (!detalle) {
    return (
      <div className="vidrio-tarjeta flex h-full items-center justify-center rounded-2xl text-xs text-zinc-500">
        No se pudo cargar este ticket.
      </div>
    );
  }

  const t = detalle.ticket;

  async function enviarComentario(ev: FormEvent) {
    ev.preventDefault();
    if (!mensaje.trim() || enviando) return;
    setEnviando(true);
    try {
      await comandosOficina.comentarTicket(t.id, mensaje.trim());
      setMensaje('');
      await cargar();
      await alActualizado();
      alNotificar('exito', 'Mensaje enviado.');
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
    } finally {
      setEnviando(false);
    }
  }

  return (
    <div className="vidrio-tarjeta flex h-full flex-col overflow-hidden rounded-2xl">
      <div className="space-y-2 border-b border-white/10 p-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex flex-wrap items-center gap-2">
            <span className="nexo-insignia-acento rounded-md px-2 py-0.5 font-mono text-xs font-semibold">
              {t.codigo}
            </span>
            <InsigniaTipoTicket tipo={t.tipo} />
            <InsigniaPrioridadTicket prioridad={t.prioridad} />
            <InsigniaEstadoTicket estado={t.estado} />
          </div>

          {t.github_issue_numero && (
            <span className="inline-flex items-center gap-1 rounded-full border border-emerald-400/30 bg-emerald-500/15 px-2.5 py-0.5 text-[11px] font-medium text-emerald-300">
              <CheckCircle2 className="h-3 w-3" />
              Registrado en desarrollo
            </span>
          )}
        </div>

        <h2 className="text-base font-semibold text-zinc-100">{t.titulo}</h2>
        <p className="text-xs text-zinc-400">
          <strong className="text-zinc-200">{t.app_nombre}</strong> ({t.app_version}) · Reportado
          por <strong className="text-zinc-200">{t.reportado_por}</strong>
          {t.area_oficina ? ` (${t.area_oficina})` : ''} · {formatearFechaHora(t.creado_en)}
        </p>
      </div>

      <div className="flex-1 space-y-4 overflow-y-auto p-4">
        <div className="vidrio-interno rounded-xl p-3.5">
          <h3 className="mb-1.5 text-[11px] font-semibold uppercase tracking-wider text-zinc-400">
            Descripción
          </h3>
          <p className="whitespace-pre-wrap text-xs leading-relaxed text-zinc-200">
            {t.descripcion}
          </p>
        </div>

        {detalle.adjuntos.length > 0 && (
          <div className="space-y-2">
            <h3 className="flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-wider text-zinc-400">
              <ImageIcon className="h-3.5 w-3.5" />
              Capturas adjuntas ({detalle.adjuntos.length})
            </h3>
            <div className="grid grid-cols-2 gap-2.5 sm:grid-cols-3">
              {detalle.adjuntos.map((adj) => {
                const src = capturasUrl[adj.id];
                return (
                  <button
                    key={adj.id}
                    type="button"
                    disabled={!src}
                    onClick={() => src && setVisor({ titulo: adj.nombre_original, src })}
                    className="vidrio-interno vidrio-interno-interactivo overflow-hidden rounded-xl p-1.5 text-left"
                  >
                    {src ? (
                      <img
                        src={src}
                        alt={adj.nombre_original}
                        className="h-28 w-full rounded-lg object-cover"
                      />
                    ) : (
                      <div className="flex h-28 items-center justify-center text-[11px] text-zinc-500">
                        Cargando imagen...
                      </div>
                    )}
                    <div className="mt-1 flex items-center justify-between gap-1 px-1 text-[10px] text-zinc-400">
                      <span className="truncate">{adj.nombre_original}</span>
                      <span className="shrink-0">{formatearBytes(adj.tamano_bytes)}</span>
                    </div>
                  </button>
                );
              })}
            </div>
          </div>
        )}

        <div className="space-y-2.5">
          <h3 className="flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-wider text-zinc-400">
            <MessageSquare className="h-3.5 w-3.5" />
            Conversación y seguimiento ({detalle.comentarios.length})
          </h3>

          {detalle.comentarios.length === 0 ? (
            <p className="vidrio-interno rounded-xl p-3 text-center text-xs text-zinc-500">
              Aún no hay respuestas. Cuando el desarrollador responda aparecerá aquí.
            </p>
          ) : (
            <div className="space-y-2">
              {detalle.comentarios.map((c) => {
                const esAdmin = c.autor_rol === 'administrador';
                return (
                  <div
                    key={c.id}
                    className={`rounded-xl border p-3 text-xs ${
                      esAdmin
                        ? 'border-cyan-400/25 bg-cyan-500/10'
                        : 'border-white/10 bg-black/25'
                    }`}
                  >
                    <div className="mb-1 flex items-center justify-between text-[11px]">
                      <span className="font-semibold text-zinc-100">
                        {c.autor_nombre}{' '}
                        <span className="font-normal text-zinc-400">
                          ({esAdmin ? 'Desarrollo' : 'Oficina'})
                        </span>
                      </span>
                      <span className="text-zinc-500">{formatearFechaHora(c.creado_en)}</span>
                    </div>
                    <p className="whitespace-pre-wrap text-zinc-200">{c.mensaje}</p>
                  </div>
                );
              })}
            </div>
          )}
        </div>
      </div>

      <form
        onSubmit={enviarComentario}
        className="flex gap-2 border-t border-white/10 bg-black/20 p-3"
      >
        <input
          value={mensaje}
          disabled={enviando}
          onChange={(ev) => setMensaje(ev.target.value)}
          placeholder="Agrega detalles o responde al equipo de desarrollo..."
          className="vidrio-entrada flex-1 rounded-xl px-3 py-2 text-xs"
        />
        <button
          type="submit"
          disabled={enviando || !mensaje.trim()}
          className="nexo-btn-primario inline-flex items-center gap-1.5 rounded-xl px-3.5 py-2 text-xs font-medium"
        >
          <Send className="h-3.5 w-3.5" />
          Enviar
        </button>
      </form>

      <VisorCaptura
        abierto={Boolean(visor)}
        titulo={visor?.titulo ?? ''}
        srcDataUrl={visor?.src ?? null}
        alCerrar={() => setVisor(null)}
      />
    </div>
  );
}
