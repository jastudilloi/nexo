import { InsigniaEstadoProyecto } from '@compartido/componentes/InsigniaEstado';
import { ModalVidrio } from '@compartido/componentes/ModalVidrio';
import type { Proyecto } from '@compartido/tipos/dominio';
import { CalendarPlus, FolderPlus, Inbox, Search } from 'lucide-react';
import { useMemo, useState } from 'react';

interface PropsPaletaComandos {
  abierto: boolean;
  proyectos: Proyecto[];
  alCerrar: () => void;
  alAbrirProyecto: (id: number) => void;
  alNuevoProyecto: () => void;
  alNuevoEvento: () => void;
  alIrATickets: () => void;
}

export function PaletaComandos({
  abierto,
  proyectos,
  alCerrar,
  alAbrirProyecto,
  alNuevoProyecto,
  alNuevoEvento,
  alIrATickets,
}: PropsPaletaComandos) {
  const [consulta, setConsulta] = useState('');

  const resultados = useMemo(() => {
    const q = consulta.trim().toLowerCase();
    if (!q) return proyectos.slice(0, 7);
    return proyectos
      .filter(
        (p) =>
          p.nombre.toLowerCase().includes(q) ||
          p.repositorio_github.toLowerCase().includes(q) ||
          p.estado.toLowerCase().includes(q)
      )
      .slice(0, 8);
  }, [consulta, proyectos]);

  return (
    <ModalVidrio
      abierto={abierto}
      titulo="Paleta rápida"
      subtitulo="Salta a cualquier proyecto o ejecuta una acción inmediata"
      anchoMaximo="max-w-xl"
      alCerrar={() => {
        setConsulta('');
        alCerrar();
      }}
    >
      <div className="space-y-4">
        <div className="relative">
          <Search className="pointer-events-none absolute top-2.5 left-3 h-4 w-4 text-zinc-400" />
          <input
            autoFocus
            value={consulta}
            onChange={(ev) => setConsulta(ev.target.value)}
            placeholder="Buscar proyecto, repositorio GitHub o estado..."
            className="vidrio-entrada w-full rounded-xl py-2 pr-3 pl-9 text-sm"
          />
        </div>

        <div className="grid grid-cols-3 gap-2">
          <button
            type="button"
            onClick={() => {
              alCerrar();
              alNuevoProyecto();
            }}
            className="vidrio-pildora flex items-center justify-center gap-1.5 rounded-xl px-3 py-2 text-xs font-medium text-zinc-200"
          >
            <FolderPlus className="nexo-acento-texto h-3.5 w-3.5" />
            Nuevo proyecto
          </button>
          <button
            type="button"
            onClick={() => {
              alCerrar();
              alNuevoEvento();
            }}
            className="vidrio-pildora flex items-center justify-center gap-1.5 rounded-xl px-3 py-2 text-xs font-medium text-zinc-200"
          >
            <CalendarPlus className="nexo-acento-texto h-3.5 w-3.5" />
            Nuevo evento
          </button>
          <button
            type="button"
            onClick={() => {
              alCerrar();
              alIrATickets();
            }}
            className="vidrio-pildora flex items-center justify-center gap-1.5 rounded-xl px-3 py-2 text-xs font-medium text-zinc-200"
          >
            <Inbox className="nexo-acento-texto h-3.5 w-3.5" />
            Bandeja tickets
          </button>
        </div>

        <div className="space-y-1.5">
          <p className="text-[11px] font-medium uppercase tracking-wider text-zinc-400">
            Proyectos ({resultados.length})
          </p>
          {resultados.length === 0 ? (
            <p className="vidrio-interno rounded-xl p-4 text-center text-xs text-zinc-400">
              No hay proyectos que coincidan con "{consulta}".
            </p>
          ) : (
            resultados.map((p) => (
              <button
                key={p.id}
                type="button"
                onClick={() => {
                  setConsulta('');
                  alCerrar();
                  alAbrirProyecto(p.id);
                }}
                className="vidrio-interno vidrio-interno-interactivo flex w-full items-center justify-between rounded-xl px-3 py-2.5 text-left"
              >
                <div className="min-w-0">
                  <div className="flex items-center gap-2">
                    <span className="truncate text-sm font-medium text-zinc-100">{p.nombre}</span>
                    <span className="text-[11px] text-zinc-400">{p.version}</span>
                  </div>
                  {p.repositorio_github && (
                    <span className="block truncate text-[11px] text-zinc-400">
                      {p.repositorio_github}
                    </span>
                  )}
                </div>
                <InsigniaEstadoProyecto estado={p.estado} />
              </button>
            ))
          )}
        </div>
      </div>
    </ModalVidrio>
  );
}
