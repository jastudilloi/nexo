//! Tipos de dominio compartidos en español, espejados desde `compartido/` y `nexo-dev`.

export type EstadoProyecto =
  | 'pruebas'
  | 'produccion'
  | 'mantenimiento'
  | 'finalizado'
  | 'cancelado';

export type AmbitoProyecto = 'personal' | 'oficina';
export type ParteSemver = 'parche' | 'menor' | 'mayor';
export type TipoNota = 'mejora' | 'error' | 'actualizacion' | 'general';
export type CategoriaEvento = 'prueba' | 'tarea' | 'entrega' | 'recordatorio' | 'otro';
export type TipoTicket = 'error' | 'peticion' | 'mejora' | 'consulta';
export type PrioridadTicket = 'baja' | 'media' | 'alta' | 'urgente';
export type EstadoTicket = 'nuevo' | 'en_revision' | 'en_progreso' | 'resuelto' | 'rechazado';
export type RolUsuario = 'administrador' | 'oficina';
export type AgenteIa = 'gemini' | 'claude' | 'chatgpt' | 'cursor' | 'copilot' | 'personalizado';

export type IdWidgetTablero =
  | 'metricas'
  | 'pulso'
  | 'notas_antiguas'
  | 'calendario'
  | 'captura_rapida'
  | 'ultimas_releases'
  | 'repos_github'
  | 'proyectos_recientes'
  | 'tickets_oficina';

export interface WidgetTablero {
  id: IdWidgetTablero;
  visible: boolean;
}

export interface ConfigVps {
  url_servidor: string;
  habilitada: boolean;
  usuario_admin: string;
}

export interface AjustesNexo {
  idioma: string;
  acento_rgb: string;
  acento_suave_rgb: string;
  tinte_rgb: string;
  opacidad_fondo: number;
  ruta_icono_personalizado: string;
  agente_ia_por_defecto: AgenteIa;
  nombre_agente_personalizado: string;
  url_agente_personalizado: string;
  comando_ide: string;
  widgets_tablero: WidgetTablero[];
  vps: ConfigVps;
}

export interface EstadoAjustes {
  ajustes: AjustesNexo;
  tiene_icono_personalizado: boolean;
  version_icono: number;
  github_configurado: boolean;
}

export interface Proyecto {
  id: number;
  clave_sync: string;
  nombre: string;
  descripcion: string;
  version: string;
  estado: EstadoProyecto;
  ambito: AmbitoProyecto;
  publicar_en_oficina: boolean;
  url_produccion: string;
  ruta_local: string;
  repositorio_github: string;
  url_notebook_ia: string;
  agente_ia: string;
  fecha_limite: string | null;
  pendiente_sync: boolean;
  notas_pendientes: number | null;
  creado_en: string;
  actualizado_en: string;
}

export interface Nota {
  id: number;
  proyecto_id: number;
  contenido: string;
  tipo: TipoNota;
  completada: boolean;
  release_id: number | null;
  ticket_remoto_id: number | null;
  fecha_limite: string | null;
  creado_en: string;
}

export interface ProyectoConNotas extends Proyecto {
  notas: Nota[];
}

export interface CrearProyectoDto {
  nombre: string;
  descripcion?: string;
  version?: string;
  estado?: EstadoProyecto;
  ambito?: AmbitoProyecto;
  publicar_en_oficina?: boolean;
  url_produccion?: string;
  ruta_local?: string;
  repositorio_github?: string;
  url_notebook_ia?: string;
  agente_ia?: string;
  fecha_limite?: string | null;
}

export interface ActualizarProyectoDto {
  nombre?: string;
  descripcion?: string;
  version?: string;
  estado?: EstadoProyecto;
  ambito?: AmbitoProyecto;
  publicar_en_oficina?: boolean;
  url_produccion?: string;
  ruta_local?: string;
  repositorio_github?: string;
  url_notebook_ia?: string;
  agente_ia?: string;
  fecha_limite?: string | null;
}

export interface CrearNotaDto {
  contenido: string;
  tipo?: TipoNota;
  fecha_limite?: string | null;
  ticket_remoto_id?: number | null;
}

export interface ActualizarNotaDto {
  contenido?: string;
  tipo?: TipoNota;
  completada?: boolean;
  fecha_limite?: string | null;
}

export interface NotaRelease {
  id: number;
  contenido: string;
  tipo: TipoNota;
}

export interface Release {
  id: number;
  proyecto_id: number;
  version: string;
  titulo: string;
  resumen: string;
  creado_en: string;
  notas: NotaRelease[];
}

export interface CrearReleaseDto {
  version: string;
  titulo: string;
  resumen: string;
  hacer_commit: boolean;
  hacer_push: boolean;
}

export interface InfoCommit {
  hash: string;
  mensaje: string;
  autor: string;
  fecha: string;
}

export interface EstadoGit {
  es_repositorio: boolean;
  rama: string;
  tiene_remoto: boolean;
  archivos_modificados: number;
  vista_previa_archivos: string[];
}

export interface ResultadoCommitGit {
  commiteado: boolean;
  pusheado: boolean;
  hash: string | null;
  error: string | null;
}

export interface RespuestaCrearRelease extends Release {
  resultado_git: ResultadoCommitGit | null;
}

export interface EventoCalendario {
  id: number;
  titulo: string;
  fecha_evento: string;
  categoria: CategoriaEvento;
  color: string;
  notas: string;
  proyecto_id: number | null;
  nombre_proyecto: string | null;
  completado: boolean;
  creado_en: string;
}

export interface CrearEventoCalendarioDto {
  titulo: string;
  fecha_evento: string;
  categoria: CategoriaEvento;
  color?: string;
  notas?: string;
  proyecto_id?: number | null;
  completado?: boolean;
}

export interface ActualizarEventoCalendarioDto {
  titulo?: string;
  fecha_evento?: string;
  categoria?: CategoriaEvento;
  color?: string;
  notas?: string;
  proyecto_id?: number | null;
  completado?: boolean;
}

export interface ElementoFechaLimite {
  clase: 'proyecto' | 'nota';
  id: number;
  proyecto_id: number;
  nombre_proyecto: string;
  titulo: string;
  fecha_limite: string;
  meta: string;
}

export interface NotaAntigua {
  id: number;
  proyecto_id: number;
  nombre_proyecto: string;
  contenido: string;
  tipo: TipoNota;
  fecha_limite: string | null;
  creado_en: string;
  dias_antiguedad: number;
}

export interface ReleaseReciente {
  id: number;
  proyecto_id: number;
  nombre_proyecto: string;
  version: string;
  titulo: string;
  creado_en: string;
}

export interface ResumenTicketsTablero {
  nuevos: number;
  en_revision: number;
  en_progreso: number;
  total_abiertos: number;
}

export interface DatosTablero {
  estadisticas: {
    total_proyectos: number;
    por_estado: Record<string, number>;
    total_notas: number;
    notas_completadas: number;
    tasa_completado: number;
  };
  fechas_limite: ElementoFechaLimite[];
  notas_antiguas: NotaAntigua[];
  releases_recientes: ReleaseReciente[];
  proyectos_recientes: Proyecto[];
  resumen_tickets: ResumenTicketsTablero;
}

export interface NodoArchivo {
  nombre: string;
  ruta: string;
  tipo: 'carpeta' | 'archivo';
  hijos?: NodoArchivo[];
}

export interface RespuestaArbolArchivos {
  fuente: 'local' | 'github' | null;
  arbol: NodoArchivo[];
}

export interface VistaPreviaArchivo {
  ruta: string;
  tamano: number;
  demasiado_grande: boolean;
  binario: boolean;
  contenido: string;
}

export interface RepoGithub {
  nombre_completo: string;
  privado: boolean;
  rama_por_defecto: string;
}

export interface RespuestaReposGithub {
  configurado: boolean;
  repos: RepoGithub[];
}

export interface NodoGrafo {
  id: string;
  nombre: string;
  grupo: string;
}

export interface EnlaceGrafo {
  origen: string;
  destino: string;
}

export interface GrafoDependencias {
  configurado: boolean;
  nodos: NodoGrafo[];
  enlaces: EnlaceGrafo[];
}

export interface EstadoConexionVps {
  habilitada: boolean;
  conectada: boolean;
  url_servidor: string;
  usuario: string | null;
  rol: RolUsuario | null;
  mensaje: string;
}

export interface ResultadoSincronizacion {
  sincronizados: number;
  desactivados: number;
  errores: string[];
}

export interface AdjuntoTicket {
  id: number;
  ticket_id: number;
  token_acceso: string;
  nombre_original: string;
  tipo_mime: string;
  tamano_bytes: number;
  creado_en: string;
}

export interface ComentarioTicket {
  id: number;
  ticket_id: number;
  autor_nombre: string;
  autor_rol: string;
  mensaje: string;
  creado_en: string;
}

export interface Ticket {
  id: number;
  codigo: string;
  app_clave_sync: string;
  app_nombre: string;
  app_version: string;
  repositorio_github: string;
  titulo: string;
  descripcion: string;
  tipo: TipoTicket;
  prioridad: PrioridadTicket;
  estado: EstadoTicket;
  reportado_por: string;
  area_oficina: string;
  github_issue_numero: number | null;
  github_issue_url: string | null;
  cantidad_adjuntos: number;
  creado_en: string;
  actualizado_en: string;
}

export interface DetalleTicket {
  ticket: Ticket;
  adjuntos: AdjuntoTicket[];
  comentarios: ComentarioTicket[];
}

export interface RespuestaTicketsOficina {
  desde_cache: boolean;
  tickets: Ticket[];
}

export interface FiltrosTickets {
  app_clave_sync?: string;
  estado?: EstadoTicket;
  tipo?: TipoTicket;
  prioridad?: PrioridadTicket;
}

export interface ActualizarTicketAdminDto {
  estado?: EstadoTicket;
  prioridad?: PrioridadTicket;
  github_issue_numero?: number;
  github_issue_url?: string;
}

export interface UsuarioPublico {
  id: number;
  usuario: string;
  nombre_mostrar: string;
  area: string;
  rol: RolUsuario;
  activo: boolean;
  creado_en: string;
}

export interface CrearUsuarioOficinaDto {
  usuario: string;
  nombre_mostrar: string;
  area: string;
  contrasena: string;
}

export interface ActualizarUsuarioOficinaDto {
  nombre_mostrar?: string;
  area?: string;
  activo?: boolean;
  nueva_contrasena?: string;
}

export interface AppProduccion {
  clave_sync: string;
  nombre: string;
  descripcion: string;
  version: string;
  url_produccion: string;
  repositorio_github: string;
  activa: boolean;
  tickets_abiertos: number;
  actualizado_en: string;
}

export type EventoTiempoReal =
  | { tipo: 'ticket_creado'; ticket_id: number; codigo: string; app_clave_sync: string; titulo: string }
  | { tipo: 'ticket_actualizado'; ticket_id: number; codigo: string; estado: EstadoTicket }
  | { tipo: 'comentario_creado'; ticket_id: number; comentario_id: number; autor_nombre: string }
  | { tipo: 'apps_actualizadas' };

export interface InfoActualizacion {
  disponible: boolean;
  version_actual: string;
  version_nueva: string | null;
  notas: string | null;
  fecha_publicacion: string | null;
}

export interface ProgresoActualizacion {
  fase: string;
  descargados: number;
  total: number | null;
  porcentaje: number | null;
}
