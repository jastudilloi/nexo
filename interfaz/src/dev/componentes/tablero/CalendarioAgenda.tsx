import type { ElementoFechaLimite, EventoCalendario } from '@compartido/tipos/dominio';
import { ETIQUETA_CATEGORIA_EVENTO } from '@compartido/utilidades/formatos';
import { Calendar, Check, ChevronLeft, ChevronRight, Plus, Trash2 } from 'lucide-react';
import { useMemo, useState } from 'react';

interface PropsCalendarioAgenda {
  fechasLimite: ElementoFechaLimite[];
  eventos: EventoCalendario[];
  alNuevoEvento: (fechaInicial?: string) => void;
  alEditarEvento: (evento: EventoCalendario) => void;
  alAlternarEvento: (evento: EventoCalendario) => void;
  alEliminarEvento: (id: number) => void;
  alAbrirProyecto: (proyectoId: number) => void;
}

const NOMBRES_MESES = [
  'Enero',
  'Febrero',
  'Marzo',
  'Abril',
  'Mayo',
  'Junio',
  'Julio',
  'Agosto',
  'Septiembre',
  'Octubre',
  'Noviembre',
  'Diciembre',
];

const DIAS_SEMANA = ['Lu', 'Ma', 'Mi', 'Ju', 'Vi', 'Sá', 'Do'];

function aFechaIso(fecha: Date): string {
  const y = fecha.getFullYear();
  const m = String(fecha.getMonth() + 1).padStart(2, '0');
  const d = String(fecha.getDate()).padStart(2, '0');
  return `${y}-${m}-${d}`;
}

export function CalendarioAgenda({
  fechasLimite,
  eventos,
  alNuevoEvento,
  alEditarEvento,
  alAlternarEvento,
  alEliminarEvento,
  alAbrirProyecto,
}: PropsCalendarioAgenda) {
  const hoyIso = aFechaIso(new Date());
  const [mesActual, setMesActual] = useState(() => {
    const ahora = new Date();
    return new Date(ahora.getFullYear(), ahora.getMonth(), 1);
  });
  const [diaSeleccionado, setDiaSeleccionado] = useState<string>(hoyIso);

  const celdas = useMemo(() => {
    const anio = mesActual.getFullYear();
    const mes = mesActual.getMonth();
    const primerDiaSemana = (new Date(anio, mes, 1).getDay() + 6) % 7; // Lunes = 0
    const diasEnMes = new Date(anio, mes + 1, 0).getDate();
    const resultado: Array<{ iso: string; numero: number } | null> = [];

    for (let i = 0; i < primerDiaSemana; i++) resultado.push(null);
    for (let d = 1; d <= diasEnMes; d++) {
      resultado.push({
        iso: `${anio}-${String(mes + 1).padStart(2, '0')}-${String(d).padStart(2, '0')}`,
        numero: d,
      });
    }
    return resultado;
  }, [mesActual]);

  const puntosPorDia = useMemo(() => {
    const mapa = new Map<string, string[]>();
    for (const ev of eventos) {
      const lista = mapa.get(ev.fecha_evento) ?? [];
      lista.push(ev.color || '#10b981');
      mapa.set(ev.fecha_evento, lista);
    }
    for (const fl of fechasLimite) {
      const f = fl.fecha_limite.slice(0, 10);
      const lista = mapa.get(f) ?? [];
      lista.push('#f43f5e');
      mapa.set(f, lista);
    }
    return mapa;
  }, [eventos, fechasLimite]);

  const eventosDelDia = useMemo(
    () => eventos.filter((e) => e.fecha_evento === diaSeleccionado),
    [diaSeleccionado, eventos]
  );

  const fechasDelDia = useMemo(
    () => fechasLimite.filter((f) => f.fecha_limite.slice(0, 10) === diaSeleccionado),
    [diaSeleccionado, fechasLimite]
  );

  return (
    <div className="vidrio-tarjeta flex flex-col gap-3 rounded-2xl p-4">
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <Calendar className="nexo-acento-texto h-4 w-4" />
          <h3 className="text-sm font-semibold text-zinc-100">Calendario y Agenda</h3>
        </div>
        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={() =>
              setMesActual((m) => new Date(m.getFullYear(), m.getMonth() - 1, 1))
            }
            className="vidrio-pildora rounded-lg p-1 text-zinc-300"
          >
            <ChevronLeft className="h-3.5 w-3.5" />
          </button>
          <span className="min-w-[116px] text-center text-xs font-medium text-zinc-200">
            {NOMBRES_MESES[mesActual.getMonth()]} {mesActual.getFullYear()}
          </span>
          <button
            type="button"
            onClick={() =>
              setMesActual((m) => new Date(m.getFullYear(), m.getMonth() + 1, 1))
            }
            className="vidrio-pildora rounded-lg p-1 text-zinc-300"
          >
            <ChevronRight className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            onClick={() => alNuevoEvento(diaSeleccionado)}
            className="nexo-btn-primario ml-1 inline-flex items-center gap-1 rounded-lg px-2 py-1 text-[11px] font-medium"
          >
            <Plus className="h-3 w-3" />
            Evento
          </button>
        </div>
      </div>

      <div className="grid grid-cols-7 gap-1 text-center text-[10px] font-medium text-zinc-400">
        {DIAS_SEMANA.map((d) => (
          <span key={d}>{d}</span>
        ))}
      </div>

      <div className="grid grid-cols-7 gap-1">
        {celdas.map((celda, idx) => {
          if (!celda) return <div key={`vacio-${idx}`} className="h-8" />;
          const colores = puntosPorDia.get(celda.iso) ?? [];
          const esHoy = celda.iso === hoyIso;
          const esSeleccionado = celda.iso === diaSeleccionado;

          return (
            <button
              key={celda.iso}
              type="button"
              onClick={() => setDiaSeleccionado(celda.iso)}
              className={`flex h-8 flex-col items-center justify-center rounded-lg text-xs transition ${
                esSeleccionado
                  ? 'nexo-pildora-activa font-semibold text-white'
                  : esHoy
                    ? 'border border-white/25 bg-white/8 text-zinc-100'
                    : 'text-zinc-300 hover:bg-white/6'
              }`}
            >
              <span>{celda.numero}</span>
              {colores.length > 0 && (
                <div className="mt-0.5 flex gap-0.5">
                  {colores.slice(0, 3).map((col, i) => (
                    <span
                      key={i}
                      className="h-1 w-1 rounded-full"
                      style={{ backgroundColor: col }}
                    />
                  ))}
                </div>
              )}
            </button>
          );
        })}
      </div>

      <div className="space-y-1.5 border-t border-white/10 pt-2.5">
        <div className="flex items-center justify-between text-[11px] text-zinc-400">
          <span>Agenda del {diaSeleccionado}</span>
          <span>{eventosDelDia.length + fechasDelDia.length} elemento(s)</span>
        </div>

        {eventosDelDia.length === 0 && fechasDelDia.length === 0 ? (
          <p className="py-2 text-center text-xs text-zinc-500">
            Sin eventos ni entregas para este día.
          </p>
        ) : (
          <div className="max-h-36 space-y-1.5 overflow-y-auto pr-1">
            {eventosDelDia.map((ev) => (
              <div
                key={`ev-${ev.id}`}
                className="vidrio-interno flex items-center justify-between gap-2 rounded-lg px-2.5 py-1.5 text-xs"
              >
                <div className="flex min-w-0 items-center gap-2">
                  <button
                    type="button"
                    onClick={() => alAlternarEvento(ev)}
                    className={`flex h-4 w-4 shrink-0 items-center justify-center rounded border ${
                      ev.completado
                        ? 'border-emerald-400 bg-emerald-500/30 text-emerald-300'
                        : 'border-white/25 text-transparent hover:border-white/50'
                    }`}
                  >
                    <Check className="h-3 w-3" />
                  </button>
                  <span
                    className="h-2 w-2 shrink-0 rounded-full"
                    style={{ backgroundColor: ev.color || '#10b981' }}
                  />
                  <button
                    type="button"
                    onClick={() => alEditarEvento(ev)}
                    className={`truncate text-left ${
                      ev.completado ? 'text-zinc-500 line-through' : 'text-zinc-200'
                    }`}
                  >
                    {ev.titulo}
                  </button>
                </div>
                <div className="flex shrink-0 items-center gap-1.5">
                  <span className="text-[10px] text-zinc-400">
                    {ETIQUETA_CATEGORIA_EVENTO[ev.categoria]}
                  </span>
                  <button
                    type="button"
                    onClick={() => alEliminarEvento(ev.id)}
                    className="text-zinc-500 hover:text-red-400"
                    title="Eliminar evento"
                  >
                    <Trash2 className="h-3 w-3" />
                  </button>
                </div>
              </div>
            ))}

            {fechasDelDia.map((fl) => (
              <button
                key={`fl-${fl.clase}-${fl.id}`}
                type="button"
                onClick={() => alAbrirProyecto(fl.proyecto_id)}
                className="vidrio-interno vidrio-interno-interactivo flex w-full items-center justify-between gap-2 rounded-lg px-2.5 py-1.5 text-left text-xs"
              >
                <span className="truncate text-zinc-200">
                  <strong className="nexo-acento-texto font-medium">
                    {fl.clase === 'proyecto' ? 'Entrega:' : 'Nota:'}
                  </strong>{' '}
                  {fl.titulo}
                </span>
                <span className="shrink-0 text-[10px] text-zinc-400">{fl.nombre_proyecto}</span>
              </button>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
