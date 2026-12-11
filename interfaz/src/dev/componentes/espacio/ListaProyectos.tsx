import { InsigniaEstadoProyecto } from '@compartido/componentes/InsigniaEstado';
import type { AmbitoProyecto, EstadoProyecto, Proyecto } from '@compartido/tipos/dominio';
import { ETIQUETA_ESTADO_PROYECTO } from '@compartido/utilidades/formatos';
import { Globe, Plus, Search } from 'lucide-react';
import { useMemo, useState } from 'react';

interface PropsListaProyectos {
  proyectos: Proyecto[];
  seleccionadoId: number | null;
  alSeleccionar: (id: number) => void;
  alNuevoProyecto: () => void;
}

const FILTROS_ESTADO: Array<'todos' | EstadoProyecto> = [
  'todos',
  'produccion',
  'pruebas',
  'mantenimiento',
  'finalizado',
  'cancelado',
];

export function ListaProyectos({
  proyectos,
  seleccionadoId,
  alSeleccionar,
  alNuevoProyecto,
}: PropsListaProyectos) {
  const [busqueda, setBusqueda] = useState('');
  const [filtroEstado, setFiltroEstado] = useState<'todos' | EstadoProyecto>('todos');
  const [filtroAmbito, setFiltroAmbito] = useState<'todos' | AmbitoProyecto>('todos');

  const filtrados = useMemo(() => {
    const q = busqueda.trim().toLowerCase();
    return proyectos.filter((p) => {
      if (filtroEstado !== 'todos' && p.estado !== filtroEstado) return false;
      if (filtroAmbito !== 'todos' && p.ambito !== filtroAmbito) return false;
      if (
        q &&
        !p.nombre.toLowerCase().includes(q) &&
        !p.repositorio_github.toLowerCase().includes(q)
      ) {
        return false;
      }
      return true;
    });
  }, [busqueda, filtroAmbito, filtroEstado, proyectos]);

  return (
    <aside className="vidrio-tarjeta flex h-full flex-col overflow-hidden rounded-2xl">
      <div className="space-y-2.5 border-b border-white/10 p-3.5">
        <div className="flex items-center justify-between">
          <h2 className="text-xs font-semibold uppercase tracking-wider text-zinc-300">
            Proyectos ({proyectos.length})
          </h2>
          <button
            type="button"
            onClick={alNuevoProyecto}
            className="nexo-btn-primario inline-flex items-center gap-1 rounded-lg px-2.5 py-1 text-[11px] font-medium"
          >
            <Plus className="h-3.5 w-3.5" />
            Nuevo
          </button>
        </div>

        <div className="relative">
          <Search className="pointer-events-none absolute top-2 left-2.5 h-3.5 w-3.5 text-zinc-400" />
          <input
            value={busqueda}
            onChange={(ev) => setBusqueda(ev.target.value)}
            placeholder="Filtrar proyectos..."
            className="vidrio-entrada w-full rounded-xl py-1.5 pr-2.5 pl-8 text-xs"
          />
        </div>

        <div className="flex gap-1">
          {(['todos', 'personal', 'oficina'] as const).map((amb) => (
            <button
              key={amb}
              type="button"
              onClick={() => setFiltroAmbito(amb)}
              className={`flex-1 rounded-lg py-1 text-[11px] capitalize ${
                filtroAmbito === amb
                  ? 'nexo-pildora-activa font-medium text-white'
                  : 'vidrio-pildora text-zinc-400'
              }`}
            >
              {amb === 'todos' ? 'Todos' : amb === 'personal' ? 'Personal' : 'Oficina'}
            </button>
          ))}
        </div>

        <div className="flex flex-wrap gap-1">
          {FILTROS_ESTADO.map((est) => (
            <button
              key={est}
              type="button"
              onClick={() => setFiltroEstado(est)}
              className={`rounded-lg px-2 py-0.5 text-[10px] ${
                filtroEstado === est
                  ? 'nexo-insignia-acento font-semibold'
                  : 'bg-white/5 text-zinc-400 hover:text-zinc-200'
              }`}
            >
              {est === 'todos' ? 'Todos' : ETIQUETA_ESTADO_PROYECTO[est]}
            </button>
          ))}
        </div>
      </div>

      <div className="flex-1 space-y-1.5 overflow-y-auto p-2.5">
        {filtrados.length === 0 ? (
          <p className="p-4 text-center text-xs text-zinc-500">
            No hay proyectos con estos filtros.
          </p>
        ) : (
          filtrados.map((p) => {
            const activo = p.id === seleccionadoId;
            const publicado = p.publicar_en_oficina && p.estado === 'produccion';
            return (
              <button
                key={p.id}
                type="button"
                onClick={() => alSeleccionar(p.id)}
                className={`flex w-full flex-col gap-1.5 rounded-xl p-2.5 text-left transition ${
                  activo
                    ? 'nexo-pildora-activa'
                    : 'vidrio-interno vidrio-interno-interactivo'
                }`}
              >
                <div className="flex items-center justify-between gap-2">
                  <span className="truncate text-xs font-semibold text-zinc-100">{p.nombre}</span>
                  <span className="shrink-0 font-mono text-[10px] text-zinc-400">
                    {p.version}
                  </span>
                </div>

                <div className="flex items-center justify-between gap-1.5">
                  <InsigniaEstadoProyecto estado={p.estado} />
                  <div className="flex items-center gap-1.5 text-[10px] text-zinc-400">
                    {publicado && (
                      <span
                        className="inline-flex items-center gap-0.5 text-emerald-300"
                        title="Publicado en el catálogo de Oficina"
                      >
                        <Globe className="h-3 w-3" />
                      </span>
                    )}
                    {(p.notas_pendientes ?? 0) > 0 && (
                      <span className="rounded bg-white/10 px-1.5 py-0.5 text-zinc-300">
                        {p.notas_pendientes}
                      </span>
                    )}
                  </div>
                </div>
              </button>
            );
          })
        )}
      </div>
    </aside>
  );
}
