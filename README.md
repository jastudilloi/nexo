# Nexo

Suite nativa en Rust de bajo consumo para gestión personal de proyectos de desarrollo y mesa de tickets interna de oficina.

## Arquitectura General

El repositorio está organizado como un **Cargo Workspace** modular en español dividido en tres componentes independientes:

1. **`servidor/` (`nexo-servidor`)**: servicio HTTP/SSE ligero en Rust (`Axum` + `SQLite` en modo WAL) preparado para ejecutarse mediante **Docker** en la VPS de la empresa. Aloja únicamente el catálogo de aplicaciones en producción, los tickets de oficina, capturas adjuntas e hilos de comentarios.
2. **`aplicaciones/nexo-dev/` (`Nexo.exe`)**: aplicación nativa Windows (Tauri v2 + Edge WebView2 + efecto Acrylic) **100 % offline-first** con base de datos local (`%APPDATA%\Nexo\nexo.db`) para tus proyectos personales y de trabajo. Cuando te conectas a la VPS, sincroniza selectivamente solo las aplicaciones publicadas en oficina, recibe tickets con notificaciones nativas en tiempo real y permite crear **GitHub Issues en 1 clic**.
3. **`aplicaciones/nexo-oficina/` (`Nexo Oficina.exe`)**: ejecutable Windows independiente y minimalista para equipos de oficina. No contiene código ni credenciales administrativas; se conecta a la VPS para mostrar las aplicaciones en producción, permitir crear tickets con capturas (`Ctrl+V`, arrastrar o archivo) y hacer seguimiento de respuestas en tiempo real.

Además:
- **`compartido/` (`nexo-compartido`)**: modelos de dominio, validaciones, generador de Markdown para GitHub Issues y errores compartidos.
- **`interfaz/`**: frontend Vite + React 19 + TypeScript + Tailwind CSS v4 que genera dos paquetes completamente aislados (`dist-dev/` y `dist-oficina/`).

## Privacidad Offline-First

- Tus **proyectos personales**, rutas locales, notas privadas, historial de commits y repositorios privados permanecen **exclusivamente en tu PC** (`%APPDATA%\Nexo\nexo.db`).
- Solo se envían a la VPS los metadatos públicos de los proyectos en los que actives **`Publicar en el catálogo de Oficina`** y cuyo estado sea **`Producción`**.
- Tu `GITHUB_TOKEN` se guarda únicamente en tu PC local; nunca se envía a la VPS ni a los equipos de oficina.

---

## Despliegue del Servidor en VPS con Docker

1. Copia la plantilla de entorno en la VPS y define tus secretos:

   ```bash
   cp servidor/.env.example servidor/.env
   ```

   Variables clave en `servidor/.env`:
   - `NEXO_JWT_SECRETO`: clave aleatoria de al menos 16 caracteres.
   - `NEXO_ADMIN_USUARIO` / `NEXO_ADMIN_CONTRASENA`: usuario administrador inicial.
   - `NEXO_CLAVE_OFICINA`: clave compartida opcional para acceso rápido de oficina (déjala vacía si prefieres crear cuentas individuales desde `Nexo.exe`).
   - `NEXO_ADJUNTOS_PUBLICOS`: déjalo en `false` para mantener las capturas privadas detrás de JWT; cámbialo a `true` solo si quieres que `Nexo.exe` incruste enlaces directos a imágenes al crear GitHub Issues.

2. Construye y levanta el contenedor desde la raíz del repositorio:

   ```bash
   docker compose -f servidor/docker-compose.yml up -d --build
   ```

3. Verifica el estado del servicio:

   ```bash
   curl -fsS http://127.0.0.1:4810/api/salud
   ```

4. **Proxy inverso HTTPS recomendado (Nginx / Caddy / Traefik):**
   Expón el puerto interno `4810` detrás de HTTPS y desactiva el buffering en `/api/eventos` para que las notificaciones SSE lleguen al instante (en Nginx: `proxy_buffering off;` y `proxy_read_timeout 3600s;`).

5. **Respaldo de datos:**
   El volumen Docker `nexo_datos` (`/datos`) contiene `nexo_vps.db` y la carpeta `adjuntos/`.

---

## Compilación Nativa en Windows

### Requisitos
- **Rust (`rustup` / `cargo`)** estable + **Visual Studio 2022 Build Tools (C++ / MSVC)**
- **Node.js** y **Edge WebView2** (incluido en Windows 11)

### Generar ejecutables e instaladores NSIS

Instala las dependencias del frontend una sola vez:

```powershell
npm.cmd --prefix interfaz install
```

Compila todo (`Nexo`, `Nexo Oficina` y `nexo-servidor`) con el script incluido:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\compilar-windows.ps1 -Objetivo todo
```

También puedes compilar un objetivo específico (`-Objetivo dev`, `-Objetivo oficina` o `-Objetivo servidor`).

Artefactos generados en `target\release\`:
- Instalador desarrollador: `target\release\bundle\nsis\Nexo_0.1.0_x64-setup.exe`
- Instalador oficina (instalación por usuario, sin exigir administrador): `target\release\bundle\nsis\Nexo Oficina_0.1.0_x64-setup.exe`
- Binarios directos: `nexo-dev.exe`, `nexo-oficina.exe`, `nexo-servidor.exe`

### Distribución rápida para equipos de oficina

Puedes colocar un archivo `config-oficina.json` junto a `Nexo Oficina.exe` (usando [config-oficina.example.json](aplicaciones/nexo-oficina/config-oficina.example.json) como base) para que el campo de URL del servidor VPS venga prellenado automáticamente en cada PC de la oficina.

---

## Atajos de Teclado (`Nexo.exe`)

| Atajo | Acción |
| :---: | :--- |
| `Ctrl + K` | Abrir paleta rápida de proyectos y acciones |
| `N` | Enfocar nueva nota en el proyecto activo |
| `F` | Alternar entre Notas y Archivos |
| `T` | Ir a la bandeja de Tickets de Oficina |
| `?` | Abrir guía de atajos y Conventional Commits en español |
| `Esc` | Cerrar modal o visor de capturas |

## Ubicación de Datos Locales

- **Nexo (Desarrollador)**: `%APPDATA%\Nexo\` (`nexo.db`, `ajustes.json`, ícono personalizado).
- **Nexo Oficina**: `%APPDATA%\NexoOficina\` (`config.json`).

## Convención de Commits

Este repositorio valida **Conventional Commits en español** mediante `.githooks/commit-msg`:

```text
tipo(alcance): descripción breve en español
```

Para activar el hook tras clonar:

```powershell
git config core.hooksPath .githooks
```

## Estado por Fases

- [x] **Fase 0**: Entorno Rust, Cargo Workspace, hook de commits y crate `compartido`.
- [x] **Fase 1**: Servidor Rust (`nexo-servidor`) y contenedor Docker para la VPS.
- [x] **Fase 2**: Backend nativo offline-first de `Nexo.exe`.
- [x] **Fase 3**: Interfaz Liquid Glass compartida y módulo de desarrollador.
- [x] **Fase 4**: Ejecutable `Nexo Oficina.exe` e interfaz de oficina.
- [x] **Fase 5**: Empaquetado NSIS Windows, verificación extremo a extremo y guía de despliegue.
