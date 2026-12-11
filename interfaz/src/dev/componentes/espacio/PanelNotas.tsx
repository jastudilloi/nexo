import { InsigniaTipoNota } from '@compartido/componentes/InsigniaEstado';
import type { Nota, TipoNota } from '@compartido/tipos/dominio';
import { formatearFechaCorta } from '@compartido/utilidades/formatos';
import { Calendar, Check, Plus, Ticket, Trash2 } from 'lucide-react';
import { useState, type FormEvent, type RefObject } from 'react';

interface PropsPanelNotas {
  notas: Nota[];
  inputRef: RefObject<HTMLInputElement | null>;
  alCrearNota: (contenido: string, tipo: TipoNota, fechaLimite?: string | null) => Promise<void>;
  alAlternarNota: (nota: Nota) => Promise<void>;
  alEliminarNota: (id: number) => Promise<void>;
}

export function PanelNotas({
  notas,
  inputRef,
  alCrearNota,
  alAlternarNota,
  alEliminarNota,
}: PropsPanelNotas) {
  const [contenido, setContenido] = useState('');
  const [tipo, setTipo] = useState<TipoNota>('general');
  const [fechaLimite, setFechaLimite] = useState('');
  const [mostrarCompletadas, setMostrarCompletadas] = useState(true);
  const [creando, setCreando] = useState(false);

  async function enviar(ev: FormEvent) {
    ev.preventDefault();
    if (!contenido.trim() || creando) return;
    setCreando(true);
    try {
      await alCrearNota(contenido.trim(), tipo, fechaLimite || null);
      setContenido('');
      setFechaLimite('');
    } finally {
      setCreando(false);
    }
  }

  const visibles = mostrarCompletadas ? notas : notas.filter((n) => !n.completada);
  const pendientes = notas.filter((n) => !n.completada).length;

  return (
    <div className="flex h-full flex-col gap-3 overflow-hidden">
      <form onSubmit={enviar} className="vidrio-interno space-y-2 rounded-xl p-3">
        <div className="flex gap-2">
          <input
            ref={inputRef}
            value={contenido}
            onChange={(ev) => setContenido(ev.target.value)}
            placeholder="Agregar nota técnica, mejora o bug (tecla N)..."
            className="vidrio-entrada flex-1 rounded-xl px-3 py-1.5 text-xs"
          />
          <button
            type="submit"
            disabled={!contenido.trim() || creando}
            className="nexo-btn-primario inline-flex items-center gap-1 rounded-xl px-3 py-1.5 text-xs font-medium"
          >
            <Plus className="h-3.5 w-3.5" />
            Agregar
          </button>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
          <div className="flex items-center gap-1.5">
            {(['general', 'mejora', 'error', 'actualizacion'] as const).map((t) => (
              <button
                key={t}
                type="button"
                onClick={() => setTipo(t)}
                className={`rounded-lg px-2 py-0.5 text-[11px] capitalize ${
                  tipo === t ? 'nexo-pildora-activa text-white' : 'vidrio-pildora text-zinc-400'
                }`}
              >
                {t === 'actualizacion' ? 'Actualización' : t}
              </button>
            ))}
          </div>

          <label className="inline-flex items-center gap-1.5 text-[11px] text-zinc-400">
            <Calendar className="h-3 w-3" />
            <input
              type="date"
              value={fechaLimite}
              onChange={(ev) => setFechaLimite(ev.target.value)}
              className="vidrio-entrada rounded-lg px-2 py-0.5 text-[11px]"
            />
          </label>
        </div>
      </form>

      <div className="flex items-center justify-between px-1 text-xs text-zinc-400">
        <span>
          {pendientes} pendiente(s) · {notas.length} total
        </span>
        <button
          type="button"
          onClick={() => setMostrarCompletadas((v) => !v)}
          className="text-[11px] text-zinc-300 hover:text-white"
        >
          {mostrarCompletadas ? 'Ocultar completadas' : 'Mostrar completadas'}
        </button>
      </div>

      <div className="flex-1 space-y-1.5 overflow-y-auto pr-1">
        {visibles.length === 0 ? (
          <p className="vidrio-interno rounded-xl p-6 text-center text-xs text-zinc-500">
            No hay notas para mostrar en este proyecto.
          </p>
        ) : (
          visibles.map((nota) => (
            <div
              key={nota.id}
              className="vidrio-interno flex items-start justify-between gap-2.5 rounded-xl px-3 py-2.5"
            >
              <div className="flex min-w-0 items-start gap-2.5">
                <button
                  type="button"
                  onClick={() => void alAlternarNota(nota)}
                  className={`mt-0.5 flex h-4 w-4 shrink-0 items-center justify-center rounded border ${
                    nota.completada
                      ? 'border-emerald-400 bg-emerald-500/30 text-emerald-300'
                      : 'border-white/25 text-transparent hover:border-white/50'
                  }`}
                >
                  <Check className="h-3 w-3" />
                </button>
                <div className="min-w-0 space-y-1">
                  <p
                    className={`text-xs leading-relaxed ${
                      nota.completada ? 'text-zinc-500 line-through' : 'text-zinc-100'
                    }`}
                  >
                    {nota.contenido}
                  </p>
                  <div className="flex flex-wrap items-center gap-1.5">
                    <InsigniaTipoNota tipo={nota.tipo} />
                    {nota.ticket_remoto_id && (
                      <span className="inline-flex items-center gap-1 rounded bg-sky-500/15 px-1.5 py-0.5 text-[10px] text-sky-300">
                        <Ticket className="h-2.5 w-2.5" />
                        Ticket #{nota.ticket_remoto_id}
                      </span>
                    )}
                    {nota.fecha_limite && (
                      <span className="text-[10px] text-amber-300">
                        Límite: {formatearFechaCorta(nota.fecha_limite)}
                      </span>
                    )}
                    {nota.release_id && (
                      <span className="text-[10px] text-emerald-300">Documentada en release</span>
                    )}
                  </div>
                </div>
              </div>

              <button
                type="button"
                onClick={() => void alEliminarNota(nota.id)}
                className="shrink-0 rounded-lg p-1 text-zinc-500 hover:bg-red-500/15 hover:text-red-300"
                title="Eliminar nota"
              >
                <Trash2 className="h-3.5 w-3.5" />
              </button>
            </div>
          ))
        )}
      </div>
    </div>
  );
}
