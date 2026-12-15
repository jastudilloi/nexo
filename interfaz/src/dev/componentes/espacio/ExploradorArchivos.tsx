import { extraerMensajeError } from '@compartido/api/puente_tauri';
import type { NodoArchivo, VistaPreviaArchivo } from '@compartido/tipos/dominio';
import { formatearBytes } from '@compartido/utilidades/formatos';
import { comandosDev } from '@dev/servicios/comandos_dev';
import hljs from 'highlight.js/lib/core';
import bash from 'highlight.js/lib/languages/bash';
import css from 'highlight.js/lib/languages/css';
import javascript from 'highlight.js/lib/languages/javascript';
import json from 'highlight.js/lib/languages/json';
import markdown from 'highlight.js/lib/languages/markdown';
import php from 'highlight.js/lib/languages/php';
import python from 'highlight.js/lib/languages/python';
import rust from 'highlight.js/lib/languages/rust';
import sql from 'highlight.js/lib/languages/sql';
import typescript from 'highlight.js/lib/languages/typescript';
import xml from 'highlight.js/lib/languages/xml';
import yaml from 'highlight.js/lib/languages/yaml';
import {
  Check,
  ChevronDown,
  ChevronRight,
  Copy,
  FileCode2,
  Folder,
  FolderOpen,
  GitBranch,
  HardDrive,
} from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';

hljs.registerLanguage('typescript', typescript);
hljs.registerLanguage('javascript', javascript);
hljs.registerLanguage('rust', rust);
hljs.registerLanguage('json', json);
hljs.registerLanguage('css', css);
hljs.registerLanguage('xml', xml);
hljs.registerLanguage('sql', sql);
hljs.registerLanguage('bash', bash);
hljs.registerLanguage('python', python);
hljs.registerLanguage('php', php);
hljs.registerLanguage('markdown', markdown);
hljs.registerLanguage('yaml', yaml);

interface PropsExploradorArchivos {
  proyectoId: number;
  fuenteInicial: 'local' | 'github';
  tieneLocal: boolean;
  tieneGithub: boolean;
  archivoExternoSeleccionado?: string | null;
}

function detectarLenguaje(ruta: string): string | undefined {
  const ext = ruta.split('.').pop()?.toLowerCase();
  switch (ext) {
    case 'ts':
    case 'tsx':
      return 'typescript';
    case 'js':
    case 'jsx':
    case 'mjs':
    case 'cjs':
      return 'javascript';
    case 'rs':
      return 'rust';
    case 'json':
      return 'json';
    case 'css':
    case 'scss':
      return 'css';
    case 'html':
    case 'xml':
    case 'svg':
      return 'xml';
    case 'sql':
      return 'sql';
    case 'sh':
    case 'bash':
      return 'bash';
    case 'py':
      return 'python';
    case 'php':
      return 'php';
    case 'md':
      return 'markdown';
    case 'yml':
    case 'yaml':
      return 'yaml';
    default:
      return undefined;
  }
}

function RamaArbol({
  nodo,
  rutaSeleccionada,
  alSeleccionarArchivo,
  profundidad,
}: {
  nodo: NodoArchivo;
  rutaSeleccionada: string | null;
  alSeleccionarArchivo: (ruta: string) => void;
  profundidad: number;
}) {
  const [abierto, setAbierto] = useState(profundidad < 1);

  if (nodo.tipo === 'carpeta') {
    return (
      <div>
        <button
          type="button"
          onClick={() => setAbierto((v) => !v)}
          style={{ paddingLeft: `${8 + profundidad * 12}px` }}
          className="flex w-full items-center gap-1.5 rounded-lg py-1 pr-2 text-left text-xs text-zinc-300 hover:bg-white/6"
        >
          {abierto ? (
            <ChevronDown className="h-3 w-3 shrink-0 text-zinc-500" />
          ) : (
            <ChevronRight className="h-3 w-3 shrink-0 text-zinc-500" />
          )}
          {abierto ? (
            <FolderOpen className="nexo-acento-texto h-3.5 w-3.5 shrink-0" />
          ) : (
            <Folder className="nexo-acento-texto h-3.5 w-3.5 shrink-0" />
          )}
          <span className="truncate">{nodo.nombre}</span>
        </button>
        {abierto &&
          nodo.hijos?.map((hijo) => (
            <RamaArbol
              key={hijo.ruta}
              nodo={hijo}
              rutaSeleccionada={rutaSeleccionada}
              alSeleccionarArchivo={alSeleccionarArchivo}
              profundidad={profundidad + 1}
            />
          ))}
      </div>
    );
  }

  const activo = nodo.ruta === rutaSeleccionada;
  return (
    <button
      type="button"
      onClick={() => alSeleccionarArchivo(nodo.ruta)}
      style={{ paddingLeft: `${22 + profundidad * 12}px` }}
      className={`flex w-full items-center gap-1.5 rounded-lg py-1 pr-2 text-left text-xs ${
        activo ? 'nexo-pildora-activa text-white' : 'text-zinc-300 hover:bg-white/6'
      }`}
    >
      <FileCode2 className="h-3.5 w-3.5 shrink-0 text-zinc-400" />
      <span className="truncate">{nodo.nombre}</span>
    </button>
  );
}

export function ExploradorArchivos({
  proyectoId,
  fuenteInicial,
  tieneLocal,
  tieneGithub,
  archivoExternoSeleccionado,
}: PropsExploradorArchivos) {
  const [fuente, setFuente] = useState<'local' | 'github'>(fuenteInicial);
  const [arbol, setArbol] = useState<NodoArchivo[]>([]);
  const [cargandoArbol, setCargandoArbol] = useState(false);
  const [errorArbol, setErrorArbol] = useState<string | null>(null);
  const [vistaPrevia, setVistaPrevia] = useState<VistaPreviaArchivo | null>(null);
  const [cargandoArchivo, setCargandoArchivo] = useState(false);
  const [copiado, setCopiado] = useState(false);

  useEffect(() => {
    setFuente(fuenteInicial);
  }, [fuenteInicial, proyectoId]);

  useEffect(() => {
    let cancelado = false;
    setCargandoArbol(true);
    setErrorArbol(null);
    setVistaPrevia(null);

    void comandosDev
      .obtenerArbolArchivos(proyectoId, fuente)
      .then((res) => {
        if (cancelado) return;
        setArbol(res.arbol);
      })
      .catch((err) => {
        if (cancelado) return;
        setErrorArbol(extraerMensajeError(err));
        setArbol([]);
      })
      .finally(() => {
        if (!cancelado) setCargandoArbol(false);
      });

    return () => {
      cancelado = true;
    };
  }, [fuente, proyectoId]);

  async function abrirArchivo(ruta: string) {
    setCargandoArchivo(true);
    try {
      const archivo = await comandosDev.leerArchivoProyecto(proyectoId, ruta, fuente);
      setVistaPrevia(archivo);
    } catch (err) {
      setVistaPrevia({
        ruta,
        tamano: 0,
        demasiado_grande: false,
        binario: false,
        contenido: `// Error al leer archivo: ${extraerMensajeError(err)}`,
      });
    } finally {
      setCargandoArchivo(false);
    }
  }

  useEffect(() => {
    if (archivoExternoSeleccionado) {
      void abrirArchivo(archivoExternoSeleccionado);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [archivoExternoSeleccionado]);

  const htmlResaltado = useMemo(() => {
    if (!vistaPrevia || vistaPrevia.binario || vistaPrevia.demasiado_grande) return null;
    try {
      const lang = detectarLenguaje(vistaPrevia.ruta);
      if (lang && hljs.getLanguage(lang)) {
        return hljs.highlight(vistaPrevia.contenido, { language: lang }).value;
      }
      return hljs.highlightAuto(vistaPrevia.contenido).value;
    } catch {
      return null;
    }
  }, [vistaPrevia]);

  return (
    <div className="flex h-full flex-col gap-2.5 overflow-hidden">
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-1.5">
          <button
            type="button"
            disabled={!tieneLocal}
            onClick={() => setFuente('local')}
            className={`inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1 text-xs ${
              fuente === 'local' ? 'nexo-pildora-activa text-white' : 'vidrio-pildora text-zinc-300'
            } disabled:opacity-40`}
          >
            <HardDrive className="h-3.5 w-3.5" />
            Local
          </button>
          <button
            type="button"
            disabled={!tieneGithub}
            onClick={() => setFuente('github')}
            className={`inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1 text-xs ${
              fuente === 'github'
                ? 'nexo-pildora-activa text-white'
                : 'vidrio-pildora text-zinc-300'
            } disabled:opacity-40`}
          >
            <GitBranch className="h-3.5 w-3.5" />
            GitHub
          </button>
        </div>

        {vistaPrevia && !vistaPrevia.binario && !vistaPrevia.demasiado_grande && (
          <button
            type="button"
            onClick={async () => {
              await navigator.clipboard.writeText(vistaPrevia.contenido);
              setCopiado(true);
              setTimeout(() => setCopiado(false), 1500);
            }}
            className="vidrio-pildora inline-flex items-center gap-1 rounded-lg px-2.5 py-1 text-[11px] text-zinc-200"
          >
            {copiado ? (
              <Check className="h-3 w-3 text-emerald-400" />
            ) : (
              <Copy className="h-3 w-3" />
            )}
            {copiado ? 'Copiado' : 'Copiar código'}
          </button>
        )}
      </div>

      <div className="grid min-h-0 flex-1 grid-cols-1 gap-2.5 lg:grid-cols-12">
        <div className="vidrio-interno overflow-y-auto rounded-xl p-2 lg:col-span-5">
          {cargandoArbol ? (
            <p className="p-4 text-center text-xs text-zinc-400">Cargando árbol...</p>
          ) : errorArbol ? (
            <p className="p-4 text-xs text-red-300">{errorArbol}</p>
          ) : arbol.length === 0 ? (
            <p className="p-4 text-center text-xs text-zinc-500">
              No hay archivos disponibles para esta fuente.
            </p>
          ) : (
            arbol.map((nodo) => (
              <RamaArbol
                key={nodo.ruta}
                nodo={nodo}
                rutaSeleccionada={vistaPrevia?.ruta ?? null}
                alSeleccionarArchivo={abrirArchivo}
                profundidad={0}
              />
            ))
          )}
        </div>

        <div className="vidrio-interno flex min-h-0 flex-col overflow-hidden rounded-xl lg:col-span-7">
          {cargandoArchivo ? (
            <p className="p-6 text-center text-xs text-zinc-400">Leyendo archivo...</p>
          ) : !vistaPrevia ? (
            <p className="p-6 text-center text-xs text-zinc-500">
              Selecciona un archivo del árbol para inspeccionar su código.
            </p>
          ) : (
            <>
              <div className="flex items-center justify-between border-b border-white/10 px-3 py-2 text-[11px] text-zinc-400">
                <span className="truncate font-mono text-zinc-200">{vistaPrevia.ruta}</span>
                <span className="shrink-0">{formatearBytes(vistaPrevia.tamano)}</span>
              </div>
              {vistaPrevia.binario ? (
                <p className="p-6 text-center text-xs text-amber-300">
                  Archivo binario: la vista previa de texto no está disponible.
                </p>
              ) : vistaPrevia.demasiado_grande ? (
                <p className="p-6 text-center text-xs text-amber-300">
                  El archivo supera el límite de 512 KB para previsualización rápida.
                </p>
              ) : (
                <pre className="flex-1 overflow-auto p-3 font-mono text-[11px] leading-relaxed">
                  {htmlResaltado !== null ? (
                    <code
                      className="hljs"
                      dangerouslySetInnerHTML={{ __html: htmlResaltado }}
                    />
                  ) : (
                    <code className="hljs text-zinc-200">{vistaPrevia.contenido}</code>
                  )}
                </pre>
              )}
            </>
          )}
        </div>
      </div>
    </div>
  );
}
