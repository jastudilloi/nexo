import { ModalVidrio } from '@compartido/componentes/ModalVidrio';
import type {
  CrearReleaseDto,
  EstadoGit,
  ProyectoConNotas,
} from '@compartido/tipos/dominio';
import {
  COMMITS_CONVENCIONALES_ES,
  incrementarSemver,
} from '@compartido/utilidades/formatos';
import { comandosDev } from '@dev/servicios/comandos_dev';
import { GitBranch, Rocket } from 'lucide-react';
import { useEffect, useMemo, useState, type FormEvent } from 'react';

interface PropsModalDocumentarRelease {
  abierto: boolean;
  proyecto: ProyectoConNotas | null;
  alCerrar: () => void;
  alPublicar: (dto: CrearReleaseDto) => Promise<void>;
}

export function ModalDocumentarRelease({
  abierto,
  proyecto,
  alCerrar,
  alPublicar,
}: PropsModalDocumentarRelease) {
  const [version, setVersion] = useState('');
  const [titulo, setTitulo] = useState('');
  const [resumen, setResumen] = useState('');
  const [estadoGit, setEstadoGit] = useState<EstadoGit | null>(null);
  const [hacerCommit, setHacerCommit] = useState(false);
  const [hacerPush, setHacerPush] = useState(false);
  const [enviando, setEnviando] = useState(false);

  const notasListas = useMemo(
    () => (proyecto?.notas ?? []).filter((n) => n.completada && !n.release_id),
    [proyecto]
  );

  useEffect(() => {
    if (!abierto || !proyecto) return;
    setVersion(incrementarSemver(proyecto.version, 'parche'));
    setTitulo('');
    setResumen(notasListas.map((n) => `- ${n.contenido}`).join('\n'));
    setHacerCommit(false);
    setHacerPush(false);

    void comandosDev
      .obtenerEstadoGit(proyecto.id)
      .then((est) => {
        setEstadoGit(est);
        setHacerCommit(est.es_repositorio && est.archivos_modificados > 0);
      })
      .catch(() => setEstadoGit(null));
  }, [abierto, notasListas, proyecto]);

  async function manejarSubmit(ev: FormEvent) {
    ev.preventDefault();
    if (!version.trim() || enviando) return;
    setEnviando(true);
    try {
      await alPublicar({
        version: version.trim(),
        titulo: titulo.trim(),
        resumen: resumen.trim(),
        hacer_commit: hacerCommit,
        hacer_push: hacerCommit && hacerPush,
      });
      alCerrar();
    } finally {
      setEnviando(false);
    }
  }

  return (
    <ModalVidrio
      abierto={abierto}
      titulo="Documentar actualización (Release)"
      subtitulo="Agrupa notas completadas, incrementa la versión y ejecuta Git opcionalmente"
      anchoMaximo="max-w-2xl"
      alCerrar={alCerrar}
      pie={
        <>
          <button
            type="button"
            onClick={alCerrar}
            className="vidrio-pildora rounded-xl px-4 py-2 text-xs text-zinc-300"
          >
            Cancelar
          </button>
          <button
            type="submit"
            form="form-release"
            disabled={enviando || !version.trim()}
            className="nexo-btn-primario inline-flex items-center gap-1.5 rounded-xl px-4 py-2 text-xs font-medium"
          >
            <Rocket className="h-3.5 w-3.5" />
            {enviando ? 'Publicando...' : 'Publicar actualización'}
          </button>
        </>
      }
    >
      <form id="form-release" onSubmit={manejarSubmit} className="space-y-4">
        <div className="flex flex-wrap items-end justify-between gap-3">
          <div className="flex-1">
            <label className="mb-1 block text-xs text-zinc-300">Nueva versión *</label>
            <input
              required
              value={version}
              onChange={(ev) => setVersion(ev.target.value)}
              className="vidrio-entrada w-full rounded-xl px-3 py-2 font-mono text-sm"
            />
          </div>
          <div className="flex gap-1.5">
            {(['parche', 'menor', 'mayor'] as const).map((parte) => (
              <button
                key={parte}
                type="button"
                onClick={() =>
                  proyecto && setVersion(incrementarSemver(proyecto.version, parte))
                }
                className="vidrio-pildora rounded-xl px-3 py-2 text-xs capitalize text-zinc-200"
              >
                +{parte}
              </button>
            ))}
          </div>
        </div>

        <div>
          <label className="mb-1 block text-xs text-zinc-300">
            Título / Mensaje de commit (Conventional Commits)
          </label>
          <input
            value={titulo}
            onChange={(ev) => setTitulo(ev.target.value)}
            placeholder="feat(tickets): agregar exportación de reportes"
            className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
          />
          <div className="mt-2 flex flex-wrap gap-1">
            {COMMITS_CONVENCIONALES_ES.map((c) => (
              <button
                key={c.tipo}
                type="button"
                onClick={() =>
                  setTitulo((prev) =>
                    prev.includes(': ') ? prev : `${c.tipo}(alcance): ${prev}`
                  )
                }
                className="vidrio-pildora rounded-lg px-2 py-0.5 font-mono text-[10px] text-zinc-300"
              >
                {c.tipo}
              </button>
            ))}
          </div>
        </div>

        <div>
          <label className="mb-1 block text-xs text-zinc-300">
            Resumen de cambios ({notasListas.length} nota(s) completadas incluidas)
          </label>
          <textarea
            rows={4}
            value={resumen}
            onChange={(ev) => setResumen(ev.target.value)}
            placeholder="Describe las mejoras y correcciones incluidas..."
            className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
          />
        </div>

        {estadoGit?.es_repositorio && (
          <div className="vidrio-interno space-y-2 rounded-xl p-3.5 text-xs">
            <div className="flex items-center justify-between">
              <span className="inline-flex items-center gap-1.5 font-medium text-zinc-200">
                <GitBranch className="nexo-acento-texto h-3.5 w-3.5" />
                Rama: <code className="text-zinc-100">{estadoGit.rama}</code>
              </span>
              <span className="text-zinc-400">
                {estadoGit.archivos_modificados} archivo(s) modificados
              </span>
            </div>

            <div className="flex flex-wrap gap-4 pt-1">
              <label className="inline-flex cursor-pointer items-center gap-2 text-zinc-300">
                <input
                  type="checkbox"
                  checked={hacerCommit}
                  disabled={estadoGit.archivos_modificados === 0}
                  onChange={(ev) => setHacerCommit(ev.target.checked)}
                />
                Ejecutar <code>git commit</code>
              </label>

              <label className="inline-flex cursor-pointer items-center gap-2 text-zinc-300">
                <input
                  type="checkbox"
                  checked={hacerPush}
                  disabled={!hacerCommit || !estadoGit.tiene_remoto}
                  onChange={(ev) => setHacerPush(ev.target.checked)}
                />
                Ejecutar <code>git push</code>
              </label>
            </div>
          </div>
        )}
      </form>
    </ModalVidrio>
  );
}
