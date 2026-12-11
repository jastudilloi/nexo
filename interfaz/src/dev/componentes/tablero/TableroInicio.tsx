import type {
  DatosTablero,
  EstadoConexionVps,
  EventoCalendario,
  IdWidgetTablero,
  Proyecto,
  RepoGithub,
  TipoNota,
  WidgetTablero,
} from '@compartido/tipos/dominio';
import { CalendarioAgenda } from '@dev/componentes/tablero/CalendarioAgenda';
import {
  WidgetCapturaRapida,
  WidgetMetricas,
  WidgetNotasAntiguas,
  WidgetProyectosRecientes,
  WidgetPulso,
  WidgetReposGithub,
  WidgetTicketsOficina,
  WidgetUltimasReleases,
} from '@dev/componentes/tablero/WidgetsTablero';
import { comandosDev } from '@dev/servicios/comandos_dev';
import { ArrowDown, ArrowUp, Eye, EyeOff, FolderPlus, LayoutGrid, SlidersHorizontal } from 'lucide-react';
import { useEffect, useState } from 'react';

interface PropsTableroInicio {
  tablero: DatosTablero | null;
  proyectos: Proyecto[];
  eventos: EventoCalendario[];
  widgets: WidgetTablero[];
  conexionVps: EstadoConexionVps;
  githubConfigurado: boolean;
  alGuardarWidgets: (widgets: WidgetTablero[]) => Promise<void>;
  alAbrirProyecto: (id: number) => void;
  alAbrirBandeja: () => void;
  alNuevoProyecto: () => void;
  alCrearNota: (proyectoId: number, contenido: string, tipo: TipoNota) => Promise<void>;
  alNuevoEvento: (fechaInicial?: string) => void;
  alEditarEvento: (ev: EventoCalendario) => void;
  alAlternarEvento: (ev: EventoCalendario) => void;
  alEliminarEvento: (id: number) => void;
}

const ETIQUETA_WIDGET: Record<IdWidgetTablero, string> = {
  metricas: 'Reloj y Progreso Global',
  pulso: 'Pulso y Próximas Entregas',
  tickets_oficina: 'Tickets de Oficina',
  notas_antiguas: 'Radar de Pendientes (>= 7 días)',
  calendario: 'Calendario y Agenda',
  captura_rapida: 'Captura Rápida',
  ultimas_releases: 'Últimas Actualizaciones',
  repos_github: 'Repositorios GitHub',
  proyectos_recientes: 'Continuar donde quedaste',
};

export function TableroInicio({
  tablero,
  proyectos,
  eventos,
  widgets,
  conexionVps,
  githubConfigurado,
  alGuardarWidgets,
  alAbrirProyecto,
  alAbrirBandeja,
  alNuevoProyecto,
  alCrearNota,
  alNuevoEvento,
  alEditarEvento,
  alAlternarEvento,
  alEliminarEvento,
}: PropsTableroInicio) {
  const [modoEditar, setModoEditar] = useState(false);
  const [reposGithub, setReposGithub] = useState<RepoGithub[]>([]);

  const widgetReposVisible = widgets.some((w) => w.id === 'repos_github' && w.visible);

  useEffect(() => {
    if (!githubConfigurado || !widgetReposVisible) return;
    void comandosDev
      .listarReposGithub()
      .then((res) => setReposGithub(res.repos))
      .catch(() => setReposGithub([]));
  }, [githubConfigurado, widgetReposVisible]);

  if (!tablero) {
    return (
      <div className="flex flex-1 items-center justify-center text-sm text-zinc-400">
        Cargando tablero de Nexo...
      </div>
    );
  }

  function alternarVisibilidad(id: IdWidgetTablero) {
    const siguientes = widgets.map((w) => (w.id === id ? { ...w, visible: !w.visible } : w));
    void alGuardarWidgets(siguientes);
  }

  function moverWidget(indice: number, delta: -1 | 1) {
    const destino = indice + delta;
    if (destino < 0 || destino >= widgets.length) return;
    const copia = [...widgets];
    const [item] = copia.splice(indice, 1);
    copia.splice(destino, 0, item);
    void alGuardarWidgets(copia);
  }

  function renderizarWidget(id: IdWidgetTablero) {
    switch (id) {
      case 'metricas':
        return <WidgetMetricas tablero={tablero!} />;
      case 'pulso':
        return <WidgetPulso tablero={tablero!} alAbrirProyecto={alAbrirProyecto} />;
      case 'tickets_oficina':
        return (
          <WidgetTicketsOficina
            tablero={tablero!}
            conectada={conexionVps.conectada}
            alAbrirBandeja={alAbrirBandeja}
          />
        );
      case 'notas_antiguas':
        return <WidgetNotasAntiguas tablero={tablero!} alAbrirProyecto={alAbrirProyecto} />;
      case 'calendario':
        return (
          <CalendarioAgenda
            fechasLimite={tablero!.fechas_limite}
            eventos={eventos}
            alNuevoEvento={alNuevoEvento}
            alEditarEvento={alEditarEvento}
            alAlternarEvento={alAlternarEvento}
            alEliminarEvento={alEliminarEvento}
            alAbrirProyecto={alAbrirProyecto}
          />
        );
      case 'captura_rapida':
        return <WidgetCapturaRapida proyectos={proyectos} alCrearNota={alCrearNota} />;
      case 'ultimas_releases':
        return <WidgetUltimasReleases tablero={tablero!} alAbrirProyecto={alAbrirProyecto} />;
      case 'repos_github':
        return <WidgetReposGithub repos={reposGithub} configurado={githubConfigurado} />;
      case 'proyectos_recientes':
        return <WidgetProyectosRecientes tablero={tablero!} alAbrirProyecto={alAbrirProyecto} />;
    }
  }

  return (
    <div className="flex-1 overflow-y-auto p-5">
      <div className="mx-auto max-w-7xl space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <LayoutGrid className="nexo-acento-texto h-5 w-5" />
            <div>
              <h1 className="text-base font-semibold text-zinc-100">Tablero de Control</h1>
              <p className="text-xs text-zinc-400">
                Tus proyectos personales y de oficina en un solo vistazo
              </p>
            </div>
          </div>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() => setModoEditar((v) => !v)}
              className={`inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-medium ${
                modoEditar ? 'nexo-pildora-activa text-white' : 'vidrio-pildora text-zinc-200'
              }`}
            >
              <SlidersHorizontal className="h-3.5 w-3.5" />
              {modoEditar ? 'Terminar edición' : 'Editar tablero'}
            </button>
            <button
              type="button"
              onClick={alNuevoProyecto}
              className="nexo-btn-primario inline-flex items-center gap-1.5 rounded-xl px-3.5 py-1.5 text-xs font-medium"
            >
              <FolderPlus className="h-3.5 w-3.5" />
              Nuevo proyecto
            </button>
          </div>
        </div>

        {modoEditar && (
          <div className="vidrio-tarjeta animar-entrada rounded-2xl p-4">
            <p className="mb-3 text-xs font-medium text-zinc-300">
              Muestra, oculta o reordena los widgets de tu tablero:
            </p>
            <div className="grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
              {widgets.map((w, idx) => (
                <div
                  key={w.id}
                  className="vidrio-interno flex items-center justify-between gap-2 rounded-xl px-3 py-2 text-xs"
                >
                  <button
                    type="button"
                    onClick={() => alternarVisibilidad(w.id)}
                    className="flex min-w-0 items-center gap-2 text-left"
                  >
                    {w.visible ? (
                      <Eye className="nexo-acento-texto h-3.5 w-3.5 shrink-0" />
                    ) : (
                      <EyeOff className="h-3.5 w-3.5 shrink-0 text-zinc-500" />
                    )}
                    <span
                      className={`truncate ${w.visible ? 'text-zinc-100' : 'text-zinc-500'}`}
                    >
                      {ETIQUETA_WIDGET[w.id]}
                    </span>
                  </button>
                  <div className="flex shrink-0 items-center gap-1">
                    <button
                      type="button"
                      disabled={idx === 0}
                      onClick={() => moverWidget(idx, -1)}
                      className="vidrio-pildora rounded p-1 text-zinc-300 disabled:opacity-35"
                    >
                      <ArrowUp className="h-3 w-3" />
                    </button>
                    <button
                      type="button"
                      disabled={idx === widgets.length - 1}
                      onClick={() => moverWidget(idx, 1)}
                      className="vidrio-pildora rounded p-1 text-zinc-300 disabled:opacity-35"
                    >
                      <ArrowDown className="h-3 w-3" />
                    </button>
                  </div>
                </div>
              ))}
            </div>
          </div>
        )}

        <div className="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3">
          {widgets
            .filter((w) => w.visible)
            .map((w) => (
              <div key={w.id} className={w.id === 'calendario' ? 'md:row-span-2' : ''}>
                {renderizarWidget(w.id)}
              </div>
            ))}
        </div>
      </div>
    </div>
  );
}
