//! Utilidades de formato en español, SemVer y catálogos visuales de estados.

import type {
  CategoriaEvento,
  EstadoProyecto,
  EstadoTicket,
  ParteSemver,
  PrioridadTicket,
  TipoNota,
  TipoTicket,
} from '@compartido/tipos/dominio';

export const ETIQUETA_ESTADO_PROYECTO: Record<EstadoProyecto, string> = {
  produccion: 'Producción',
  pruebas: 'En Pruebas',
  mantenimiento: 'Mantenimiento',
  finalizado: 'Finalizado',
  cancelado: 'Cancelado',
};

export const ESTILO_ESTADO_PROYECTO: Record<
  EstadoProyecto,
  { punto: string; insignia: string }
> = {
  produccion: {
    punto: 'bg-emerald-400 shadow-[0_0_8px_rgba(52,211,153,0.85)]',
    insignia: 'bg-emerald-500/15 text-emerald-300 border-emerald-400/30',
  },
  pruebas: {
    punto: 'bg-amber-400 shadow-[0_0_8px_rgba(251,191,36,0.85)]',
    insignia: 'bg-amber-500/15 text-amber-300 border-amber-400/30',
  },
  mantenimiento: {
    punto: 'bg-sky-400 shadow-[0_0_8px_rgba(56,189,248,0.85)]',
    insignia: 'bg-sky-500/15 text-sky-300 border-sky-400/30',
  },
  finalizado: {
    punto: 'bg-zinc-200 shadow-[0_0_8px_rgba(255,255,255,0.6)]',
    insignia: 'bg-zinc-200/10 text-zinc-200 border-zinc-300/30',
  },
  cancelado: {
    punto: 'bg-red-500/80',
    insignia: 'bg-red-500/15 text-red-300 border-red-400/25',
  },
};

export const ETIQUETA_TIPO_NOTA: Record<TipoNota, string> = {
  mejora: 'Mejora',
  error: 'Error',
  actualizacion: 'Actualización',
  general: 'General',
};

export const ESTILO_TIPO_NOTA: Record<TipoNota, string> = {
  mejora: 'text-emerald-300 bg-emerald-500/15 border-emerald-400/25',
  error: 'text-red-300 bg-red-500/15 border-red-400/25',
  actualizacion: 'text-amber-300 bg-amber-500/15 border-amber-400/25',
  general: 'text-zinc-300 bg-zinc-500/15 border-zinc-400/25',
};

export const ETIQUETA_CATEGORIA_EVENTO: Record<CategoriaEvento, string> = {
  prueba: 'Prueba',
  tarea: 'Tarea',
  entrega: 'Entrega',
  recordatorio: 'Recordatorio',
  otro: 'Otro',
};

export const COLOR_CATEGORIA_EVENTO: Record<CategoriaEvento, string> = {
  prueba: '#f43f5e',
  tarea: '#38bdf8',
  entrega: '#f59e0b',
  recordatorio: '#a855f7',
  otro: '#10b981',
};

export const ETIQUETA_TIPO_TICKET: Record<TipoTicket, string> = {
  error: 'Error',
  peticion: 'Petición',
  mejora: 'Mejora',
  consulta: 'Consulta',
};

export const ETIQUETA_PRIORIDAD_TICKET: Record<PrioridadTicket, string> = {
  baja: 'Baja',
  media: 'Media',
  alta: 'Alta',
  urgente: 'Urgente',
};

export const ESTILO_PRIORIDAD_TICKET: Record<PrioridadTicket, string> = {
  baja: 'bg-zinc-500/15 text-zinc-300 border-zinc-400/25',
  media: 'bg-sky-500/15 text-sky-300 border-sky-400/30',
  alta: 'bg-amber-500/15 text-amber-300 border-amber-400/30',
  urgente: 'bg-red-500/20 text-red-200 border-red-400/40',
};

export const ETIQUETA_ESTADO_TICKET: Record<EstadoTicket, string> = {
  nuevo: 'Nuevo',
  en_revision: 'En revisión',
  en_progreso: 'En progreso',
  resuelto: 'Resuelto',
  rechazado: 'Rechazado',
};

export const ESTILO_ESTADO_TICKET: Record<EstadoTicket, string> = {
  nuevo: 'bg-rose-500/20 text-rose-200 border-rose-400/40',
  en_revision: 'bg-amber-500/15 text-amber-300 border-amber-400/30',
  en_progreso: 'bg-sky-500/15 text-sky-300 border-sky-400/30',
  resuelto: 'bg-emerald-500/15 text-emerald-300 border-emerald-400/30',
  rechazado: 'bg-zinc-500/15 text-zinc-400 border-zinc-400/25',
};

export const COMMITS_CONVENCIONALES_ES = [
  { tipo: 'feat', ejemplo: 'feat(ui): agregar filtro por ámbito' },
  { tipo: 'fix', ejemplo: 'fix(tickets): corregir carga de capturas' },
  { tipo: 'docs', ejemplo: 'docs: actualizar guía de despliegue' },
  { tipo: 'style', ejemplo: 'style(vidrio): ajustar contraste de tarjetas' },
  { tipo: 'refactor', ejemplo: 'refactor(bd): simplificar consultas locales' },
  { tipo: 'perf', ejemplo: 'perf(grafo): optimizar renderizado de enlaces' },
  { tipo: 'test', ejemplo: 'test(api): validar permisos de tickets' },
  { tipo: 'chore', ejemplo: 'chore: actualizar dependencias del proyecto' },
  { tipo: 'build', ejemplo: 'build(docker): ajustar imagen multi-stage' },
  { tipo: 'ci', ejemplo: 'ci: agregar validación clippy en flujo' },
] as const;

export function incrementarSemver(actual: string, parte: ParteSemver): string {
  const coincidencia = actual.trim().match(/^v?(\d+)\.(\d+)\.(\d+)/);
  if (!coincidencia) return actual;
  let mayor = Number(coincidencia[1]);
  let menor = Number(coincidencia[2]);
  let parche = Number(coincidencia[3]);

  if (parte === 'mayor') {
    mayor += 1;
    menor = 0;
    parche = 0;
  } else if (parte === 'menor') {
    menor += 1;
    parche = 0;
  } else {
    parche += 1;
  }

  return `v${mayor}.${menor}.${parche}`;
}

export function formatearFechaCorta(fechaIso?: string | null): string {
  if (!fechaIso) return '';
  const soloFecha = fechaIso.slice(0, 10);
  const partes = soloFecha.split('-');
  if (partes.length === 3) {
    return `${partes[2]}/${partes[1]}/${partes[0]}`;
  }
  return fechaIso;
}

export function formatearFechaHora(fechaIso?: string | null): string {
  if (!fechaIso) return '';
  const fecha = new Date(fechaIso);
  if (Number.isNaN(fecha.getTime())) return fechaIso;
  return fecha.toLocaleString('es-ES', {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

export function formatearBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}
