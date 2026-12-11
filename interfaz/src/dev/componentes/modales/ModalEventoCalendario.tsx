import { ModalVidrio } from '@compartido/componentes/ModalVidrio';
import type {
  CategoriaEvento,
  CrearEventoCalendarioDto,
  EventoCalendario,
  Proyecto,
} from '@compartido/tipos/dominio';
import {
  COLOR_CATEGORIA_EVENTO,
  ETIQUETA_CATEGORIA_EVENTO,
} from '@compartido/utilidades/formatos';
import { useEffect, useState, type FormEvent } from 'react';

interface PropsModalEvento {
  abierto: boolean;
  eventoInicial: EventoCalendario | null;
  fechaPorDefecto?: string;
  proyectos: Proyecto[];
  alCerrar: () => void;
  alGuardar: (dto: CrearEventoCalendarioDto, idEditar?: number) => Promise<void>;
}

const CATEGORIAS: CategoriaEvento[] = ['prueba', 'tarea', 'entrega', 'recordatorio', 'otro'];

export function ModalEventoCalendario({
  abierto,
  eventoInicial,
  fechaPorDefecto,
  proyectos,
  alCerrar,
  alGuardar,
}: PropsModalEvento) {
  const [titulo, setTitulo] = useState('');
  const [fechaEvento, setFechaEvento] = useState('');
  const [categoria, setCategoria] = useState<CategoriaEvento>('tarea');
  const [color, setColor] = useState('#38bdf8');
  const [proyectoId, setProyectoId] = useState<string>('');
  const [notas, setNotas] = useState('');
  const [guardando, setGuardando] = useState(false);

  useEffect(() => {
    if (!abierto) return;
    if (eventoInicial) {
      setTitulo(eventoInicial.titulo);
      setFechaEvento(eventoInicial.fecha_evento);
      setCategoria(eventoInicial.categoria);
      setColor(eventoInicial.color || COLOR_CATEGORIA_EVENTO[eventoInicial.categoria]);
      setProyectoId(eventoInicial.proyecto_id ? String(eventoInicial.proyecto_id) : '');
      setNotas(eventoInicial.notas);
    } else {
      setTitulo('');
      setFechaEvento(fechaPorDefecto || new Date().toISOString().slice(0, 10));
      setCategoria('tarea');
      setColor(COLOR_CATEGORIA_EVENTO.tarea);
      setProyectoId('');
      setNotas('');
    }
  }, [abierto, eventoInicial, fechaPorDefecto]);

  async function manejarSubmit(ev: FormEvent) {
    ev.preventDefault();
    if (!titulo.trim() || !fechaEvento.trim() || guardando) return;
    setGuardando(true);
    try {
      await alGuardar(
        {
          titulo: titulo.trim(),
          fecha_evento: fechaEvento.trim(),
          categoria,
          color,
          notas: notas.trim(),
          proyecto_id: proyectoId ? Number(proyectoId) : null,
          completado: eventoInicial?.completado ?? false,
        },
        eventoInicial?.id
      );
      alCerrar();
    } finally {
      setGuardando(false);
    }
  }

  return (
    <ModalVidrio
      abierto={abierto}
      titulo={eventoInicial ? 'Editar evento de agenda' : 'Nuevo evento de agenda'}
      anchoMaximo="max-w-lg"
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
            form="form-evento-calendario"
            disabled={guardando || !titulo.trim()}
            className="nexo-btn-primario rounded-xl px-4 py-2 text-xs font-medium"
          >
            {guardando ? 'Guardando...' : eventoInicial ? 'Guardar cambios' : 'Crear evento'}
          </button>
        </>
      }
    >
      <form id="form-evento-calendario" onSubmit={manejarSubmit} className="space-y-3.5">
        <div>
          <label className="mb-1 block text-xs text-zinc-300">Título *</label>
          <input
            required
            value={titulo}
            onChange={(ev) => setTitulo(ev.target.value)}
            placeholder="Ej. Subir v1.2 a producción"
            className="vidrio-entrada w-full rounded-xl px-3 py-2 text-sm"
          />
        </div>

        <div className="grid grid-cols-2 gap-3">
          <div>
            <label className="mb-1 block text-xs text-zinc-300">Fecha *</label>
            <input
              type="date"
              required
              value={fechaEvento}
              onChange={(ev) => setFechaEvento(ev.target.value)}
              className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
            />
          </div>
          <div>
            <label className="mb-1 block text-xs text-zinc-300">Categoría</label>
            <select
              value={categoria}
              onChange={(ev) => {
                const cat = ev.target.value as CategoriaEvento;
                setCategoria(cat);
                setColor(COLOR_CATEGORIA_EVENTO[cat]);
              }}
              className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
            >
              {CATEGORIAS.map((c) => (
                <option key={c} value={c}>
                  {ETIQUETA_CATEGORIA_EVENTO[c]}
                </option>
              ))}
            </select>
          </div>
        </div>

        <div className="grid grid-cols-2 gap-3">
          <div>
            <label className="mb-1 block text-xs text-zinc-300">Proyecto vinculado</label>
            <select
              value={proyectoId}
              onChange={(ev) => setProyectoId(ev.target.value)}
              className="vidrio-entrada w-full rounded-xl px-3 py-2 text-xs"
            >
              <option value="">Sin proyecto</option>
              {proyectos.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.nombre}
                </option>
              ))}
            </select>
          </div>
          <div>
            <label className="mb-1 block text-xs text-zinc-300">Color indicador</label>
            <div className="flex items-center gap-2">
              <input
                type="color"
                value={color}
                onChange={(ev) => setColor(ev.target.value)}
                className="h-9 w-12 cursor-pointer rounded-lg border border-white/15 bg-transparent"
              />
              <span className="font-mono text-xs text-zinc-400">{color}</span>
            </div>
          </div>
        </div>

        <div>
          <label className="mb-1 block text-xs text-zinc-300">Notas adicionales</label>
          <textarea
            rows={3}
            value={notas}
            onChange={(ev) => setNotas(ev.target.value)}
            placeholder="Detalles, checklist o recordatorio..."
            className="vidrio-entrada w-full resize-none rounded-xl px-3 py-2 text-xs"
          />
        </div>
      </form>
    </ModalVidrio>
  );
}
