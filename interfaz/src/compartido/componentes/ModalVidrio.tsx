import { X } from 'lucide-react';
import { useEffect, type ReactNode } from 'react';

interface PropsModalVidrio {
  abierto: boolean;
  titulo: string;
  subtitulo?: string;
  anchoMaximo?: string;
  alCerrar: () => void;
  children: ReactNode;
  pie?: ReactNode;
}

/** Modal translúcido reutilizable con cierre por tecla Esc o clic en el fondo. */
export function ModalVidrio({
  abierto,
  titulo,
  subtitulo,
  anchoMaximo = 'max-w-2xl',
  alCerrar,
  children,
  pie,
}: PropsModalVidrio) {
  useEffect(() => {
    if (!abierto) return;
    const manejarTecla = (ev: KeyboardEvent) => {
      if (ev.key === 'Escape') {
        ev.stopPropagation();
        alCerrar();
      }
    };
    window.addEventListener('keydown', manejarTecla);
    return () => window.removeEventListener('keydown', manejarTecla);
  }, [abierto, alCerrar]);

  if (!abierto) return null;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/65 p-4 backdrop-blur-sm"
      onMouseDown={(ev) => {
        if (ev.target === ev.currentTarget) alCerrar();
      }}
    >
      <div
        className={`vidrio-modal animar-entrada flex max-h-[90vh] w-full ${anchoMaximo} flex-col overflow-hidden rounded-2xl`}
      >
        <div className="flex items-start justify-between border-b border-white/10 px-5 py-4">
          <div>
            <h2 className="text-base font-semibold text-zinc-100">{titulo}</h2>
            {subtitulo && <p className="mt-0.5 text-xs text-zinc-400">{subtitulo}</p>}
          </div>
          <button
            type="button"
            onClick={alCerrar}
            className="vidrio-pildora rounded-lg p-1.5 text-zinc-400 hover:text-zinc-100"
            title="Cerrar (Esc)"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="flex-1 overflow-y-auto px-5 py-4">{children}</div>

        {pie && (
          <div className="flex items-center justify-end gap-2.5 border-t border-white/10 bg-black/20 px-5 py-3.5">
            {pie}
          </div>
        )}
      </div>
    </div>
  );
}
