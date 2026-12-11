import { InsigniaEstadoProyecto, InsigniaTipoNota } from '@compartido/componentes/InsigniaEstado';
import type {
  DatosTablero,
  Proyecto,
  RepoGithub,
  TipoNota,
} from '@compartido/tipos/dominio';
import { formatearFechaCorta } from '@compartido/utilidades/formatos';
import {
  Activity,
  Clock,
  FolderGit2,
  Inbox,
  Rocket,
  Send,
  Sparkles,
  Tag,
} from 'lucide-react';
import { useEffect, useState, type FormEvent } from 'react';

export function WidgetMetricas({ tablero }: { tablero: DatosTablero }) {
  const [ahora, setAhora] = useState(() => new Date());

  useEffect(() => {
    const id = setInterval(() => setAhora(new Date()), 30_000);
    return () => clearInterval(id);
  }, []);

  const tasa = Math.max(0, Math.min(100, tablero.estadisticas.tasa_completado));
  const radio = 26;
  const circunferencia = 2 * Math.PI * radio;
  const desplazamiento = circunferencia * (1 - tasa / 100);

  return (
    <div className="vidrio-tarjeta flex flex-col justify-between gap-4 rounded-2xl p-4">
      <div className="flex items-start justify-between">
        <div>
          <p className="text-xs text-zinc-400">
            {ahora.toLocaleDateString('es-ES', {
              weekday: 'long',
              day: 'numeric',
              month: 'long',
            })}
          </p>
          <p className="mt-0.5 text-2xl font-bold tracking-tight text-zinc-100">
            {ahora.toLocaleTimeString('es-ES', { hour: '2-digit', minute: '2-digit' })}
          </p>
        </div>

        <div className="relative flex h-16 w-16 items-center justify-center">
          <svg className="h-16 w-16 -rotate-90" viewBox="0 0 64 64">
            <circle
              cx="32"
              cy="32"
              r={radio}
              fill="none"
              stroke="rgba(255,255,255,0.1)"
              strokeWidth="5"
            />
            <circle
              cx="32"
              cy="32"
              r={radio}
              fill="none"
              stroke="rgb(var(--nexo-accent-rgb))"
              strokeWidth="5"
              strokeLinecap="round"
              strokeDasharray={circunferencia}
              strokeDashoffset={desplazamiento}
            />
          </svg>
          <span className="absolute text-xs font-bold text-zinc-100">{tasa}%</span>
        </div>
      </div>

      <div className="grid grid-cols-3 gap-2 text-center">
        <div className="vidrio-interno rounded-xl p-2">
          <span className="block text-base font-bold text-zinc-100">
            {tablero.estadisticas.total_proyectos}
          </span>
          <span className="text-[10px] text-zinc-400">Proyectos</span>
        </div>
        <div className="vidrio-interno rounded-xl p-2">
          <span className="block text-base font-bold text-emerald-300">
            {tablero.estadisticas.por_estado.produccion ?? 0}
          </span>
          <span className="text-[10px] text-zinc-400">Producción</span>
        </div>
        <div className="vidrio-interno rounded-xl p-2">
          <span className="block text-base font-bold text-zinc-100">
            {tablero.estadisticas.notas_completadas}/{tablero.estadisticas.total_notas}
          </span>
          <span className="text-[10px] text-zinc-400">Notas</span>
        </div>
      </div>
    </div>
  );
}

export function WidgetPulso({
  tablero,
  alAbrirProyecto,
}: {
  tablero: DatosTablero;
  alAbrirProyecto: (id: number) => void;
}) {
  const proximas = tablero.fechas_limite.slice(0, 4);

  return (
    <div className="vidrio-tarjeta flex flex-col gap-3 rounded-2xl p-4">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2">
          <Activity className="nexo-acento-texto h-4 w-4" />
          <h3 className="text-sm font-semibold text-zinc-100">Pulso y Próximas Entregas</h3>
        </div>
        <span className="text-[11px] text-zinc-400">
          {tablero.estadisticas.por_estado.pruebas ?? 0} en pruebas
        </span>
      </div>

      {proximas.length === 0 ? (
        <p className="vidrio-interno rounded-xl p-4 text-center text-xs text-zinc-400">
          No hay fechas límite pendientes en proyectos o notas.
        </p>
      ) : (
        <div className="space-y-1.5">
          {proximas.map((item) => (
            <button
              key={`${item.clase}-${item.id}`}
              type="button"
              onClick={() => alAbrirProyecto(item.proyecto_id)}
              className="vidrio-interno vidrio-interno-interactivo flex w-full items-center justify-between gap-2 rounded-xl px-3 py-2 text-left"
            >
              <div className="min-w-0">
                <span className="block truncate text-xs font-medium text-zinc-100">
                  {item.titulo}
                </span>
                <span className="block truncate text-[10px] text-zinc-400">
                  {item.nombre_proyecto}
                </span>
              </div>
              <span className="nexo-insignia-acento shrink-0 rounded-lg px-2 py-0.5 text-[10px] font-medium">
                {formatearFechaCorta(item.fecha_limite)}
              </span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

export function WidgetTicketsOficina({
  tablero,
  conectada,
  alAbrirBandeja,
}: {
  tablero: DatosTablero;
  conectada: boolean;
  alAbrirBandeja: () => void;
}) {
  const r = tablero.resumen_tickets;
  return (
    <div className="vidrio-tarjeta flex flex-col justify-between gap-3 rounded-2xl p-4">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2">
          <Inbox className="nexo-acento-texto h-4 w-4" />
          <h3 className="text-sm font-semibold text-zinc-100">Tickets de Oficina</h3>
        </div>
        <span className="text-[11px] text-zinc-400">
          {conectada ? 'En vivo' : 'Caché local'}
        </span>
      </div>

      <div className="grid grid-cols-3 gap-2 text-center">
        <div className="vidrio-interno rounded-xl p-2">
          <span className="block text-lg font-bold text-rose-300">{r.nuevos}</span>
          <span className="text-[10px] text-zinc-400">Nuevos</span>
        </div>
        <div className="vidrio-interno rounded-xl p-2">
          <span className="block text-lg font-bold text-amber-300">{r.en_revision}</span>
          <span className="text-[10px] text-zinc-400">En revisión</span>
        </div>
        <div className="vidrio-interno rounded-xl p-2">
          <span className="block text-lg font-bold text-sky-300">{r.en_progreso}</span>
          <span className="text-[10px] text-zinc-400">En progreso</span>
        </div>
      </div>

      <button
        type="button"
        onClick={alAbrirBandeja}
        className="vidrio-pildora w-full rounded-xl py-2 text-xs font-medium text-zinc-100"
      >
        Abrir bandeja ({r.total_abiertos} abiertos)
      </button>
    </div>
  );
}

export function WidgetNotasAntiguas({
  tablero,
  alAbrirProyecto,
}: {
  tablero: DatosTablero;
  alAbrirProyecto: (id: number) => void;
}) {
  return (
    <div className="vidrio-tarjeta flex flex-col gap-3 rounded-2xl p-4">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2">
          <Clock className="nexo-acento-texto h-4 w-4" />
          <h3 className="text-sm font-semibold text-zinc-100">Radar de Pendientes (&gt;= 7 días)</h3>
        </div>
        <span className="text-[11px] text-zinc-400">{tablero.notas_antiguas.length}</span>
      </div>

      {tablero.notas_antiguas.length === 0 ? (
        <p className="vidrio-interno rounded-xl p-4 text-center text-xs text-zinc-400">
          Sin notas estancadas. Todo al día.
        </p>
      ) : (
        <div className="space-y-1.5">
          {tablero.notas_antiguas.map((n) => (
            <button
              key={n.id}
              type="button"
              onClick={() => alAbrirProyecto(n.proyecto_id)}
              className="vidrio-interno vidrio-interno-interactivo flex w-full items-center justify-between gap-2 rounded-xl px-3 py-2 text-left"
            >
              <div className="min-w-0">
                <p className="truncate text-xs text-zinc-200">{n.contenido}</p>
                <div className="mt-1 flex items-center gap-1.5">
                  <InsigniaTipoNota tipo={n.tipo} />
                  <span className="truncate text-[10px] text-zinc-400">{n.nombre_proyecto}</span>
                </div>
              </div>
              <span className="shrink-0 text-[11px] font-medium text-amber-300">
                {n.dias_antiguedad}d
              </span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

export function WidgetCapturaRapida({
  proyectos,
  alCrearNota,
}: {
  proyectos: Proyecto[];
  alCrearNota: (proyectoId: number, contenido: string, tipo: TipoNota) => Promise<void>;
}) {
  const [proyectoId, setProyectoId] = useState<number>(() => proyectos[0]?.id ?? 0);
  const [tipo, setTipo] = useState<TipoNota>('general');
  const [contenido, setContenido] = useState('');
  const [enviando, setEnviando] = useState(false);

  useEffect(() => {
    if (!proyectoId && proyectos[0]) {
      setProyectoId(proyectos[0].id);
    }
  }, [proyectoId, proyectos]);

  async function enviar(ev: FormEvent) {
    ev.preventDefault();
    if (!proyectoId || !contenido.trim() || enviando) return;
    setEnviando(true);
    try {
      await alCrearNota(proyectoId, contenido.trim(), tipo);
      setContenido('');
    } finally {
      setEnviando(false);
    }
  }

  return (
    <form onSubmit={enviar} className="vidrio-tarjeta flex flex-col gap-3 rounded-2xl p-4">
      <div className="flex items-center gap-2">
        <Sparkles className="nexo-acento-texto h-4 w-4" />
        <h3 className="text-sm font-semibold text-zinc-100">Captura Rápida</h3>
      </div>

      <div className="grid grid-cols-2 gap-2">
        <select
          value={proyectoId}
          onChange={(ev) => setProyectoId(Number(ev.target.value))}
          className="vidrio-entrada rounded-xl px-2.5 py-1.5 text-xs"
          disabled={proyectos.length === 0}
        >
          {proyectos.length === 0 ? (
            <option value={0}>Sin proyectos</option>
          ) : (
            proyectos.map((p) => (
              <option key={p.id} value={p.id}>
                {p.nombre}
              </option>
            ))
          )}
        </select>

        <select
          value={tipo}
          onChange={(ev) => setTipo(ev.target.value as TipoNota)}
          className="vidrio-entrada rounded-xl px-2.5 py-1.5 text-xs"
        >
          <option value="general">General</option>
          <option value="mejora">Mejora</option>
          <option value="error">Error</option>
          <option value="actualizacion">Actualización</option>
        </select>
      </div>

      <textarea
        rows={2}
        value={contenido}
        onChange={(ev) => setContenido(ev.target.value)}
        placeholder="Anota una idea, error o pendiente técnico..."
        className="vidrio-entrada w-full resize-none rounded-xl px-3 py-2 text-xs"
      />

      <button
        type="submit"
        disabled={!proyectoId || !contenido.trim() || enviando}
        className="nexo-btn-primario inline-flex items-center justify-center gap-1.5 rounded-xl py-2 text-xs font-medium"
      >
        <Send className="h-3.5 w-3.5" />
        {enviando ? 'Guardando...' : 'Guardar nota'}
      </button>
    </form>
  );
}

export function WidgetUltimasReleases({
  tablero,
  alAbrirProyecto,
}: {
  tablero: DatosTablero;
  alAbrirProyecto: (id: number) => void;
}) {
  return (
    <div className="vidrio-tarjeta flex flex-col gap-3 rounded-2xl p-4">
      <div className="flex items-center gap-2">
        <Rocket className="nexo-acento-texto h-4 w-4" />
        <h3 className="text-sm font-semibold text-zinc-100">Últimas Actualizaciones</h3>
      </div>

      {tablero.releases_recientes.length === 0 ? (
        <p className="vidrio-interno rounded-xl p-4 text-center text-xs text-zinc-400">
          Todavía no hay releases documentadas.
        </p>
      ) : (
        <div className="space-y-1.5">
          {tablero.releases_recientes.map((rel) => (
            <button
              key={rel.id}
              type="button"
              onClick={() => alAbrirProyecto(rel.proyecto_id)}
              className="vidrio-interno vidrio-interno-interactivo flex w-full items-center justify-between gap-2 rounded-xl px-3 py-2 text-left"
            >
              <div className="min-w-0">
                <span className="block truncate text-xs font-medium text-zinc-100">
                  {rel.titulo || `Release ${rel.version}`}
                </span>
                <span className="block truncate text-[10px] text-zinc-400">
                  {rel.nombre_proyecto} · {formatearFechaCorta(rel.creado_en)}
                </span>
              </div>
              <span className="nexo-insignia-acento shrink-0 rounded-md px-2 py-0.5 font-mono text-[11px]">
                {rel.version}
              </span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

export function WidgetReposGithub({
  repos,
  configurado,
}: {
  repos: RepoGithub[];
  configurado: boolean;
}) {
  return (
    <div className="vidrio-tarjeta flex flex-col gap-3 rounded-2xl p-4">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2">
          <FolderGit2 className="nexo-acento-texto h-4 w-4" />
          <h3 className="text-sm font-semibold text-zinc-100">Repositorios GitHub</h3>
        </div>
        <span className="text-[11px] text-zinc-400">{repos.length}</span>
      </div>

      {!configurado ? (
        <p className="vidrio-interno rounded-xl p-4 text-center text-xs text-zinc-400">
          Configura tu GITHUB_TOKEN en Ajustes para ver tus repositorios.
        </p>
      ) : (
        <div className="max-h-40 space-y-1.5 overflow-y-auto pr-1">
          {repos.slice(0, 8).map((r) => (
            <div
              key={r.nombre_completo}
              className="vidrio-interno flex items-center justify-between rounded-xl px-3 py-2 text-xs"
            >
              <span className="truncate text-zinc-200">{r.nombre_completo}</span>
              <span className="text-[10px] text-zinc-400">
                {r.privado ? 'Privado' : 'Público'}
              </span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

export function WidgetProyectosRecientes({
  tablero,
  alAbrirProyecto,
}: {
  tablero: DatosTablero;
  alAbrirProyecto: (id: number) => void;
}) {
  return (
    <div className="vidrio-tarjeta flex flex-col gap-3 rounded-2xl p-4">
      <div className="flex items-center gap-2">
        <Tag className="nexo-acento-texto h-4 w-4" />
        <h3 className="text-sm font-semibold text-zinc-100">Continuar donde quedaste</h3>
      </div>

      {tablero.proyectos_recientes.length === 0 ? (
        <p className="vidrio-interno rounded-xl p-4 text-center text-xs text-zinc-400">
          Crea tu primer proyecto para comenzar.
        </p>
      ) : (
        <div className="grid gap-2 sm:grid-cols-2">
          {tablero.proyectos_recientes.map((p) => (
            <button
              key={p.id}
              type="button"
              onClick={() => alAbrirProyecto(p.id)}
              className="vidrio-interno vidrio-interno-interactivo flex flex-col gap-1.5 rounded-xl p-3 text-left"
            >
              <div className="flex items-center justify-between gap-2">
                <span className="truncate text-xs font-semibold text-zinc-100">{p.nombre}</span>
                <span className="text-[10px] text-zinc-400">{p.version}</span>
              </div>
              <div className="flex items-center justify-between gap-2">
                <InsigniaEstadoProyecto estado={p.estado} />
                <span className="text-[10px] text-zinc-400">
                  {p.notas_pendientes ?? 0} pendientes
                </span>
              </div>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
