import { Check, Copy, X, ZoomIn, ZoomOut } from 'lucide-react';
import { useEffect, useState } from 'react';

interface PropsVisorCaptura {
  abierto: boolean;
  titulo: string;
  srcDataUrl: string | null;
  alCerrar: () => void;
}

/** Lightbox ampliable para inspeccionar capturas de pantalla y copiarlas al portapapeles. */
export function VisorCaptura({ abierto, titulo, srcDataUrl, alCerrar }: PropsVisorCaptura) {
  const [zoom, setZoom] = useState(1);
  const [copiado, setCopiado] = useState(false);

  useEffect(() => {
    if (!abierto) {
      setZoom(1);
      setCopiado(false);
      return;
    }
    const manejarTecla = (ev: KeyboardEvent) => {
      if (ev.key === 'Escape') {
        ev.stopPropagation();
        alCerrar();
      }
    };
    window.addEventListener('keydown', manejarTecla);
    return () => window.removeEventListener('keydown', manejarTecla);
  }, [abierto, alCerrar]);

  if (!abierto || !srcDataUrl) return null;

  async function copiarAlPortapapeles() {
    if (!srcDataUrl) return;
    try {
      const resp = await fetch(srcDataUrl);
      const blob = await resp.blob();
      if (typeof ClipboardItem !== 'undefined' && navigator.clipboard?.write) {
        await navigator.clipboard.write([new ClipboardItem({ [blob.type]: blob })]);
        setCopiado(true);
        setTimeout(() => setCopiado(false), 2000);
      }
    } catch {
      // Silencioso si el WebView restringe clipboard binario
    }
  }

  return (
    <div
      className="fixed inset-0 z-[60] flex flex-col bg-black/85 backdrop-blur-md"
      onMouseDown={(ev) => {
        if (ev.target === ev.currentTarget) alCerrar();
      }}
    >
      <div className="flex items-center justify-between border-b border-white/10 px-5 py-3">
        <span className="truncate text-sm font-medium text-zinc-200">{titulo}</span>
        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => setZoom((z) => Math.max(0.5, Number((z - 0.25).toFixed(2))))}
            className="vidrio-pildora rounded-lg p-2 text-zinc-300"
            title="Alejar"
          >
            <ZoomOut className="h-4 w-4" />
          </button>
          <span className="min-w-[48px] text-center text-xs text-zinc-400">
            {Math.round(zoom * 100)}%
          </span>
          <button
            type="button"
            onClick={() => setZoom((z) => Math.min(3, Number((z + 0.25).toFixed(2))))}
            className="vidrio-pildora rounded-lg p-2 text-zinc-300"
            title="Acercar"
          >
            <ZoomIn className="h-4 w-4" />
          </button>
          <button
            type="button"
            onClick={copiarAlPortapapeles}
            className="vidrio-pildora inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-medium text-zinc-200"
          >
            {copiado ? <Check className="h-3.5 w-3.5 text-emerald-400" /> : <Copy className="h-3.5 w-3.5" />}
            {copiado ? 'Copiada' : 'Copiar imagen'}
          </button>
          <button
            type="button"
            onClick={alCerrar}
            className="vidrio-pildora rounded-lg p-2 text-zinc-300 hover:text-white"
            title="Cerrar (Esc)"
          >
            <X className="h-4 w-4" />
          </button>
        </div>
      </div>

      <div className="flex flex-1 items-center justify-center overflow-auto p-6">
        <img
          src={srcDataUrl}
          alt={titulo}
          style={{ transform: `scale(${zoom})`, transformOrigin: 'center center' }}
          className="max-h-full max-w-full rounded-lg object-contain shadow-2xl transition-transform duration-150"
        />
      </div>
    </div>
  );
}
