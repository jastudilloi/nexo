import { abrirEnlaceExterno } from '@compartido/api/puente_tauri';
import type { AppProduccion } from '@compartido/tipos/dominio';
import { AppWindow, ExternalLink, MessageSquarePlus, RefreshCw, Search } from 'lucide-react';
import { useMemo, useState } from 'react';

interface PropsCatalogoProduccion {
  apps: AppProduccion[];
  alRefrescar: () => Promise<void>;
  alReportarApp: (appClaveSync: string) => void;
}

export function CatalogoProduccion({
  apps,
  alRefrescar,
  alReportarApp,
}: PropsCatalogoProduccion) {
  const [busqueda, setBusqueda] = useState('');
  const [refrescando, setRefrescando] = useState(false);

  const filtradas = useMemo(() => {
    const q = busqueda.trim().toLowerCase();
    if (!q) return apps;
    return apps.filter(
      (a) =>
        a.nombre.toLowerCase().includes(q) ||
        a.descripcion.toLowerCase().includes(q) ||
        a.version.toLowerCase().includes(q)
    );
  }, [apps, busqueda]);

  async function actualizar() {
    setRefrescando(true);
    try {
      await alRefrescar();
    } finally {
      setRefrescando(false);
    }
  }

  return (
    <div className="flex-1 overflow-y-auto p-5">
      <div className="mx-auto max-w-6xl space-y-5">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <h1 className="text-lg font-semibold text-zinc-100">
              Aplicaciones en Producción ({apps.length})
            </h1>
            <p className="text-xs text-zinc-400">
              Sistemas activos de la empresa. Selecciona uno para abrirlo o enviar un reporte/petición.
            </p>
          </div>

          <div className="flex items-center gap-2">
            <div className="relative">
              <Search className="pointer-events-none absolute top-2.5 left-3 h-3.5 w-3.5 text-zinc-400" />
              <input
                value={busqueda}
                onChange={(ev) => setBusqueda(ev.target.value)}
                placeholder="Buscar aplicación..."
                className="vidrio-entrada w-56 rounded-xl py-1.5 pr-3 pl-8 text-xs"
              />
            </div>

            <button
              type="button"
              onClick={() => void actualizar()}
              className="vidrio-pildora inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs text-zinc-200"
            >
              <RefreshCw className={`h-3.5 w-3.5 ${refrescando ? 'animate-spin' : ''}`} />
              Actualizar
            </button>
          </div>
        </div>

        {filtradas.length === 0 ? (
          <div className="vidrio-tarjeta flex flex-col items-center justify-center rounded-2xl p-10 text-center">
            <AppWindow className="nexo-acento-texto mb-2 h-8 w-8 opacity-80" />
            <p className="text-sm font-medium text-zinc-200">
              {apps.length === 0
                ? 'Aún no hay aplicaciones publicadas en producción.'
                : 'No hay aplicaciones que coincidan con tu búsqueda.'}
            </p>
            <p className="mt-1 text-xs text-zinc-400">
              Cuando el desarrollador publique una app en producción aparecerá aquí automáticamente.
            </p>
          </div>
        ) : (
          <div className="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
            {filtradas.map((app) => (
              <div
                key={app.clave_sync}
                className="vidrio-tarjeta vidrio-tarjeta-interactiva flex flex-col justify-between gap-4 rounded-2xl p-4"
              >
                <div className="space-y-2.5">
                  <div className="flex items-start justify-between gap-2">
                    <div>
                      <h2 className="text-sm font-semibold text-zinc-100">{app.nombre}</h2>
                      <span className="nexo-insignia-acento mt-1 inline-block rounded-md px-2 py-0.5 font-mono text-[11px]">
                        {app.version}
                      </span>
                    </div>
                    <span className="inline-flex items-center gap-1.5 rounded-full border border-emerald-400/30 bg-emerald-500/15 px-2.5 py-0.5 text-[10px] font-medium text-emerald-300">
                      <span className="h-1.5 w-1.5 rounded-full bg-emerald-400" />
                      En producción
                    </span>
                  </div>

                  <p className="line-clamp-3 text-xs leading-relaxed text-zinc-300">
                    {app.descripcion || 'Aplicación interna activa en entorno productivo.'}
                  </p>
                </div>

                <div className="space-y-2.5 border-t border-white/10 pt-3">
                  <div className="flex items-center justify-between text-[11px] text-zinc-400">
                    <span>Tickets abiertos: {app.tickets_abiertos}</span>
                  </div>

                  <div className="flex gap-2">
                    {app.url_produccion && (
                      <button
                        type="button"
                        onClick={() => void abrirEnlaceExterno(app.url_produccion)}
                        className="vidrio-pildora inline-flex flex-1 items-center justify-center gap-1.5 rounded-xl py-2 text-xs text-zinc-200"
                      >
                        <ExternalLink className="h-3.5 w-3.5" />
                        Abrir app
                      </button>
                    )}

                    <button
                      type="button"
                      onClick={() => alReportarApp(app.clave_sync)}
                      className="nexo-btn-primario inline-flex flex-1 items-center justify-center gap-1.5 rounded-xl py-2 text-xs font-medium"
                    >
                      <MessageSquarePlus className="h-3.5 w-3.5" />
                      Reportar / Pedir
                    </button>
                  </div>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
