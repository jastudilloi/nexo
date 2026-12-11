import { InsigniaEstadoProyecto } from '@compartido/componentes/InsigniaEstado';
import { abrirEnlaceExterno } from '@compartido/api/puente_tauri';
import type {
  AjustesNexo,
  Nota,
  Proyecto,
  ProyectoConNotas,
  TipoNota,
} from '@compartido/tipos/dominio';
import { nombreVisibleIde } from '@compartido/utilidades/temas';
import { ExploradorArchivos } from '@dev/componentes/espacio/ExploradorArchivos';
import { GrafoDependencias } from '@dev/componentes/espacio/GrafoDependencias';
import { HistorialProyecto } from '@dev/componentes/espacio/HistorialProyecto';
import { ListaProyectos } from '@dev/componentes/espacio/ListaProyectos';
import { PanelAgenteIa } from '@dev/componentes/espacio/PanelAgenteIa';
import { PanelNotas } from '@dev/componentes/espacio/PanelNotas';
import { comandosDev } from '@dev/servicios/comandos_dev';
import {
  FolderOpen,
  GitBranch,
  Globe,
  HardDrive,
  Pencil,
  Rocket,
  Sparkles,
  StickyNote,
  Terminal,
  Trash2,
} from 'lucide-react';
import { useState, type RefObject } from 'react';

export type PestanaCentroEspacio = 'notas' | 'archivos' | 'ia';

interface PropsEspacioTrabajo {
  proyectos: Proyecto[];
  proyectoActivo: ProyectoConNotas | null;
  ajustes: AjustesNexo;
  pestanaCentro: PestanaCentroEspacio;
  alCambiarPestanaCentro: (p: PestanaCentroEspacio) => void;
  claveRefrescoHistorial: number;
  inputNotaRef: RefObject<HTMLInputElement | null>;
  alSeleccionarProyecto: (id: number) => void;
  alNuevoProyecto: () => void;
  alEditarProyecto: (p: Proyecto) => void;
  alEliminarProyecto: (p: Proyecto) => Promise<void>;
  alDocumentarRelease: () => void;
  alCrearNota: (contenido: string, tipo: TipoNota, fechaLimite?: string | null) => Promise<void>;
  alAlternarNota: (nota: Nota) => Promise<void>;
  alEliminarNota: (id: number) => Promise<void>;
  alActualizarAgenteProyecto: (cambios: {
    agente_ia?: string;
    url_notebook_ia?: string;
  }) => Promise<void>;
  alNotificar: (tipo: 'exito' | 'error' | 'info', texto: string) => void;
}

export function EspacioTrabajo({
  proyectos,
  proyectoActivo,
  ajustes,
  pestanaCentro,
  alCambiarPestanaCentro,
  claveRefrescoHistorial,
  inputNotaRef,
  alSeleccionarProyecto,
  alNuevoProyecto,
  alEditarProyecto,
  alEliminarProyecto,
  alDocumentarRelease,
  alCrearNota,
  alAlternarNota,
  alEliminarNota,
  alActualizarAgenteProyecto,
  alNotificar,
}: PropsEspacioTrabajo) {
  const [archivoGrafo, setArchivoGrafo] = useState<string | null>(null);

  const tieneLocal = Boolean(proyectoActivo?.ruta_local.trim());
  const tieneGithub = Boolean(proyectoActivo?.repositorio_github.trim());
  const publicadoOficina = Boolean(
    proyectoActivo?.publicar_en_oficina && proyectoActivo?.estado === 'produccion'
  );

  async function abrirLocal(destino: 'ide' | 'carpeta') {
    if (!proyectoActivo) return;
    try {
      await comandosDev.abrirProyectoLocal(proyectoActivo.id, destino);
    } catch (err) {
      alNotificar('error', err instanceof Error ? err.message : 'No se pudo abrir la ruta.');
    }
  }

  return (
    <div className="grid min-h-0 flex-1 grid-cols-12 gap-4 overflow-hidden p-4">
      <div className="col-span-12 min-h-0 lg:col-span-3">
        <ListaProyectos
          proyectos={proyectos}
          seleccionadoId={proyectoActivo?.id ?? null}
          alSeleccionar={alSeleccionarProyecto}
          alNuevoProyecto={alNuevoProyecto}
        />
      </div>

      <div className="col-span-12 flex min-h-0 flex-col gap-3 overflow-hidden lg:col-span-5">
        {!proyectoActivo ? (
          <div className="vidrio-tarjeta flex flex-1 flex-col items-center justify-center rounded-2xl p-6 text-center">
            <p className="text-sm font-medium text-zinc-200">
              Selecciona un proyecto o crea uno nuevo
            </p>
            <p className="mt-1 text-xs text-zinc-400">
              Tus proyectos personales y aplicaciones en producción conviven aquí sin mezclarse.
            </p>
          </div>
        ) : (
          <div className="vidrio-tarjeta flex min-h-0 flex-1 flex-col overflow-hidden rounded-2xl p-4">
            <div className="space-y-3 border-b border-white/10 pb-3">
              <div className="flex items-start justify-between gap-2">
                <div className="min-w-0">
                  <div className="flex flex-wrap items-center gap-2">
                    <h1 className="truncate text-lg font-semibold text-zinc-100">
                      {proyectoActivo.nombre}
                    </h1>
                    <span className="nexo-insignia-acento rounded-md px-2 py-0.5 font-mono text-xs font-semibold">
                      {proyectoActivo.version}
                    </span>
                    <InsigniaEstadoProyecto estado={proyectoActivo.estado} />
                    {publicadoOficina && (
                      <span className="inline-flex items-center gap-1 rounded-full border border-emerald-400/35 bg-emerald-500/15 px-2.5 py-0.5 text-[11px] font-medium text-emerald-300">
                        <Globe className="h-3 w-3" />
                        Visible en Oficina
                      </span>
                    )}
                  </div>
                  {proyectoActivo.descripcion && (
                    <p className="mt-1 text-xs text-zinc-400">{proyectoActivo.descripcion}</p>
                  )}
                </div>

                <div className="flex shrink-0 items-center gap-1">
                  <button
                    type="button"
                    onClick={() => alEditarProyecto(proyectoActivo)}
                    className="vidrio-pildora rounded-lg p-1.5 text-zinc-300"
                    title="Editar proyecto"
                  >
                    <Pencil className="h-3.5 w-3.5" />
                  </button>
                  <button
                    type="button"
                    onClick={() => void alEliminarProyecto(proyectoActivo)}
                    className="vidrio-pildora rounded-lg p-1.5 text-zinc-400 hover:text-red-300"
                    title="Eliminar proyecto"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </button>
                </div>
              </div>

              <div className="flex flex-wrap items-center gap-2">
                {tieneLocal && (
                  <>
                    <button
                      type="button"
                      onClick={() => void abrirLocal('ide')}
                      className="vidrio-pildora inline-flex items-center gap-1.5 rounded-xl px-2.5 py-1 text-[11px] text-zinc-200"
                    >
                      <Terminal className="h-3.5 w-3.5" />
                      Abrir en {nombreVisibleIde(ajustes.comando_ide)}
                    </button>
                    <button
                      type="button"
                      onClick={() => void abrirLocal('carpeta')}
                      className="vidrio-pildora inline-flex items-center gap-1.5 rounded-xl px-2.5 py-1 text-[11px] text-zinc-200"
                    >
                      <FolderOpen className="h-3.5 w-3.5" />
                      Carpeta
                    </button>
                  </>
                )}

                {tieneGithub && (
                  <button
                    type="button"
                    onClick={() =>
                      void abrirEnlaceExterno(
                        `https://github.com/${proyectoActivo.repositorio_github}`
                      )
                    }
                    className="vidrio-pildora inline-flex items-center gap-1.5 rounded-xl px-2.5 py-1 text-[11px] text-zinc-200"
                  >
                    <GitBranch className="h-3.5 w-3.5" />
                    {proyectoActivo.repositorio_github}
                  </button>
                )}

                <button
                  type="button"
                  onClick={alDocumentarRelease}
                  className="nexo-btn-primario ml-auto inline-flex items-center gap-1.5 rounded-xl px-3 py-1 text-[11px] font-medium"
                >
                  <Rocket className="h-3.5 w-3.5" />
                  Documentar actualización
                </button>
              </div>

              <div className="flex gap-1.5">
                <button
                  type="button"
                  onClick={() => alCambiarPestanaCentro('notas')}
                  className={`inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-medium ${
                    pestanaCentro === 'notas'
                      ? 'nexo-pildora-activa text-white'
                      : 'vidrio-pildora text-zinc-300'
                  }`}
                >
                  <StickyNote className="h-3.5 w-3.5" />
                  Notas ({proyectoActivo.notas.length})
                </button>
                <button
                  type="button"
                  onClick={() => alCambiarPestanaCentro('archivos')}
                  className={`inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-medium ${
                    pestanaCentro === 'archivos'
                      ? 'nexo-pildora-activa text-white'
                      : 'vidrio-pildora text-zinc-300'
                  }`}
                >
                  <HardDrive className="h-3.5 w-3.5" />
                  Archivos
                </button>
                <button
                  type="button"
                  onClick={() => alCambiarPestanaCentro('ia')}
                  className={`inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-medium ${
                    pestanaCentro === 'ia'
                      ? 'nexo-pildora-activa text-white'
                      : 'vidrio-pildora text-zinc-300'
                  }`}
                >
                  <Sparkles className="h-3.5 w-3.5" />
                  IA y Notebook
                </button>
              </div>
            </div>

            <div className="min-h-0 flex-1 pt-3">
              {pestanaCentro === 'notas' && (
                <PanelNotas
                  notas={proyectoActivo.notas}
                  inputRef={inputNotaRef}
                  alCrearNota={alCrearNota}
                  alAlternarNota={alAlternarNota}
                  alEliminarNota={alEliminarNota}
                />
              )}

              {pestanaCentro === 'archivos' && (
                <ExploradorArchivos
                  proyectoId={proyectoActivo.id}
                  fuenteInicial={tieneLocal ? 'local' : 'github'}
                  tieneLocal={tieneLocal}
                  tieneGithub={tieneGithub}
                  archivoExternoSeleccionado={archivoGrafo}
                />
              )}

              {pestanaCentro === 'ia' && (
                <PanelAgenteIa
                  proyecto={proyectoActivo}
                  ajustes={ajustes}
                  alActualizarProyecto={alActualizarAgenteProyecto}
                />
              )}
            </div>
          </div>
        )}
      </div>

      <div className="col-span-12 flex min-h-0 flex-col gap-3 overflow-hidden lg:col-span-4">
        {proyectoActivo ? (
          <>
            <GrafoDependencias
              proyectoId={proyectoActivo.id}
              tieneLocal={tieneLocal}
              alAbrirArchivo={(ruta) => {
                setArchivoGrafo(ruta);
                alCambiarPestanaCentro('archivos');
              }}
            />
            <HistorialProyecto
              proyectoId={proyectoActivo.id}
              claveRefresco={claveRefrescoHistorial}
            />
          </>
        ) : (
          <div className="vidrio-tarjeta flex flex-1 items-center justify-center rounded-2xl p-6 text-center text-xs text-zinc-500">
            El grafo de dependencias y el historial de versiones aparecerán al seleccionar un
            proyecto.
          </div>
        )}
      </div>
    </div>
  );
}
