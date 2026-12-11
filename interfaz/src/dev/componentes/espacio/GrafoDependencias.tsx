import type { GrafoDependencias as DatosGrafo } from '@compartido/tipos/dominio';
import { comandosDev } from '@dev/servicios/comandos_dev';
import { Network, RefreshCw, ZoomIn, ZoomOut } from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';

interface PropsGrafoDependencias {
  proyectoId: number;
  tieneLocal: boolean;
  alAbrirArchivo: (ruta: string) => void;
}

const PALETA_GRUPOS = [
  '#f43f5e',
  '#38bdf8',
  '#10b981',
  '#a855f7',
  '#f59e0b',
  '#ec4899',
  '#22d3ee',
];

export function GrafoDependencias({
  proyectoId,
  tieneLocal,
  alAbrirArchivo,
}: PropsGrafoDependencias) {
  const [grafo, setGrafo] = useState<DatosGrafo | null>(null);
  const [cargando, setCargando] = useState(false);
  const [hoverId, setHoverId] = useState<string | null>(null);
  const [zoom, setZoom] = useState(1);

  async function cargar() {
    if (!tieneLocal) {
      setGrafo({ configurado: false, nodos: [], enlaces: [] });
      return;
    }
    setCargando(true);
    try {
      const res = await comandosDev.construirGrafoDependencias(proyectoId);
      setGrafo(res);
    } catch {
      setGrafo({ configurado: false, nodos: [], enlaces: [] });
    } finally {
      setCargando(false);
    }
  }

  useEffect(() => {
    void cargar();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [proyectoId, tieneLocal]);

  const disposicion = useMemo(() => {
    if (!grafo || grafo.nodos.length === 0) {
      return { posiciones: new Map<string, { x: number; y: number; color: string }>(), grupos: [] as string[] };
    }

    const gruposUnicos = Array.from(new Set(grafo.nodos.map((n) => n.grupo)));
    const mapaColores = new Map<string, string>();
    gruposUnicos.forEach((g, idx) => {
      mapaColores.set(g, PALETA_GRUPOS[idx % PALETA_GRUPOS.length]);
    });

    // Disposición agrupada en anillos concéntricos determinista y ligera
    const centroX = 240;
    const centroY = 165;
    const posiciones = new Map<string, { x: number; y: number; color: string }>();

    const porGrupo = new Map<string, typeof grafo.nodos>();
    for (const n of grafo.nodos) {
      const arr = porGrupo.get(n.grupo) ?? [];
      arr.push(n);
      porGrupo.set(n.grupo, arr);
    }

    let indiceGlobal = 0;
    const total = grafo.nodos.length;
    for (const [grupo, nodosGrupo] of porGrupo.entries()) {
      const color = mapaColores.get(grupo) ?? '#f43f5e';
      for (let i = 0; i < nodosGrupo.length; i++) {
        const angulo = (indiceGlobal / Math.max(1, total)) * Math.PI * 2;
        const radio = total > 24 ? (indiceGlobal % 2 === 0 ? 128 : 82) : 112;
        posiciones.set(nodosGrupo[i].id, {
          x: centroX + Math.cos(angulo) * radio,
          y: centroY + Math.sin(angulo) * radio,
          color,
        });
        indiceGlobal++;
      }
    }

    return { posiciones, grupos: gruposUnicos };
  }, [grafo]);

  const vecinosHover = useMemo(() => {
    const set = new Set<string>();
    if (!hoverId || !grafo) return set;
    set.add(hoverId);
    for (const e of grafo.enlaces) {
      if (e.origen === hoverId) set.add(e.destino);
      if (e.destino === hoverId) set.add(e.origen);
    }
    return set;
  }, [grafo, hoverId]);

  return (
    <div className="vidrio-tarjeta flex flex-col gap-2.5 rounded-2xl p-3.5">
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <Network className="nexo-acento-texto h-4 w-4" />
          <h3 className="text-xs font-semibold uppercase tracking-wider text-zinc-200">
            Grafo de Dependencias
          </h3>
        </div>
        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={() => setZoom((z) => Math.max(0.7, Number((z - 0.15).toFixed(2))))}
            className="vidrio-pildora rounded-lg p-1 text-zinc-300"
            title="Alejar"
          >
            <ZoomOut className="h-3 w-3" />
          </button>
          <button
            type="button"
            onClick={() => setZoom((z) => Math.min(1.8, Number((z + 0.15).toFixed(2))))}
            className="vidrio-pildora rounded-lg p-1 text-zinc-300"
            title="Acercar"
          >
            <ZoomIn className="h-3 w-3" />
          </button>
          <button
            type="button"
            onClick={() => void cargar()}
            className="vidrio-pildora rounded-lg p-1 text-zinc-300"
            title="Recalcular grafo"
          >
            <RefreshCw className={`h-3 w-3 ${cargando ? 'animate-spin' : ''}`} />
          </button>
        </div>
      </div>

      {!tieneLocal || !grafo?.configurado ? (
        <p className="vidrio-interno rounded-xl p-5 text-center text-xs text-zinc-500">
          Asocia una carpeta local al proyecto para visualizar el grafo de dependencias.
        </p>
      ) : grafo.nodos.length === 0 ? (
        <p className="vidrio-interno rounded-xl p-5 text-center text-xs text-zinc-500">
          No se detectaron módulos de código en la carpeta local.
        </p>
      ) : (
        <>
          <div className="vidrio-interno relative h-64 overflow-hidden rounded-xl">
            <svg
              viewBox="0 0 480 330"
              className="h-full w-full select-none"
              style={{ transform: `scale(${zoom})`, transformOrigin: 'center center' }}
            >
              {grafo.enlaces.map((e, i) => {
                const p1 = disposicion.posiciones.get(e.origen);
                const p2 = disposicion.posiciones.get(e.destino);
                if (!p1 || !p2) return null;
                const resaltado =
                  hoverId !== null && (e.origen === hoverId || e.destino === hoverId);
                return (
                  <line
                    key={i}
                    x1={p1.x}
                    y1={p1.y}
                    x2={p2.x}
                    y2={p2.y}
                    stroke={resaltado ? 'rgb(var(--nexo-accent-soft-rgb))' : 'rgba(255,255,255,0.14)'}
                    strokeWidth={resaltado ? 1.8 : 0.9}
                    strokeOpacity={hoverId && !resaltado ? 0.18 : 0.9}
                  />
                );
              })}

              {grafo.nodos.map((n) => {
                const pos = disposicion.posiciones.get(n.id);
                if (!pos) return null;
                const atenuado = hoverId !== null && !vecinosHover.has(n.id);
                return (
                  <g
                    key={n.id}
                    className="cursor-pointer"
                    onMouseEnter={() => setHoverId(n.id)}
                    onMouseLeave={() => setHoverId(null)}
                    onClick={() => alAbrirArchivo(n.id)}
                    opacity={atenuado ? 0.25 : 1}
                  >
                    <circle
                      cx={pos.x}
                      cy={pos.y}
                      r={hoverId === n.id ? 6.5 : 4.5}
                      fill={pos.color}
                      stroke="rgba(255,255,255,0.55)"
                      strokeWidth={1}
                    />
                    {(hoverId === n.id || grafo.nodos.length <= 14) && (
                      <text
                        x={pos.x}
                        y={pos.y - 9}
                        textAnchor="middle"
                        fill="#f4f4f5"
                        fontSize="9"
                      >
                        {n.nombre}
                      </text>
                    )}
                  </g>
                );
              })}
            </svg>

            {hoverId && (
              <div className="pointer-events-none absolute right-2 bottom-2 left-2 truncate rounded-lg bg-black/75 px-2.5 py-1 font-mono text-[10px] text-zinc-200">
                {hoverId} (clic para abrir)
              </div>
            )}
          </div>

          <div className="flex items-center justify-between text-[10px] text-zinc-400">
            <span>{grafo.nodos.length} archivos</span>
            <span>{grafo.enlaces.length} conexiones</span>
          </div>
        </>
      )}
    </div>
  );
}
