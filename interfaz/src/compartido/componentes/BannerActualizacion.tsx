import type { InfoActualizacion, ProgresoActualizacion } from '@compartido/tipos/dominio';
import { Download, Loader2, Sparkles, X } from 'lucide-react';

interface PropsBannerActualizacion {
  info: InfoActualizacion | null;
  instalando: boolean;
  progreso: ProgresoActualizacion | null;
  oculto: boolean;
  alInstalar: () => Promise<void>;
  alOcultar: () => void;
}

/**
 * Barra superior discreta que avisa cuando existe una versión nueva firmada en GitHub Releases.
 */
export function BannerActualizacion({
  info,
  instalando,
  progreso,
  oculto,
  alInstalar,
  alOcultar,
}: PropsBannerActualizacion) {
  if (!info?.disponible || oculto) return null;

  const resumenNotas = info.notas
    ?.split(/\r?\n/)
    .map((linea) => linea.replace(/^#+\s*/, '').trim())
    .find((linea) => linea.length > 0);

  const porcentaje = progreso?.porcentaje ?? null;
  const etiquetaProgreso =
    progreso?.fase === 'instalando'
      ? 'Instalando actualización y reiniciando...'
      : porcentaje !== null
        ? `Descargando actualización... ${porcentaje}%`
        : 'Descargando actualización...';

  return (
    <div className="flex shrink-0 flex-wrap items-center justify-between gap-3 border-b border-sky-400/25 bg-sky-500/10 px-4 py-2 text-xs text-zinc-100 backdrop-blur-md">
      <div className="flex min-w-0 items-center gap-2.5">
        <span className="flex h-6 w-6 shrink-0 items-center justify-center rounded-lg border border-sky-400/30 bg-sky-400/15 text-sky-300">
          {instalando ? (
            <Loader2 className="h-3.5 w-3.5 animate-spin" />
          ) : (
            <Sparkles className="h-3.5 w-3.5" />
          )}
        </span>
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <span className="font-semibold text-sky-200">
              Nueva versión v{info.version_nueva} disponible
            </span>
            <span className="text-[11px] text-zinc-400">(actual v{info.version_actual})</span>
          </div>
          {instalando ? (
            <div className="mt-1 flex items-center gap-2">
              <div className="h-1.5 w-44 overflow-hidden rounded-full bg-white/10">
                <div
                  className="h-full rounded-full bg-sky-400 transition-all duration-200"
                  style={{ width: `${porcentaje ?? 35}%` }}
                />
              </div>
              <span className="text-[11px] text-sky-200">{etiquetaProgreso}</span>
            </div>
          ) : (
            resumenNotas && (
              <p className="truncate text-[11px] text-zinc-300" title={info.notas ?? undefined}>
                {resumenNotas}
              </p>
            )
          )}
        </div>
      </div>

      {!instalando && (
        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => void alInstalar()}
            className="nexo-btn-primario inline-flex items-center gap-1.5 rounded-lg px-3 py-1 text-[11px] font-medium"
          >
            <Download className="h-3.5 w-3.5" />
            Actualizar ahora
          </button>
          <button
            type="button"
            onClick={alOcultar}
            className="vidrio-pildora inline-flex items-center gap-1 rounded-lg px-2.5 py-1 text-[11px] text-zinc-300"
            title="Más tarde"
          >
            <X className="h-3 w-3" />
            Más tarde
          </button>
        </div>
      )}
    </div>
  );
}
