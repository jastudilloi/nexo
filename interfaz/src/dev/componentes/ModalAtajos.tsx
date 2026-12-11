import { ModalVidrio } from '@compartido/componentes/ModalVidrio';
import { COMMITS_CONVENCIONALES_ES } from '@compartido/utilidades/formatos';
import { Check, Copy } from 'lucide-react';
import { useState } from 'react';

interface PropsModalAtajos {
  abierto: boolean;
  alCerrar: () => void;
}

const ATAJOS = [
  { tecla: 'Ctrl + K', descripcion: 'Abrir paleta rápida de proyectos y acciones' },
  { tecla: 'N', descripcion: 'Enfocar alta rápida de nota en el proyecto activo' },
  { tecla: 'F', descripcion: 'Alternar entre Notas y Archivos en el espacio de trabajo' },
  { tecla: 'T', descripcion: 'Ir a la bandeja de Tickets de Oficina' },
  { tecla: '?', descripcion: 'Mostrar esta guía de atajos y Conventional Commits' },
  { tecla: 'Esc', descripcion: 'Cerrar modal o visor activo' },
];

export function ModalAtajos({ abierto, alCerrar }: PropsModalAtajos) {
  const [copiado, setCopiado] = useState<string | null>(null);

  async function copiarEjemplo(texto: string) {
    try {
      await navigator.clipboard.writeText(texto);
      setCopiado(texto);
      setTimeout(() => setCopiado(null), 1500);
    } catch {
      // Ignorar si clipboard no disponible
    }
  }

  return (
    <ModalVidrio
      abierto={abierto}
      titulo="Atajos de teclado y Conventional Commits"
      subtitulo="Referencia rápida en español para agilizar tu flujo diario"
      anchoMaximo="max-w-2xl"
      alCerrar={alCerrar}
    >
      <div className="space-y-5">
        <div>
          <h3 className="mb-2 text-xs font-semibold uppercase tracking-wider text-zinc-400">
            Atajos globales
          </h3>
          <div className="grid gap-2 sm:grid-cols-2">
            {ATAJOS.map((a) => (
              <div
                key={a.tecla}
                className="vidrio-interno flex items-center justify-between rounded-xl px-3 py-2"
              >
                <span className="text-xs text-zinc-300">{a.descripcion}</span>
                <kbd className="nexo-insignia-acento ml-2 shrink-0 rounded-md px-2 py-0.5 text-[11px] font-semibold">
                  {a.tecla}
                </kbd>
              </div>
            ))}
          </div>
        </div>

        <div>
          <h3 className="mb-2 text-xs font-semibold uppercase tracking-wider text-zinc-400">
            Guía de Conventional Commits en español
          </h3>
          <div className="space-y-1.5">
            {COMMITS_CONVENCIONALES_ES.map((c) => (
              <div
                key={c.tipo}
                className="vidrio-interno flex items-center justify-between gap-2 rounded-xl px-3 py-2"
              >
                <div className="flex items-center gap-2.5 overflow-hidden">
                  <span className="nexo-insignia-acento w-16 shrink-0 rounded px-1.5 py-0.5 text-center font-mono text-[11px] font-semibold">
                    {c.tipo}
                  </span>
                  <code className="truncate text-xs text-zinc-300">{c.ejemplo}</code>
                </div>
                <button
                  type="button"
                  onClick={() => copiarEjemplo(c.ejemplo)}
                  className="vidrio-pildora shrink-0 rounded-lg p-1.5 text-zinc-400 hover:text-white"
                  title="Copiar ejemplo"
                >
                  {copiado === c.ejemplo ? (
                    <Check className="h-3.5 w-3.5 text-emerald-400" />
                  ) : (
                    <Copy className="h-3.5 w-3.5" />
                  )}
                </button>
              </div>
            ))}
          </div>
        </div>
      </div>
    </ModalVidrio>
  );
}
