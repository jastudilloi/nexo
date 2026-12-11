//! Cliente tipado de todos los comandos Tauri expuestos por `aplicaciones/nexo-dev`.

import { invocarTauri } from '@compartido/api/puente_tauri';
import type {
  ActualizarEventoCalendarioDto,
  ActualizarNotaDto,
  ActualizarProyectoDto,
  ActualizarTicketAdminDto,
  ActualizarUsuarioOficinaDto,
  AgenteIa,
  ComentarioTicket,
  ConfigVps,
  CrearEventoCalendarioDto,
  CrearNotaDto,
  CrearProyectoDto,
  CrearReleaseDto,
  CrearUsuarioOficinaDto,
  DatosTablero,
  DetalleTicket,
  EstadoAjustes,
  EstadoConexionVps,
  EstadoGit,
  EventoCalendario,
  FiltrosTickets,
  GrafoDependencias,
  InfoCommit,
  Nota,
  Proyecto,
  ProyectoConNotas,
  Release,
  RespuestaArbolArchivos,
  RespuestaCrearRelease,
  RespuestaReposGithub,
  RespuestaTicketsOficina,
  ResultadoSincronizacion,
  Ticket,
  UsuarioPublico,
  VistaPreviaArchivo,
  WidgetTablero,
} from '@compartido/tipos/dominio';

export interface ActualizarAjustesPayload {
  idioma?: string;
  acento_rgb?: string;
  acento_suave_rgb?: string;
  tinte_rgb?: string;
  opacidad_fondo?: number;
  ruta_icono_personalizado?: string;
  agente_ia_por_defecto?: AgenteIa;
  nombre_agente_personalizado?: string;
  url_agente_personalizado?: string;
  comando_ide?: string;
  widgets_tablero?: WidgetTablero[];
  vps?: ConfigVps;
}

export const comandosDev = {
  // Proyectos
  listarProyectos: () => invocarTauri<Proyecto[]>('listar_proyectos'),
  obtenerProyecto: (id: number) => invocarTauri<ProyectoConNotas>('obtener_proyecto', { id }),
  crearProyecto: (dto: CrearProyectoDto) => invocarTauri<Proyecto>('crear_proyecto', { dto }),
  actualizarProyecto: (id: number, dto: ActualizarProyectoDto) =>
    invocarTauri<Proyecto>('actualizar_proyecto', { id, dto }),
  eliminarProyecto: (id: number) => invocarTauri<void>('eliminar_proyecto', { id }),

  // Notas
  crearNota: (proyectoId: number, dto: CrearNotaDto) =>
    invocarTauri<Nota>('crear_nota', { proyectoId, dto }),
  actualizarNota: (id: number, dto: ActualizarNotaDto) =>
    invocarTauri<Nota>('actualizar_nota', { id, dto }),
  eliminarNota: (id: number) => invocarTauri<void>('eliminar_nota', { id }),

  // Archivos, GitHub y Lanzador
  obtenerArbolArchivos: (proyectoId: number, fuente: 'auto' | 'local' | 'github' = 'auto') =>
    invocarTauri<RespuestaArbolArchivos>('obtener_arbol_archivos', { proyectoId, fuente }),
  leerArchivoProyecto: (proyectoId: number, rutaRelativa: string, fuente: 'local' | 'github') =>
    invocarTauri<VistaPreviaArchivo>('leer_archivo_proyecto', {
      proyectoId,
      rutaRelativa,
      fuente,
    }),
  listarReposGithub: () => invocarTauri<RespuestaReposGithub>('listar_repos_github'),
  abrirProyectoLocal: (proyectoId: number, destino: 'ide' | 'carpeta') =>
    invocarTauri<void>('abrir_proyecto_local', { proyectoId, destino }),

  // Grafo
  construirGrafoDependencias: (proyectoId: number) =>
    invocarTauri<GrafoDependencias>('construir_grafo_dependencias', { proyectoId }),

  // Git y Releases
  obtenerCommitsProyecto: (proyectoId: number) =>
    invocarTauri<{ fuente: string | null; commits: InfoCommit[] }>('obtener_commits_proyecto', {
      proyectoId,
    }),
  obtenerEstadoGit: (proyectoId: number) =>
    invocarTauri<EstadoGit>('obtener_estado_git', { proyectoId }),
  listarReleases: (proyectoId: number) =>
    invocarTauri<Release[]>('listar_releases', { proyectoId }),
  crearRelease: (proyectoId: number, dto: CrearReleaseDto) =>
    invocarTauri<RespuestaCrearRelease>('crear_release', { proyectoId, dto }),

  // Tablero y Calendario
  obtenerTablero: () => invocarTauri<DatosTablero>('obtener_tablero'),
  listarEventosCalendario: () => invocarTauri<EventoCalendario[]>('listar_eventos_calendario'),
  crearEventoCalendario: (dto: CrearEventoCalendarioDto) =>
    invocarTauri<EventoCalendario>('crear_evento_calendario', { dto }),
  actualizarEventoCalendario: (id: number, dto: ActualizarEventoCalendarioDto) =>
    invocarTauri<EventoCalendario>('actualizar_evento_calendario', { id, dto }),
  eliminarEventoCalendario: (id: number) =>
    invocarTauri<void>('eliminar_evento_calendario', { id }),

  // Ajustes y Credenciales Locales
  obtenerAjustes: () => invocarTauri<EstadoAjustes>('obtener_ajustes'),
  actualizarAjustes: (dto: ActualizarAjustesPayload) =>
    invocarTauri<EstadoAjustes>('actualizar_ajustes', { dto }),
  guardarIconoPersonalizado: (nombreArchivo: string, dataUrl: string) =>
    invocarTauri<EstadoAjustes>('guardar_icono_personalizado', { nombreArchivo, dataUrl }),
  obtenerIconoPersonalizadoDataUrl: () =>
    invocarTauri<string | null>('obtener_icono_personalizado_data_url'),
  restablecerAjustes: () => invocarTauri<EstadoAjustes>('restablecer_ajustes'),
  guardarTokenGithub: (token: string) => invocarTauri<boolean>('guardar_token_github', { token }),
  guardarUrlPublicaVps: (url: string) => invocarTauri<string>('guardar_url_publica_vps', { url }),

  // VPS y Tickets de Oficina
  estadoConexionVps: () => invocarTauri<EstadoConexionVps>('estado_conexion_vps'),
  probarConexionVps: (urlServidor: string) =>
    invocarTauri<void>('probar_conexion_vps', { urlServidor }),
  iniciarSesionVps: (urlServidor: string, usuario: string, contrasena: string) =>
    invocarTauri<EstadoConexionVps>('iniciar_sesion_vps', {
      urlServidor,
      usuario,
      contrasena,
    }),
  cerrarSesionVps: () => invocarTauri<EstadoConexionVps>('cerrar_sesion_vps'),
  sincronizarAppsVps: () => invocarTauri<ResultadoSincronizacion>('sincronizar_apps_vps'),
  listarTicketsOficina: (filtros?: FiltrosTickets) =>
    invocarTauri<RespuestaTicketsOficina>('listar_tickets_oficina', { filtros: filtros ?? null }),
  obtenerDetalleTicketOficina: (ticketId: number) =>
    invocarTauri<DetalleTicket>('obtener_detalle_ticket_oficina', { ticketId }),
  obtenerCapturaTicketDataUrl: (adjuntoId: number) =>
    invocarTauri<string>('obtener_captura_ticket_data_url', { adjuntoId }),
  actualizarTicketOficina: (ticketId: number, dto: ActualizarTicketAdminDto) =>
    invocarTauri<Ticket>('actualizar_ticket_oficina', { ticketId, dto }),
  comentarTicketOficina: (ticketId: number, mensaje: string) =>
    invocarTauri<ComentarioTicket>('comentar_ticket_oficina', { ticketId, mensaje }),
  convertirTicketANota: (ticketId: number, proyectoId?: number) =>
    invocarTauri<Nota>('convertir_ticket_a_nota', { ticketId, proyectoId: proyectoId ?? null }),
  publicarTicketGithubIssue: (
    ticketId: number,
    proyectoId?: number,
    tituloPersonalizado?: string
  ) =>
    invocarTauri<Ticket>('publicar_ticket_github_issue', {
      ticketId,
      proyectoId: proyectoId ?? null,
      tituloPersonalizado: tituloPersonalizado ?? null,
    }),
  listarUsuariosOficina: () => invocarTauri<UsuarioPublico[]>('listar_usuarios_oficina'),
  crearUsuarioOficina: (dto: CrearUsuarioOficinaDto) =>
    invocarTauri<UsuarioPublico>('crear_usuario_oficina', { dto }),
  actualizarUsuarioOficina: (usuarioId: number, dto: ActualizarUsuarioOficinaDto) =>
    invocarTauri<UsuarioPublico>('actualizar_usuario_oficina', { usuarioId, dto }),
};
