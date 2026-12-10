//! Modelos de tickets, adjuntos (capturas), comentarios y generación de GitHub Issues.

use crate::errores::{ErrorDominio, ResultadoDominio};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

/// Límite máximo de capturas adjuntas por ticket.
pub const MAX_ADJUNTOS_POR_TICKET: usize = 5;
/// Tamaño máximo permitido por captura adjunta (8 MiB).
pub const MAX_BYTES_ADJUNTO: usize = 8 * 1024 * 1024;
/// Tipos MIME aceptados para capturas de pantalla.
pub const MIMES_CAPTURA_PERMITIDOS: &[&str] = &["image/png", "image/jpeg", "image/webp"];

/// Clasificación de un ticket enviado desde la oficina.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TipoTicket {
    #[default]
    Error,
    Peticion,
    Mejora,
    Consulta,
}

impl TipoTicket {
    /// Representación textual persistida en base de datos.
    pub fn como_str(&self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Peticion => "peticion",
            Self::Mejora => "mejora",
            Self::Consulta => "consulta",
        }
    }

    /// Etiqueta legible en español.
    pub fn etiqueta_es(&self) -> &'static str {
        match self {
            Self::Error => "Error / Incidencia",
            Self::Peticion => "Petición",
            Self::Mejora => "Mejora",
            Self::Consulta => "Consulta",
        }
    }
}

impl FromStr for TipoTicket {
    type Err = ErrorDominio;

    fn from_str(valor: &str) -> Result<Self, Self::Err> {
        match valor.trim().to_ascii_lowercase().as_str() {
            "error" => Ok(Self::Error),
            "peticion" => Ok(Self::Peticion),
            "mejora" => Ok(Self::Mejora),
            "consulta" => Ok(Self::Consulta),
            otro => Err(ErrorDominio::Validacion(format!(
                "Tipo de ticket no válido: {otro}"
            ))),
        }
    }
}

/// Nivel de prioridad asignado a un ticket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PrioridadTicket {
    Baja,
    #[default]
    Media,
    Alta,
    Urgente,
}

impl PrioridadTicket {
    /// Representación textual persistida en base de datos.
    pub fn como_str(&self) -> &'static str {
        match self {
            Self::Baja => "baja",
            Self::Media => "media",
            Self::Alta => "alta",
            Self::Urgente => "urgente",
        }
    }

    /// Etiqueta legible en español.
    pub fn etiqueta_es(&self) -> &'static str {
        match self {
            Self::Baja => "Baja",
            Self::Media => "Media",
            Self::Alta => "Alta",
            Self::Urgente => "Urgente",
        }
    }
}

impl FromStr for PrioridadTicket {
    type Err = ErrorDominio;

    fn from_str(valor: &str) -> Result<Self, Self::Err> {
        match valor.trim().to_ascii_lowercase().as_str() {
            "baja" => Ok(Self::Baja),
            "media" => Ok(Self::Media),
            "alta" => Ok(Self::Alta),
            "urgente" => Ok(Self::Urgente),
            otro => Err(ErrorDominio::Validacion(format!(
                "Prioridad de ticket no válida: {otro}"
            ))),
        }
    }
}

/// Estado operativo de atención de un ticket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EstadoTicket {
    #[default]
    Nuevo,
    EnRevision,
    EnProgreso,
    Resuelto,
    Rechazado,
}

impl EstadoTicket {
    /// Representación textual persistida en base de datos.
    pub fn como_str(&self) -> &'static str {
        match self {
            Self::Nuevo => "nuevo",
            Self::EnRevision => "en_revision",
            Self::EnProgreso => "en_progreso",
            Self::Resuelto => "resuelto",
            Self::Rechazado => "rechazado",
        }
    }
}

impl FromStr for EstadoTicket {
    type Err = ErrorDominio;

    fn from_str(valor: &str) -> Result<Self, Self::Err> {
        match valor.trim().to_ascii_lowercase().as_str() {
            "nuevo" => Ok(Self::Nuevo),
            "en_revision" => Ok(Self::EnRevision),
            "en_progreso" => Ok(Self::EnProgreso),
            "resuelto" => Ok(Self::Resuelto),
            "rechazado" => Ok(Self::Rechazado),
            otro => Err(ErrorDominio::Validacion(format!(
                "Estado de ticket no válido: {otro}"
            ))),
        }
    }
}

/// Metadatos de una captura o archivo de imagen adjunto a un ticket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdjuntoTicket {
    pub id: i64,
    pub ticket_id: i64,
    pub token_acceso: String,
    pub nombre_original: String,
    pub tipo_mime: String,
    pub tamano_bytes: i64,
    pub creado_en: String,
}

/// Comentario o respuesta dentro del hilo de seguimiento de un ticket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComentarioTicket {
    pub id: i64,
    pub ticket_id: i64,
    pub autor_nombre: String,
    pub autor_rol: String,
    pub mensaje: String,
    pub creado_en: String,
}

/// Ticket principal gestionado entre la oficina y el desarrollador.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ticket {
    pub id: i64,
    pub codigo: String,
    pub app_clave_sync: String,
    pub app_nombre: String,
    pub app_version: String,
    pub repositorio_github: String,
    pub titulo: String,
    pub descripcion: String,
    pub tipo: TipoTicket,
    pub prioridad: PrioridadTicket,
    pub estado: EstadoTicket,
    pub reportado_por: String,
    pub area_oficina: String,
    pub github_issue_numero: Option<i64>,
    pub github_issue_url: Option<String>,
    pub cantidad_adjuntos: i64,
    pub creado_en: String,
    pub actualizado_en: String,
}

/// Vista completa de un ticket con sus capturas e historial de conversación.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetalleTicket {
    pub ticket: Ticket,
    pub adjuntos: Vec<AdjuntoTicket>,
    pub comentarios: Vec<ComentarioTicket>,
}

/// Datos de entrada para crear un ticket desde la aplicación de oficina.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrearTicketDto {
    pub app_clave_sync: String,
    pub titulo: String,
    pub descripcion: String,
    #[serde(default)]
    pub tipo: TipoTicket,
    #[serde(default)]
    pub prioridad: PrioridadTicket,
    pub reportado_por: String,
    #[serde(default)]
    pub area_oficina: String,
}

/// Actualización administrativa de estado, prioridad o vínculo GitHub Issue.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActualizarTicketAdminDto {
    pub estado: Option<EstadoTicket>,
    pub prioridad: Option<PrioridadTicket>,
    pub github_issue_numero: Option<i64>,
    pub github_issue_url: Option<String>,
}

/// Nuevo mensaje dentro del hilo de un ticket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrearComentarioTicketDto {
    pub mensaje: String,
}

/// Filtros soportados al consultar la bandeja de tickets.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiltrosTickets {
    pub app_clave_sync: Option<String>,
    pub estado: Option<EstadoTicket>,
    pub tipo: Option<TipoTicket>,
    pub prioridad: Option<PrioridadTicket>,
}

/// Eventos enviados por el servidor VPS a través de SSE en tiempo real.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum EventoTiempoReal {
    TicketCreado {
        ticket_id: i64,
        codigo: String,
        app_clave_sync: String,
        titulo: String,
    },
    TicketActualizado {
        ticket_id: i64,
        codigo: String,
        estado: EstadoTicket,
    },
    ComentarioCreado {
        ticket_id: i64,
        comentario_id: i64,
        autor_nombre: String,
    },
    AppsActualizadas,
}

/// Genera el código legible de ticket a partir de su identificador numérico (`TK-0001`).
pub fn formatear_codigo_ticket(id: i64) -> String {
    let positivo = id.max(0);
    format!("TK-{positivo:04}")
}

/// Valida los campos obligatorios de un ticket antes de persistirlo.
pub fn validar_crear_ticket(dto: &CrearTicketDto) -> ResultadoDominio<()> {
    if dto.app_clave_sync.trim().is_empty() {
        return Err(ErrorDominio::Validacion(
            "Debes seleccionar la aplicación en producción.".into(),
        ));
    }

    let titulo_len = dto.titulo.trim().chars().count();
    if !(3..=160).contains(&titulo_len) {
        return Err(ErrorDominio::Validacion(
            "El título del ticket debe tener entre 3 y 160 caracteres.".into(),
        ));
    }

    let desc_len = dto.descripcion.trim().chars().count();
    if !(5..=5000).contains(&desc_len) {
        return Err(ErrorDominio::Validacion(
            "La descripción del ticket debe tener entre 5 y 5000 caracteres.".into(),
        ));
    }

    if dto.reportado_por.trim().is_empty() {
        return Err(ErrorDominio::Validacion(
            "El nombre de quien reporta es obligatorio.".into(),
        ));
    }

    Ok(())
}

/// Devuelve etiquetas sugeridas para publicar el ticket como Issue en GitHub.
pub fn etiquetas_github_para_ticket(tipo: &TipoTicket, prioridad: &PrioridadTicket) -> Vec<String> {
    let etiqueta_tipo = match tipo {
        TipoTicket::Error => "bug",
        TipoTicket::Peticion | TipoTicket::Mejora => "enhancement",
        TipoTicket::Consulta => "question",
    };

    let mut etiquetas = vec![etiqueta_tipo.to_string(), "oficina".to_string()];
    if matches!(prioridad, PrioridadTicket::Alta | PrioridadTicket::Urgente) {
        etiquetas.push(format!("prioridad:{}", prioridad.como_str()));
    }
    etiquetas
}

/// Redacta el cuerpo Markdown en español del GitHub Issue asociado a un ticket.
pub fn generar_cuerpo_github_issue(
    detalle: &DetalleTicket,
    url_publica_vps: Option<&str>,
) -> String {
    let t = &detalle.ticket;
    let area = if t.area_oficina.trim().is_empty() {
        "Oficina".to_string()
    } else {
        t.area_oficina.trim().to_string()
    };

    let mut cuerpo = format!(
        "## Reporte de Oficina ({codigo})\n\n\
         - **Aplicación:** {app} (`{version}`)\n\
         - **Tipo:** {tipo}\n\
         - **Prioridad:** {prioridad}\n\
         - **Reportado por:** {reportado_por} ({area})\n\
         - **Fecha de creación:** {creado_en}\n\n\
         ### Descripción\n\n{descripcion}\n",
        codigo = t.codigo,
        app = t.app_nombre,
        version = t.app_version,
        tipo = t.tipo.etiqueta_es(),
        prioridad = t.prioridad.etiqueta_es(),
        reportado_por = t.reportado_por,
        area = area,
        creado_en = t.creado_en,
        descripcion = t.descripcion.trim(),
    );

    if !detalle.adjuntos.is_empty() {
        cuerpo.push_str("\n### Capturas adjuntas\n\n");
        if let Some(base) = url_publica_vps
            .map(|u| u.trim().trim_end_matches('/'))
            .filter(|u| !u.is_empty())
        {
            for adjunto in &detalle.adjuntos {
                cuerpo.push_str(&format!(
                    "![{nombre}]({base}/api/publico/adjuntos/{token})\n\n",
                    nombre = adjunto.nombre_original,
                    token = adjunto.token_acceso
                ));
            }
        } else {
            cuerpo.push_str(&format!(
                "Este ticket incluye **{} captura(s)** almacenada(s) en la VPS de la empresa (referencia `{}`).\n",
                detalle.adjuntos.len(),
                t.codigo
            ));
        }
    }

    cuerpo
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn formatea_codigo_y_valida_ticket() {
        assert_eq!(formatear_codigo_ticket(1), "TK-0001");
        assert_eq!(formatear_codigo_ticket(12345), "TK-12345");

        let dto = CrearTicketDto {
            app_clave_sync: "app-1".into(),
            titulo: "Error al imprimir factura".into(),
            descripcion: "Al pulsar imprimir aparece pantalla en blanco.".into(),
            tipo: TipoTicket::Error,
            prioridad: PrioridadTicket::Alta,
            reportado_por: "María López".into(),
            area_oficina: "Contabilidad".into(),
        };
        assert!(validar_crear_ticket(&dto).is_ok());

        let invalido = CrearTicketDto {
            titulo: "ab".into(),
            ..dto
        };
        assert!(validar_crear_ticket(&invalido).is_err());
    }

    #[test]
    fn genera_cuerpo_markdown_con_y_sin_url_publica() {
        let detalle = DetalleTicket {
            ticket: Ticket {
                id: 7,
                codigo: "TK-0007".into(),
                app_clave_sync: "app-erp".into(),
                app_nombre: "ERP Interno".into(),
                app_version: "v2.1.0".into(),
                repositorio_github: "empresa/erp".into(),
                titulo: "Botón de exportar no responde".into(),
                descripcion: "El botón exportar a Excel queda cargando.".into(),
                tipo: TipoTicket::Error,
                prioridad: PrioridadTicket::Urgente,
                estado: EstadoTicket::Nuevo,
                reportado_por: "Carlos".into(),
                area_oficina: "Ventas".into(),
                github_issue_numero: None,
                github_issue_url: None,
                cantidad_adjuntos: 1,
                creado_en: "2026-12-10T12:00:00Z".into(),
                actualizado_en: "2026-12-10T12:00:00Z".into(),
            },
            adjuntos: vec![AdjuntoTicket {
                id: 1,
                ticket_id: 7,
                token_acceso: "tok-123".into(),
                nombre_original: "captura.png".into(),
                tipo_mime: "image/png".into(),
                tamano_bytes: 1024,
                creado_en: "2026-12-10T12:00:00Z".into(),
            }],
            comentarios: vec![],
        };

        let con_url = generar_cuerpo_github_issue(&detalle, Some("https://nexo.empresa.com/"));
        assert!(con_url
            .contains("![captura.png](https://nexo.empresa.com/api/publico/adjuntos/tok-123)"));

        let sin_url = generar_cuerpo_github_issue(&detalle, None);
        assert!(sin_url.contains("1 captura(s)"));
        assert_eq!(
            etiquetas_github_para_ticket(&TipoTicket::Error, &PrioridadTicket::Urgente),
            vec!["bug", "oficina", "prioridad:urgente"]
        );
    }
}
