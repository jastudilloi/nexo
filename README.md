# Nexo

Suite nativa en Rust de bajo consumo para gestión personal de proyectos de desarrollo y mesa de tickets interna de oficina.

## Arquitectura del Workspace

El repositorio está organizado como un **Cargo Workspace** modular en español dividido en tres piezas principales:

- **`compartido/` (`nexo-compartido`)**: modelos de dominio, DTOs, validaciones y errores compartidos entre el servidor y las aplicaciones de escritorio.
- **`servidor/` (`nexo-servidor`)**: servicio HTTP/SSE ligero en Rust (`Axum` + `SQLite` en modo WAL) preparado para ejecutarse mediante **Docker** (`Dockerfile` multi-stage + `docker-compose.yml`) en la VPS de la empresa. Aloja el catálogo de aplicaciones en producción, tickets de oficina, capturas adjuntas e historial de comentarios.
- **`aplicaciones/nexo-dev/` (`Nexo.exe`, Fase 2)**: aplicación nativa Windows (Tauri v2 + Edge WebView2 + efecto Acrylic) **100 % offline-first** con base de datos local (`%APPDATA%\Nexo\nexo.db`) para proyectos personales y de trabajo. Cuando hay conexión con la VPS, sincroniza selectivamente las aplicaciones publicadas en oficina, recibe tickets en tiempo real y permite crear GitHub Issues en 1 clic.
- **`aplicaciones/nexo-oficina/` (`Nexo Oficina.exe`, Fase 4)**: ejecutable Windows independiente y minimalista para equipos de oficina. Muestra únicamente las aplicaciones en producción, permite enviar tickets con capturas de pantalla y hacer seguimiento de respuestas en tiempo real.
- **`interfaz/` (Fases 3 y 4)**: frontend Vite + React + TypeScript + Tailwind CSS que genera dos paquetes completamente aislados (`dist-dev/` y `dist-oficina/`).

## Despliegue del Servidor en VPS con Docker

1. Copia la plantilla de variables de entorno en la VPS y define tus secretos reales:

   ```bash
   cp servidor/.env.example servidor/.env
   ```

   Configura obligatoriamente `NEXO_JWT_SECRETO` (mínimo 16 caracteres) y `NEXO_ADMIN_CONTRASENA`.

2. Construye y levanta el contenedor desde la raíz del repositorio:

   ```bash
   docker compose -f servidor/docker-compose.yml up -d --build
   ```

3. Verifica que el contenedor esté saludable:

   ```bash
   curl -fsS http://127.0.0.1:4810/api/salud
   ```

4. **Proxy inverso HTTPS recomendado (Nginx / Caddy / Traefik):**
   Expón el puerto interno `4810` detrás de HTTPS y asegúrate de desactivar el buffering para el stream SSE `/api/eventos` (en Nginx: `proxy_buffering off;` y `proxy_read_timeout 3600s;`).

## Convención de Commits

Este repositorio exige **Conventional Commits en español** mediante el hook `.githooks/commit-msg`.

```text
tipo(alcance): descripción breve en español
```

Tipos admitidos: `feat`, `fix`, `refactor`, `style`, `docs`, `chore`, `perf`, `test`, `build`, `ci`.

Para activar los hooks tras clonar el repositorio:

```powershell
git config core.hooksPath .githooks
```

## Estado por Fases

- [x] **Fase 0**: Entorno Rust, Cargo Workspace, hook de commits y crate `compartido`.
- [x] **Fase 1**: Servidor Rust (`nexo-servidor`) y contenedor Docker para la VPS.
- [ ] **Fase 2**: Backend nativo offline-first de `Nexo.exe`.
- [ ] **Fase 3**: Interfaz Liquid Glass compartida y módulo de desarrollador.
- [ ] **Fase 4**: Ejecutable `Nexo Oficina.exe` e interfaz de oficina.
- [ ] **Fase 5**: Empaquetado NSIS Windows, verificación extremo a extremo y guía de despliegue.
