import { InsigniaTipoNota } from '@compartido/componentes/InsigniaEstado';
import type { InfoCommit, Release } from '@compartido/tipos/dominio';
import { formatearFechaCorta } from '@compartido/utilidades/formatos';
import { comandosDev } from '@dev/servicios/comandos_dev';
import { GitCommitHorizontal, Rocket } from 'lucide-react';
import { useEffect, useState } from 'react';

interface PropsHistorialProyecto {
  proyectoId: number;
  claveRefresco: number;
}

export function HistorialProyecto({
  proyectoId,
  claveRefresco,
}: PropsHistorialProyecto) {
  const [pestana, setPestana] = useState<'releases' | 'commits'>('releases');
  const [releases, setReleases] = useState<Release[]>([]);
  const [commits, setCommits] = useState<InfoCommit[]>([]);
  const [fuenteCommits, setFuenteCommits] = useState<string | null>(null);

  useEffect(() => {
    let cancelado = false;
    void comandosDev
      .listarReleases(proyectoId)
      .then((res) => {
        if (!cancelado) setReleases(res);
      })
      .catch(() => {
        if (!cancelado) setReleases([]);
      });

    void comandosDev
      .obtenerCommitsProyecto(proyectoId)
      .then((res) => {
        if (!cancelado) {
          setCommits(res.commits);
          setFuenteCommits(res.fuente);
        }
      })
      .catch(() => {
        if (!cancelado) {
          setCommits([]);
          setFuenteCommits(null);
        }
      });

    return () => {
      cancelado = true;
    };
  }, [claveRefresco, proyectoId]);

  return (
    <div className="vidrio-tarjeta flex min-h-0 flex-1 flex-col gap-2.5 overflow-hidden rounded-2xl p-3.5">
      <div className="flex items-center justify-between gap-2">
        <div className="flex gap-1.5">
          <button
            type="button"
            onClick={() => setPestana('releases')}
            className={`inline-flex items-center gap-1 rounded-lg px-2.5 py-1 text-[11px] font-medium ${
              pestana === 'releases'
                ? 'nexo-pildora-activa text-white'
                : 'vidrio-pildora text-zinc-400'
            }`}
          >
            <Rocket className="h-3 w-3" />
            Releases ({releases.length})
          </button>
          <button
            type="button"
            onClick={() => setPestana('commits')}
            className={`inline-flex items-center gap-1 rounded-lg px-2.5 py-1 text-[11px] font-medium ${
              pestana === 'commits'
                ? 'nexo-pildora-activa text-white'
                : 'vidrio-pildora text-zinc-400'
            }`}
          >
            <GitCommitHorizontal className="h-3 w-3" />
            Commits ({commits.length})
          </button>
        </div>

        {pestana === 'commits' && fuenteCommits && (
          <span className="text-[10px] uppercase text-zinc-500">{fuenteCommits}</span>
        )}
      </div>

      <div className="flex-1 space-y-2 overflow-y-auto pr-1">
        {pestana === 'releases' ? (
          releases.length === 0 ? (
            <p className="vidrio-interno rounded-xl p-4 text-center text-xs text-zinc-500">
              Aún no hay versiones documentadas en este proyecto.
            </p>
          ) : (
            releases.map((rel) => (
              <div key={rel.id} className="vidrio-interno space-y-1.5 rounded-xl p-3">
                <div className="flex items-center justify-between gap-2">
                  <span className="nexo-insignia-acento rounded px-2 py-0.5 font-mono text-[11px] font-semibold">
                    {rel.version}
                  </span>
                  <span className="text-[10px] text-zinc-500">
                    {formatearFechaCorta(rel.creado_en)}
                  </span>
                </div>
                {rel.titulo && (
                  <p className="text-xs font-medium text-zinc-100">{rel.titulo}</p>
                )}
                {rel.resumen && <p className="text-[11px] text-zinc-400">{rel.resumen}</p>}
                {rel.notas.length > 0 && (
                  <div className="space-y-1 border-t border-white/8 pt-1.5">
                    {rel.notas.map((n) => (
                      <div key={n.id} className="flex items-center gap-1.5 text-[11px]">
                        <InsigniaTipoNota tipo={n.tipo} />
                        <span className="truncate text-zinc-300">{n.contenido}</span>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            ))
          )
        ) : commits.length === 0 ? (
          <p className="vidrio-interno rounded-xl p-4 text-center text-xs text-zinc-500">
            No se encontraron commits locales ni en GitHub.
          </p>
        ) : (
          commits.map((c) => (
            <div key={c.hash} className="vidrio-interno rounded-xl px-3 py-2 text-xs">
              <div className="flex items-center justify-between gap-2">
                <span className="nexo-acento-texto font-mono text-[11px]">{c.hash}</span>
                <span className="text-[10px] text-zinc-500">{c.fecha}</span>
              </div>
              <p className="mt-0.5 text-zinc-200">{c.mensaje}</p>
              {c.autor && (
                <span className="mt-0.5 block text-[10px] text-zinc-500">{c.autor}</span>
              )}
            </div>
          ))
        )}
      </div>
    </div>
  );
}
