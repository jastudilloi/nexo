CREATE TABLE IF NOT EXISTS proyectos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    clave_sync TEXT NOT NULL UNIQUE,
    nombre TEXT NOT NULL,
    descripcion TEXT NOT NULL DEFAULT '',
    version TEXT NOT NULL DEFAULT 'v0.1.0',
    estado TEXT NOT NULL DEFAULT 'pruebas'
        CHECK (estado IN ('pruebas', 'produccion', 'mantenimiento', 'finalizado', 'cancelado')),
    ambito TEXT NOT NULL DEFAULT 'personal'
        CHECK (ambito IN ('personal', 'oficina')),
    publicar_en_oficina INTEGER NOT NULL DEFAULT 0,
    url_produccion TEXT NOT NULL DEFAULT '',
    ruta_local TEXT NOT NULL DEFAULT '',
    repositorio_github TEXT NOT NULL DEFAULT '',
    url_notebook_ia TEXT NOT NULL DEFAULT '',
    agente_ia TEXT NOT NULL DEFAULT '',
    fecha_limite TEXT NULL,
    pendiente_sync INTEGER NOT NULL DEFAULT 0,
    creado_en TEXT NOT NULL,
    actualizado_en TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS notas (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proyecto_id INTEGER NOT NULL,
    contenido TEXT NOT NULL,
    tipo TEXT NOT NULL DEFAULT 'general'
        CHECK (tipo IN ('mejora', 'error', 'actualizacion', 'general')),
    completada INTEGER NOT NULL DEFAULT 0,
    release_id INTEGER NULL,
    ticket_remoto_id INTEGER NULL,
    fecha_limite TEXT NULL,
    creado_en TEXT NOT NULL,
    FOREIGN KEY (proyecto_id) REFERENCES proyectos(id) ON DELETE CASCADE,
    FOREIGN KEY (release_id) REFERENCES releases(id) ON DELETE SET NULL
);

CREATE TABLE IF NOT EXISTS releases (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proyecto_id INTEGER NOT NULL,
    version TEXT NOT NULL,
    titulo TEXT NOT NULL DEFAULT '',
    resumen TEXT NOT NULL DEFAULT '',
    creado_en TEXT NOT NULL,
    FOREIGN KEY (proyecto_id) REFERENCES proyectos(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS eventos_calendario (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    titulo TEXT NOT NULL,
    fecha_evento TEXT NOT NULL,
    categoria TEXT NOT NULL DEFAULT 'otro'
        CHECK (categoria IN ('prueba', 'tarea', 'entrega', 'recordatorio', 'otro')),
    color TEXT NOT NULL DEFAULT '',
    notas TEXT NOT NULL DEFAULT '',
    proyecto_id INTEGER NULL,
    completado INTEGER NOT NULL DEFAULT 0,
    creado_en TEXT NOT NULL,
    FOREIGN KEY (proyecto_id) REFERENCES proyectos(id) ON DELETE SET NULL
);

CREATE TABLE IF NOT EXISTS ajustes (
    clave TEXT PRIMARY KEY,
    valor TEXT NOT NULL,
    actualizado_en TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS cache_tickets (
    id INTEGER PRIMARY KEY,
    codigo TEXT NOT NULL,
    app_clave_sync TEXT NOT NULL,
    titulo TEXT NOT NULL,
    descripcion TEXT NOT NULL,
    tipo TEXT NOT NULL,
    prioridad TEXT NOT NULL,
    estado TEXT NOT NULL,
    reportado_por TEXT NOT NULL,
    area_oficina TEXT NOT NULL DEFAULT '',
    github_issue_numero INTEGER NULL,
    github_issue_url TEXT NULL,
    datos_json TEXT NOT NULL DEFAULT '{}',
    creado_en TEXT NOT NULL,
    actualizado_en TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_proyectos_estado ON proyectos(estado);
CREATE INDEX IF NOT EXISTS idx_proyectos_sync ON proyectos(clave_sync);
CREATE INDEX IF NOT EXISTS idx_notas_proyecto ON notas(proyecto_id);
CREATE INDEX IF NOT EXISTS idx_notas_release ON notas(release_id);
CREATE INDEX IF NOT EXISTS idx_releases_proyecto ON releases(proyecto_id);
CREATE INDEX IF NOT EXISTS idx_cache_tickets_app ON cache_tickets(app_clave_sync);
CREATE INDEX IF NOT EXISTS idx_cache_tickets_estado ON cache_tickets(estado);
