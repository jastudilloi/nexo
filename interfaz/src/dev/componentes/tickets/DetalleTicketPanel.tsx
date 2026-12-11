import { abrirEnlaceExterno, extraerMensajeError } from '@compartido/api/puente_tauri';
import {
  InsigniaEstadoTicket,
  InsigniaPrioridadTicket,
  InsigniaTipoTicket,
} from '@compartido/componentes/InsigniaEstado';
import { VisorCaptura } from '@compartido/componentes/VisorCaptura';
import type {
  DetalleTicket,
  EstadoTicket,
  PrioridadTicket,
  Proyecto,
  Ticket,
} from '@compartido/tipos/dominio';
import {
  ETIQUETA_ESTADO_TICKET,
  ETIQUETA_PRIORIDAD_TICKET,
  formatearBytes,
  formatearFechaHora,
} from '@compartido/utilidades/formatos';
import { comandosDev } from '@dev/servicios/comandos_dev';
import {
  ExternalLink,
  GitBranch,
  Image as ImageIcon,
  MessageSquare,
  Send,
  StickyNote,
} from 'lucide-react';
import { useEffect, useState, type FormEvent } from 'react';

interface PropsDetalleTicketPanel {
  ticketId: number;
  conectadaVps: boolean;
  proyectos: Proyecto[];
  alActualizado: () => Promise<void>;
  alNotificar: (tipo: 'exito' | 'error' | 'info', texto: string) => void;
}

const ESTADOS_TICKET: EstadoTicket[] = [
  'nuevo',
  'en_revision',
  'en_progreso',
  'resuelto',
  'rechazado',
];
const PRIORIDADES: PrioridadTicket[] = ['baja', 'media', 'alta', 'urgente'];

export function DetalleTicketPanel({
  ticketId,
  conectadaVps,
  proyectos,
  alActualizado,
  alNotificar,
}: PropsDetalleTicketPanel) {
  const [detalle, setDetalle] = useState<DetalleTicket | null>(null);
  const [cargando, setCargando] = useState(true);
  const [capturasUrl, setCapturasUrl] = useState<Record<number, string>>({});
  const [visor, setVisor] = useState<{ titulo: string; src: string } | null>(null);
  const [comentario, setComentario] = useState('');
  const [proyectoDestinoId, setProyectoDestinoId] = useState<string>('');
  const [ocupado, setOcupado] = useState(false);

  async function cargarDetalle() {
    setCargando(true);
    try {
      const d = await comandosDev.obtenerDetalleTicketOficina(ticketId);
      setDetalle(d);

      const coincidente = proyectos.find((p) => p.clave_sync === d.ticket.app_clave_sync);
      setProyectoDestinoId(coincidente ? String(coincidente.id) : '');

      if (conectadaVps && d.adjuntos.length > 0) {
        const entradas = await Promise.all(
          d.adjuntos.map(async (adj) => {
            try {
              const url = await comandosDev.obtenerCapturaTicketDataUrl(adj.id);
              return [adj.id, url] as const;
            } catch {
              return [adj.id, ''] as const;
            }
          })
        );
        const mapa: Record<number, string> = {};
        for (const [id, url] of entradas) {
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
    void cargarDetalle();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [ticketId, conectadaVps]);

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

  const t: Ticket = detalle.ticket;
  const proyectoIdElegido = proyectoDestinoId ? Number(proyectoDestinoId) : undefined;

  async function cambiarEstado(nuevoEstado: EstadoTicket) {
    try {
      await comandosDev.actualizarTicketOficina(t.id, { estado: nuevoEstado });
      await cargarDetalle();
      await alActualizado();
      alNotificar('exito', `Estado actualizado a "${ETIQUETA_ESTADO_TICKET[nuevoEstado]}".`);
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
    }
  }

  async function cambiarPrioridad(nuevaPrioridad: PrioridadTicket) {
    try {
      await comandosDev.actualizarTicketOficina(t.id, { prioridad: nuevaPrioridad });
      await cargarDetalle();
      await alActualizado();
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
    }
  }

  async function enviarComentario(ev: FormEvent) {
    ev.preventDefault();
    if (!comentario.trim() || ocupado) return;
    setOcupado(true);
    try {
      await comandosDev.comentarTicketOficina(t.id, comentario.trim());
      setComentario('');
      await cargarDetalle();
      alNotificar('exito', 'Respuesta enviada a la oficina.');
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
    } finally {
      setOcupado(false);
    }
  }

  async function convertirANota() {
    setOcupado(true);
    try {
      await comandosDev.convertirTicketANota(t.id, proyectoIdElegido);
      alNotificar('exito', `Ticket ${t.codigo} convertido en nota técnica.`);
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
    } finally {
      setOcupado(false);
    }
  }

  async function publicarGithubIssue() {
    setOcupado(true);
    try {
      const actualizado = await comandosDev.publicarTicketGithubIssue(
        t.id,
        proyectoIdElegido
      );
      await cargarDetalle();
      await alActualizado();
      alNotificar(
        'exito',
        `Issue #${actualizado.github_issue_numero ?? ''} creado en GitHub.`
      );
    } catch (err) {
      alNotificar('error', extraerMensajeError(err));
    } finally {
      setOcupado(false);
    }
  }

  return (
    <div className="vidrio-tarjeta flex h-full flex-col overflow-hidden rounded-2xl">
      <div className="space-y-3 border-b border-white/10 p-4">
        <div className="flex flex-wrap items-start justify-between gap-2">
          <div className="space-y-1">
            <div className="flex flex-wrap items-center gap-2">
              <span className="nexo-insignia-acento rounded-md px-2 py-0.5 font-mono text-xs font-semibold">
                {t.codigo}
              </span>
              <InsigniaTipoTicket tipo={t.tipo} />
              <InsigniaPrioridadTicket prioridad={t.prioridad} />
              <InsigniaEstadoTicket estado={t.estado} />
            </div>
            <h2 className="text-base font-semibold text-zinc-100">{t.titulo}</h2>
            <p className="text-xs text-zinc-400">
              <strong className="text-zinc-200">{t.app_nombre}</strong> ({t.app_version}) ·
              Reportado por <strong className="text-zinc-200">{t.reportado_por}</strong>
              {t.area_oficina ? ` (${t.area_oficina})` : ''} ·{' '}
              {formatearFechaHora(t.creado_en)}
            </p>
          </div>

          {t.github_issue_url && (
            <button
              type="button"
              onClick={() => void abrirEnlaceExterno(t.github_issue_url!)}
              className="inline-flex items-center gap-1.5 rounded-xl border border-emerald-400/35 bg-emerald-500/15 px-3 py-1.5 text-xs font-medium text-emerald-300"
            >
              <GitBranch className="h-3.5 w-3.5" />
              Issue #{t.github_issue_numero}
              <ExternalLink className="h-3 w-3" />
            </button>
          )}
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <select
            value={t.estado}
            disabled={!conectadaVps}
            onChange={(ev) => void cambiarEstado(ev.target.value as EstadoTicket)}
            className="vidrio-entrada rounded-xl px-2.5 py-1.5 text-xs disabled:opacity-50"
          >
            {ESTADOS_TICKET.map((e) => (
              <option key={e} value={e}>
                Estado: {ETIQUETA_ESTADO_TICKET[e]}
              </option>
            ))}
          </select>

          <select
            value={t.prioridad}
            disabled={!conectadaVps}
            onChange={(ev) => void cambiarPrioridad(ev.target.value as PrioridadTicket)}
            className="vidrio-entrada rounded-xl px-2.5 py-1.5 text-xs disabled:opacity-50"
          >
            {PRIORIDADES.map((p) => (
              <option key={p} value={p}>
                Prioridad: {ETIQUETA_PRIORIDAD_TICKET[p]}
              </option>
            ))}
          </select>

          <select
            value={proyectoDestinoId}
            onChange={(ev) => setProyectoDestinoId(ev.target.value)}
            className="vidrio-entrada rounded-xl px-2.5 py-1.5 text-xs"
            title="Proyecto local vinculado"
          >
            <option value="">Proyecto automático (por app)</option>
            {proyectos.map((p) => (
              <option key={p.id} value={p.id}>
                {p.nombre} {p.repositorio_github ? `(${p.repositorio_github})` : ''}
              </option>
            ))}
          </select>

          <button
            type="button"
            disabled={ocupado}
            onClick={convertirANota}
            className="vidrio-pildora inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs text-zinc-200"
          >
            <StickyNote className="h-3.5 w-3.5" />
            Convertir en Nota
          </button>

          {!t.github_issue_url && (
            <button
              type="button"
              disabled={ocupado || !conectadaVps}
              onClick={publicarGithubIssue}
              className="nexo-btn-primario ml-auto inline-flex items-center gap-1.5 rounded-xl px-3.5 py-1.5 text-xs font-medium"
            >
              <GitBranch className="h-3.5 w-3.5" />
              Publicar en GitHub Issues
            </button>
          )}
        </div>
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
            {!conectadaVps ? (
              <p className="vidrio-interno rounded-xl p-3 text-xs text-zinc-400">
                Conéctate a la VPS para descargar y visualizar las capturas adjuntas.
              </p>
            ) : (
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
            )}
          </div>
        )}

        <div className="space-y-2.5">
          <h3 className="flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-wider text-zinc-400">
            <MessageSquare className="h-3.5 w-3.5" />
            Seguimiento y respuestas ({detalle.comentarios.length})
          </h3>

          {detalle.comentarios.length === 0 ? (
            <p className="vidrio-interno rounded-xl p-3 text-center text-xs text-zinc-500">
              Todavía no hay mensajes en este ticket.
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
                        ? 'border-rose-400/25 bg-rose-500/10'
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
          value={comentario}
          disabled={!conectadaVps || ocupado}
          onChange={(ev) => setComentario(ev.target.value)}
          placeholder={
            conectadaVps
              ? 'Escribe una respuesta visible para la oficina...'
              : 'Conéctate a la VPS para responder tickets'
          }
          className="vidrio-entrada flex-1 rounded-xl px-3 py-2 text-xs disabled:opacity-50"
        />
        <button
          type="submit"
          disabled={!conectadaVps || ocupado || !comentario.trim()}
          className="nexo-btn-primario inline-flex items-center gap-1.5 rounded-xl px-3.5 py-2 text-xs font-medium"
        >
          <Send className="h-3.5 w-3.5" />
          Responder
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
