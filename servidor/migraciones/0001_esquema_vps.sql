CREATE TABLE IF NOT EXISTS usuarios (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    usuario TEXT NOT NULL UNIQUE,
    nombre_mostrar TEXT NOT NULL,
    area TEXT NOT NULL DEFAULT '',
    rol TEXT NOT NULL CHECK (rol IN ('administrador', 'oficina')),
    hash_contrasena TEXT NOT NULL,
    activo INTEGER NOT NULL DEFAULT 1,
    creado_en TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS apps_produccion (
    clave_sync TEXT PRIMARY KEY,
    nombre TEXT NOT NULL,
    descripcion TEXT NOT NULL DEFAULT '',
    version TEXT NOT NULL DEFAULT 'v0.1.0',
    url_produccion TEXT NOT NULL DEFAULT '',
    repositorio_github TEXT NOT NULL DEFAULT '',
    activa INTEGER NOT NULL DEFAULT 1,
    actualizado_en TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tickets (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    codigo TEXT NOT NULL UNIQUE,
    app_clave_sync TEXT NOT NULL,
    titulo TEXT NOT NULL,
    descripcion TEXT NOT NULL,
    tipo TEXT NOT NULL DEFAULT 'error'
        CHECK (tipo IN ('error', 'peticion', 'mejora', 'consulta')),
    prioridad TEXT NOT NULL DEFAULT 'media'
        CHECK (prioridad IN ('baja', 'media', 'alta', 'urgente')),
    estado TEXT NOT NULL DEFAULT 'nuevo'
        CHECK (estado IN ('nuevo', 'en_revision', 'en_progreso', 'resuelto', 'rechazado')),
    reportado_por TEXT NOT NULL,
    area_oficina TEXT NOT NULL DEFAULT '',
    usuario_id INTEGER NULL,
    github_issue_numero INTEGER NULL,
    github_issue_url TEXT NULL,
    creado_en TEXT NOT NULL,
    actualizado_en TEXT NOT NULL,
    FOREIGN KEY (app_clave_sync) REFERENCES apps_produccion(clave_sync) ON DELETE RESTRICT,
    FOREIGN KEY (usuario_id) REFERENCES usuarios(id) ON DELETE SET NULL
);

CREATE TABLE IF NOT EXISTS ticket_adjuntos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    ticket_id INTEGER NOT NULL,
    token_acceso TEXT NOT NULL UNIQUE,
    nombre_original TEXT NOT NULL,
    ruta_relativa TEXT NOT NULL,
    tipo_mime TEXT NOT NULL,
    tamano_bytes INTEGER NOT NULL,
    creado_en TEXT NOT NULL,
    FOREIGN KEY (ticket_id) REFERENCES tickets(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS ticket_comentarios (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    ticket_id INTEGER NOT NULL,
    autor_nombre TEXT NOT NULL,
    autor_rol TEXT NOT NULL CHECK (autor_rol IN ('administrador', 'oficina')),
    mensaje TEXT NOT NULL,
    creado_en TEXT NOT NULL,
    FOREIGN KEY (ticket_id) REFERENCES tickets(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_tickets_app ON tickets(app_clave_sync);
CREATE INDEX IF NOT EXISTS idx_tickets_estado ON tickets(estado);
CREATE INDEX IF NOT EXISTS idx_tickets_creado ON tickets(creado_en DESC);
CREATE INDEX IF NOT EXISTS idx_adjuntos_ticket ON ticket_adjuntos(ticket_id);
CREATE INDEX IF NOT EXISTS idx_comentarios_ticket ON ticket_comentarios(ticket_id);
