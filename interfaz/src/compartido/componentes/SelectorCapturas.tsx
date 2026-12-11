import { formatearBytes } from '@compartido/utilidades/formatos';
import { ImagePlus, Trash2, UploadCloud } from 'lucide-react';
import { useEffect, useRef, useState, type ClipboardEvent, type DragEvent } from 'react';

export interface CapturaSeleccionada {
  idLocal: string;
  nombre: string;
  tipoMime: string;
  tamano: number;
  previewUrl: string;
  archivo: File;
}

interface PropsSelectorCapturas {
  capturas: CapturaSeleccionada[];
  alCambiar: (siguiente: CapturaSeleccionada[]) => void;
  maximo?: number;
  maxBytes?: number;
}

const MIMES_VALIDOS = new Set(['image/png', 'image/jpeg', 'image/webp']);

/** Selector de capturas con soporte para clic, arrastrar/soltar y pegado directo (`Ctrl+V`). */
export function SelectorCapturas({
  capturas,
  alCambiar,
  maximo = 5,
  maxBytes = 8 * 1024 * 1024,
}: PropsSelectorCapturas) {
  const inputRef = useRef<HTMLInputElement>(null);
  const [arrastrando, setArrastrando] = useState(false);
  const [aviso, setAviso] = useState<string | null>(null);

  useEffect(() => {
    return () => {
      for (const c of capturas) {
        URL.revokeObjectURL(c.previewUrl);
      }
    };
    // Solo al desmontar el contenedor si quedaran URLs vivas
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  function agregarArchivos(lista: FileList | File[]) {
    setAviso(null);
    const nuevos: CapturaSeleccionada[] = [];
    const actuales = [...capturas];

    for (const archivo of Array.from(lista)) {
      if (actuales.length + nuevos.length >= maximo) {
        setAviso(`Máximo ${maximo} capturas por ticket.`);
        break;
      }
      if (!MIMES_VALIDOS.has(archivo.type)) {
        setAviso(`"${archivo.name}" no es PNG, JPG o WEBP.`);
        continue;
      }
      if (archivo.size === 0 || archivo.size > maxBytes) {
        setAviso(`"${archivo.name}" supera el límite de ${formatearBytes(maxBytes)}.`);
        continue;
      }
      nuevos.push({
        idLocal: `${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
        nombre: archivo.name || `captura-${actuales.length + nuevos.length + 1}.png`,
        tipoMime: archivo.type,
        tamano: archivo.size,
        previewUrl: URL.createObjectURL(archivo),
        archivo,
      });
    }

    if (nuevos.length > 0) {
      alCambiar([...actuales, ...nuevos]);
    }
  }

  function manejarSoltar(ev: DragEvent<HTMLDivElement>) {
    ev.preventDefault();
    setArrastrando(false);
    if (ev.dataTransfer.files.length > 0) {
      agregarArchivos(ev.dataTransfer.files);
    }
  }

  function manejarPegado(ev: ClipboardEvent<HTMLDivElement>) {
    const archivos: File[] = [];
    for (const item of Array.from(ev.clipboardData.items)) {
      if (item.kind === 'file' && item.type.startsWith('image/')) {
        const file = item.getAsFile();
        if (file) archivos.push(file);
      }
    }
    if (archivos.length > 0) {
      ev.preventDefault();
      agregarArchivos(archivos);
    }
  }

  function quitarCaptura(idLocal: string) {
    const objetivo = capturas.find((c) => c.idLocal === idLocal);
    if (objetivo) URL.revokeObjectURL(objetivo.previewUrl);
    alCambiar(capturas.filter((c) => c.idLocal !== idLocal));
  }

  return (
    <div onPaste={manejarPegado} className="space-y-2.5">
      <div
        onDragOver={(ev) => {
          ev.preventDefault();
          setArrastrando(true);
        }}
        onDragLeave={() => setArrastrando(false)}
        onDrop={manejarSoltar}
        onClick={() => inputRef.current?.click()}
        className={`vidrio-interno flex cursor-pointer flex-col items-center justify-center rounded-xl border border-dashed px-4 py-4 text-center transition-colors ${
          arrastrando
            ? 'border-rose-400/70 bg-rose-500/10'
            : 'border-white/15 hover:border-white/30'
        }`}
      >
        <UploadCloud className="nexo-acento-texto mb-1.5 h-5 w-5" />
        <p className="text-xs font-medium text-zinc-200">
          Haz clic, arrastra imágenes aquí o pega una captura con <kbd className="rounded bg-white/10 px-1.5 py-0.5 text-[10px]">Ctrl+V</kbd>
        </p>
        <p className="mt-0.5 text-[11px] text-zinc-400">
          PNG, JPG o WEBP · Hasta {maximo} archivos ({formatearBytes(maxBytes)} c/u)
        </p>
        <input
          ref={inputRef}
          type="file"
          accept="image/png,image/jpeg,image/webp"
          multiple
          className="hidden"
          onChange={(ev) => {
            if (ev.target.files) agregarArchivos(ev.target.files);
            ev.target.value = '';
          }}
        />
      </div>

      {aviso && <p className="text-xs text-amber-300">{aviso}</p>}

      {capturas.length > 0 && (
        <div className="grid grid-cols-2 gap-2 sm:grid-cols-3">
          {capturas.map((cap) => (
            <div
              key={cap.idLocal}
              className="vidrio-interno group relative overflow-hidden rounded-lg p-1.5"
            >
              <img
                src={cap.previewUrl}
                alt={cap.nombre}
                className="h-24 w-full rounded object-cover"
              />
              <div className="mt-1 flex items-center justify-between gap-1 px-0.5">
                <span className="inline-flex items-center gap-1 truncate text-[11px] text-zinc-300">
                  <ImagePlus className="h-3 w-3 shrink-0 text-zinc-400" />
                  <span className="truncate">{cap.nombre}</span>
                </span>
                <button
                  type="button"
                  onClick={() => quitarCaptura(cap.idLocal)}
                  className="rounded p-1 text-zinc-400 hover:bg-red-500/20 hover:text-red-300"
                  title="Quitar captura"
                >
                  <Trash2 className="h-3.5 w-3.5" />
                </button>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
