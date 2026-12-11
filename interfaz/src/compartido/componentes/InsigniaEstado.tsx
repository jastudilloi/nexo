import type {
  EstadoProyecto,
  EstadoTicket,
  PrioridadTicket,
  TipoNota,
  TipoTicket,
} from '@compartido/tipos/dominio';
import {
  ESTILO_ESTADO_PROYECTO,
  ESTILO_ESTADO_TICKET,
  ESTILO_PRIORIDAD_TICKET,
  ESTILO_TIPO_NOTA,
  ETIQUETA_ESTADO_PROYECTO,
  ETIQUETA_ESTADO_TICKET,
  ETIQUETA_PRIORIDAD_TICKET,
  ETIQUETA_TIPO_NOTA,
  ETIQUETA_TIPO_TICKET,
} from '@compartido/utilidades/formatos';

export function InsigniaEstadoProyecto({ estado }: { estado: EstadoProyecto }) {
  const estilo = ESTILO_ESTADO_PROYECTO[estado];
  return (
    <span
      className={`inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-[11px] font-medium ${estilo.insignia}`}
    >
      <span className={`h-1.5 w-1.5 rounded-full ${estilo.punto}`} />
      {ETIQUETA_ESTADO_PROYECTO[estado]}
    </span>
  );
}

export function InsigniaTipoNota({ tipo }: { tipo: TipoNota }) {
  return (
    <span
      className={`inline-flex items-center rounded-md border px-2 py-0.5 text-[11px] font-medium ${ESTILO_TIPO_NOTA[tipo]}`}
    >
      {ETIQUETA_TIPO_NOTA[tipo]}
    </span>
  );
}

export function InsigniaEstadoTicket({ estado }: { estado: EstadoTicket }) {
  return (
    <span
      className={`inline-flex items-center rounded-full border px-2.5 py-0.5 text-[11px] font-medium ${ESTILO_ESTADO_TICKET[estado]}`}
    >
      {ETIQUETA_ESTADO_TICKET[estado]}
    </span>
  );
}

export function InsigniaPrioridadTicket({ prioridad }: { prioridad: PrioridadTicket }) {
  return (
    <span
      className={`inline-flex items-center rounded-md border px-2 py-0.5 text-[11px] font-medium ${ESTILO_PRIORIDAD_TICKET[prioridad]}`}
    >
      {ETIQUETA_PRIORIDAD_TICKET[prioridad]}
    </span>
  );
}

export function InsigniaTipoTicket({ tipo }: { tipo: TipoTicket }) {
  return (
    <span className="vidrio-pildora inline-flex items-center rounded-md px-2 py-0.5 text-[11px] font-medium text-zinc-300">
      {ETIQUETA_TIPO_TICKET[tipo]}
    </span>
  );
}
