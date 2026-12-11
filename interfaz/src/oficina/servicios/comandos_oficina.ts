//! Cliente tipado de comandos Tauri exclusivos de `Nexo Oficina.exe`.

import { invocarTauri } from '@compartido/api/puente_tauri';
import type {
  AppProduccion,
  ComentarioTicket,
  DetalleTicket,
  FiltrosTickets,
  PrioridadTicket,
  Ticket,
  TipoTicket,
  UsuarioPublico,
} from '@compartido/tipos/dominio';

export interface ConfigOficina {
  url_servidor: string;
  ultimo_usuario: string;
  ultimo_nombre: string;
  ultima_area: string;
}

export interface EstadoSesionOficina {
  autenticada: boolean;
  url_servidor: string;
  usuario: UsuarioPublico | null;
}

export interface CapturaSubidaDto {
  nombre: string;
  tipo_mime: string;
  datos_base64: string;
}

export interface CrearTicketOficinaDto {
  app_clave_sync: string;
  titulo: string;
  descripcion: string;
  tipo: TipoTicket;
  prioridad: PrioridadTicket;
  reportado_por: string;
  area_oficina: string;
}

export const comandosOficina = {
  obtenerConfig: () => invocarTauri<ConfigOficina>('obtener_config_oficina'),
  guardarUrlVps: (urlServidor: string) =>
    invocarTauri<ConfigOficina>('guardar_url_vps_oficina', { urlServidor }),
  probarServidor: (urlServidor: string) =>
    invocarTauri<void>('probar_servidor_oficina', { urlServidor }),
  estadoSesion: () => invocarTauri<EstadoSesionOficina>('estado_sesion_oficina'),
  iniciarSesionCuenta: (urlServidor: string, usuario: string, contrasena: string) =>
    invocarTauri<EstadoSesionOficina>('iniciar_sesion_cuenta_oficina', {
      urlServidor,
      usuario,
      contrasena,
    }),
  iniciarAccesoRapido: (
    urlServidor: string,
    claveOficina: string,
    nombreMostrar: string,
    area: string
  ) =>
    invocarTauri<EstadoSesionOficina>('iniciar_acceso_rapido_oficina', {
      urlServidor,
      claveOficina,
      nombreMostrar,
      area,
    }),
  cerrarSesion: () => invocarTauri<EstadoSesionOficina>('cerrar_sesion_oficina'),

  listarAppsProduccion: () => invocarTauri<AppProduccion[]>('listar_apps_produccion'),

  listarTickets: (filtros?: FiltrosTickets) =>
    invocarTauri<Ticket[]>('listar_tickets_oficina', { filtros: filtros ?? null }),
  obtenerDetalleTicket: (ticketId: number) =>
    invocarTauri<DetalleTicket>('obtener_detalle_ticket_oficina', { ticketId }),
  crearTicket: (dto: CrearTicketOficinaDto, capturas: CapturaSubidaDto[]) =>
    invocarTauri<DetalleTicket>('crear_ticket_oficina', { dto, capturas }),
  comentarTicket: (ticketId: number, mensaje: string) =>
    invocarTauri<ComentarioTicket>('comentar_ticket_oficina', { ticketId, mensaje }),
  obtenerCapturaDataUrl: (adjuntoId: number) =>
    invocarTauri<string>('obtener_captura_oficina_data_url', { adjuntoId }),
};
