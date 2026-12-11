import { ModalVidrio } from '@compartido/componentes/ModalVidrio';
import { seleccionarCarpetaLocal } from '@compartido/api/puente_tauri';
import type {
  AmbitoProyecto,
  CrearProyectoDto,
  EstadoProyecto,
  Proyecto,
  RepoGithub,
} from '@compartido/tipos/dominio';
import { ETIQUETA_ESTADO_PROYECTO } from '@compartido/utilidades/formatos';
import { comandosDev } from '@dev/servicios/comandos_dev';
import { FolderSearch, Globe } from 'lucide-react';
import { useEffect, useState, type FormEvent } from 'react';

interface PropsModalProyecto {
  abierto: boolean;
  proyectoEditar: Proyecto | null;
  githubConfigurado: boolean;
  alCerrar: () => void;
  alGuardar: (dto: CrearProyectoDto, idEditar?: number) => Promise<void>;
}

const ESTADOS: EstadoProyecto[] = [
  'pruebas',
  'produccion',
  'mantenimiento',
  'finalizado',
  'cancelado',
];

export function ModalProyecto({
  abierto,
  proyectoEditar,
  githubConfigurado,
  alCerrar,
  alGuardar,
}: PropsModalProyecto) {
  const [nombre, setNombre] = useState('');
  const [descripcion, setDescripcion] = useState('');
  const [version, setVersion] = useState('v0.1.0');
  const [estado, setEstado] = useState<EstadoProyecto>('pruebas');
  const [ambito, setAmbito] = useState<AmbitoProyecto>('personal');
  const [publicarOficina, setPublicarOficina] = useState(false);
  const [urlProduccion, setUrlProduccion] = useState('');
  const [rutaLocal, setRutaLocal] = useState('');
  const [repositorioGithub, setRepositorioGithub] = useState('');
  const [fechaLimite, setFechaLimite] = useState('');
  const [repos, setRepos] = useState<RepoGithub[]>([]);
  const [guardando, setGuardando] = useState(false);

  useEffect(() => {
    if (!abierto) return;
    if (proyectoEditar) {
      setNombre(proyectoEditar.nombre);
      setDescripcion(proyectoEditar.descripcion);
      setVersion(proyectoEditar.version);
      setEstado(proyectoEditar.estado);
      setAmbito(proyectoEditar.ambito);
      setPublicarOficina(proyectoEditar.publicar_en_oficina);
      setUrlProduccion(proyectoEditar.url_produccion);
      setRutaLocal(proyectoEditar.ruta_local);
      setRepositorioGithub(proyectoEditar.repositorio_github);
      setFechaLimite(proyectoEditar.fecha_limite ?? '');
    } else {
      setNombre('');
      setDescripcion('');
      setVersion('v0.1.0');
      setEstado('pruebas');
      setAmbito('personal');
      setPublicarOficina(false);
      setUrlProduccion('');
      setRutaLocal('');
      setRepositorioGithub('');
      setFechaLimite('');
    }

    if (githubConfigurado) {
      void comandosDev
        .listarReposGithub()
        .then((res) => setRepos(res.repos))
        .catch(() => setRepos([]));
    }
  }, [abierto, githubConfigurado, proyectoEditar]);

  async function manejarSubmit(ev: FormEvent) {
    ev.preventDefault();
    if (!nombre.trim() || guardando) return;
    setGuardando(true);
    try {
      await alGuardar(
        {
          nombre: nombre.trim(),
          descripcion: descripcion.trim(),
          version: version.trim() || 'v0.1.0',
          estado,
          ambito,
          publicar_en_oficina: publicarOficina,
          url_produccion: urlProduccion.trim(),
          ruta_local: rutaLocal.trim(),
          repositorio_github: repositorioGithub.trim(),
          fecha_limite: fechaLimite || null,
        },
        proyectoEditar?.id
      );
      alCerrar();
    } finally {
      setGuardando(false);
    }
  }

  return (
    <ModalVidrio
      abierto={abierto}
      titulo={proyectoEditar ? 'Editar proyecto' : 'Nuevo proyecto'}
      subtitulo="Tus proyectos personales se mantienen privados en tu PC; solo los marcados para oficina se publican en la VPS."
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
            form="form-proyecto"
            disabled={guardando || !nombre.trim()}
            className="nexo-btn-primario rounded-xl px-4 py-2 text-xs font-medium"
          >
            {guardando ? 'Guardando...' : proyectoEditar ? 'Guardar cambios' : 'Crear proyecto'}
          </button>
        </>
      }
    >
      <form id="form-proyecto" onSubmit={manejarSubmit} className="space-y-4">
        <div className="grid gap-3 sm:grid-cols-3">
          <div className="sm:col-span-2">
            <label className="mb-1 block text-xs text-zinc-300">Nombre del proyecto *</label>
            <input
              required
              value={nombre}
              onChange={(ev) => setNombre(ev.target.value)}
              placeholder="Ej. Sistema de Facturación"
              className="vidrio-entrada w-full rounded-xl px-3 py-2 text-sm"
            />
          </div>
          <div>
            <label className="mb-1 block text-xs text-zinc-300">Versión inicial</label>
            <input
              value={version}
              onChange={(ev) => setVersion(ev.target.value)}
              placeholder="v0.1.0"
              className="vidrio-entrada w-full rounded-xl px-3 py-2 font-mono text-xs"
            />
          </div>
        </div>

        <div>
          <label className="mb-1 block text-xs text-zinc-300">Descripción</label>
          <textarea
            rows={2}
            value={descripcion}
            onChange={(ev) => setDescripcion(ev.target.value)}
            placeholder="Resumen funcional de la aplicación..."
            className="vidrio-entrada w-full resize-none rounded-xl px-3 py-2 text-xs"
          />
        </div>

        <div className="grid gap-3 sm:grid-cols-3">
          <div>
            <label className="mb-1 block text-xs text-zinc-300">Estado</label>
            <select
              value={estado}
              onChange={(ev) => setEstado(ev.target.value as EstadoProyecto)}
              className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
            >
              {ESTADOS.map((e) => (
                <option key={e} value={e}>
                  {ETIQUETA_ESTADO_PROYECTO[e]}
                </option>
              ))}
            </select>
          </div>
          <div>
            <label className="mb-1 block text-xs text-zinc-300">Ámbito</label>
            <select
              value={ambito}
              onChange={(ev) => setAmbito(ev.target.value as AmbitoProyecto)}
              className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
            >
              <option value="personal">Personal (privado)</option>
              <option value="oficina">Oficina / Empresa</option>
            </select>
          </div>
          <div>
            <label className="mb-1 block text-xs text-zinc-300">Fecha límite (opcional)</label>
            <input
              type="date"
              value={fechaLimite}
              onChange={(ev) => setFechaLimite(ev.target.value)}
              className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
            />
          </div>
        </div>

        <div className="vidrio-interno space-y-2.5 rounded-xl p-3.5">
          <label className="flex cursor-pointer items-center justify-between gap-3">
            <div className="flex items-center gap-2">
              <Globe className="h-4 w-4 text-emerald-400" />
              <div>
                <span className="block text-xs font-medium text-zinc-100">
                  Publicar en el catálogo de Oficina (VPS)
                </span>
                <span className="block text-[11px] text-zinc-400">
                  Se mostrará en Nexo Oficina.exe únicamente cuando el estado sea Producción.
                </span>
              </div>
            </div>
            <input
              type="checkbox"
              checked={publicarOficina}
              onChange={(ev) => setPublicarOficina(ev.target.checked)}
              className="h-4 w-4 accent-emerald-500"
            />
          </label>

          {publicarOficina && (
            <input
              value={urlProduccion}
              onChange={(ev) => setUrlProduccion(ev.target.value)}
              placeholder="URL en producción para que la oficina acceda (ej. https://app.empresa.com)"
              className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
            />
          )}
        </div>

        <div className="grid gap-3 sm:grid-cols-2">
          <div>
            <label className="mb-1 block text-xs text-zinc-300">Carpeta local</label>
            <div className="flex gap-1.5">
              <input
                value={rutaLocal}
                onChange={(ev) => setRutaLocal(ev.target.value)}
                placeholder="C:\Proyectos\mi-app"
                className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
              />
              <button
                type="button"
                onClick={async () => {
                  const elegida = await seleccionarCarpetaLocal();
                  if (elegida) setRutaLocal(elegida);
                }}
                className="vidrio-pildora shrink-0 rounded-xl px-2.5 text-zinc-300"
                title="Examinar carpeta"
              >
                <FolderSearch className="h-4 w-4" />
              </button>
            </div>
          </div>

          <div>
            <label className="mb-1 block text-xs text-zinc-300">
              Repositorio GitHub (propietario/repo)
            </label>
            <input
              list="lista-repos-github"
              value={repositorioGithub}
              onChange={(ev) => setRepositorioGithub(ev.target.value)}
              placeholder="mi-org/mi-repositorio"
              className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
            />
            {repos.length > 0 && (
              <datalist id="lista-repos-github">
                {repos.map((r) => (
                  <option key={r.nombre_completo} value={r.nombre_completo} />
                ))}
              </datalist>
            )}
          </div>
        </div>
      </form>
    </ModalVidrio>
  );
}
