# Nexo

Suite nativa en Rust de bajo consumo para **gestión personal de proyectos de desarrollo** y **mesa de tickets interna de oficina**, pensada para correr en Windows de forma ligera y sincronizarse con un servidor Docker en tu VPS.

---

## Arquitectura del Workspace

El repositorio está organizado como un **Cargo Workspace** modular en español con tres aplicaciones principales y dos módulos compartidos:

| Componente | Carpeta / Crate | Descripción |
| :--- | :--- | :--- |
| **Nexo (Desarrollador)** | `aplicaciones/nexo-dev` (`Nexo.exe`) | Aplicación de escritorio Windows (Tauri v2 + WebView2 + efecto Acrylic), **100 % offline-first** con SQLite local (`%APPDATA%\Nexo\nexo.db`). |
| **Nexo Oficina** | `aplicaciones/nexo-oficina` (`Nexo Oficina.exe`) | Ejecutable Windows independiente y liviano para el personal de oficina, conectado únicamente a la VPS. |
| **Servidor VPS** | `servidor/` (`nexo-servidor`) | Servicio HTTP/SSE en Rust (`Axum` + `SQLite` en modo WAL) listo para Docker (~12 MB de RAM). |
| **Núcleo compartido** | `compartido/` (`nexo-compartido`) | Modelos de dominio, validaciones, generador Markdown para GitHub Issues y tipos de auto-actualización. |
| **Interfaz gráfica** | `interfaz/` | Frontend Vite + React 19 + TypeScript + Tailwind CSS v4 que genera dos paquetes aislados (`dist-dev/` y `dist-oficina/`). |

### Privacidad y separación offline-first

- Tus proyectos personales, rutas en disco, notas privadas, commits locales, agenda y repositorios privados viven **exclusivamente en tu PC** (`%APPDATA%\Nexo\nexo.db`).
- Solo se publican en la VPS los metadatos de los proyectos en los que actives **`Publicar en el catálogo de Oficina`** y cuyo estado sea **`Producción`**.
- Tu `GITHUB_TOKEN` se guarda únicamente en tu PC local; nunca se envía a la VPS ni se incluye en `Nexo Oficina.exe`.

---

## Funcionalidades y Capacidades

### 1. `Nexo` (Aplicación del Desarrollador)

- **Tablero de inicio Bento personalizable:**
  - 9 widgets configurables (orden y visibilidad persistentes): *Reloj y Progreso Global*, *Pulso y Próximas Entregas*, *Tickets de Oficina*, *Radar de Pendientes (>= 7 días)*, *Calendario y Agenda*, *Captura Rápida*, *Últimas Actualizaciones (Releases)*, *Repositorios GitHub* y *Continuar donde quedaste*.
  - Agenda integrada para crear, editar, filtrar y completar eventos o entregables.
- **Espacio de trabajo en 3 columnas:**
  - **Proyectos:** gestión de estado (`Idea`, `Desarrollo`, `Producción`, `Archivado`), URL de producción, carpeta local vinculada, repositorio GitHub y publicación selectiva al catálogo de oficina.
  - **Notas tipadas:** clasificación (`Pendiente`, `Decisión`, `Idea`, `Bloqueo`, `Contexto`) con fechas límite e integración al tablero.
  - **Explorador de archivos y vista previa:** navegación segura dentro del proyecto local o vía árbol de GitHub con resaltado de sintaxis (`highlight.js`) y protección frente a archivos binarios/grandes o rutas fuera del proyecto.
  - **Grafo interactivo de dependencias:** análisis estático automático del proyecto (`Cargo.toml`, `package.json`, `pyproject.toml`, etc.) e inspección visual.
  - **Historial Git y Releases documentadas:** consulta de commits recientes y estado local del repositorio, más creación de releases documentadas con opción de commit automático en Conventional Commits en español.
  - **Panel de Agente IA:** acceso configurable por proyecto o global (por ejemplo Claude, ChatGPT, Gemini, NotebookLM u otro enlace personalizado) y apertura directa en tu IDE preferido.
- **Bandeja de Tickets de Oficina y GitHub Issues:**
  - Recepción en tiempo real mediante **Server-Sent Events (SSE)** con notificaciones nativas de Windows y caché offline cuando no hay conexión con la VPS.
  - Visor de capturas adjuntas a pantalla completa, cambio de estado/prioridad, hilo de comentarios, conversión a nota del proyecto y creación de **GitHub Issue en 1 clic** (vincular e incrustar información del ticket en el repositorio asociado).
  - Gestión de cuentas individuales del equipo de oficina (alta, área, estado activo y cambio de contraseña).
- **Productividad y estética Windows 11:**
  - Efecto translúcido **Liquid Glass / Acrylic** personalizable (color de tinte, opacidad, presets de tema e ícono personalizado).
  - Paleta rápida (`Ctrl + K`), guía de atajos (`?`), instancia única y **auto-actualización nativa firmada**.

### 2. `Nexo Oficina` (Portal para el Equipo de Oficina)

- **Ejecutable aislado y seguro:** no contiene código administrativo ni acceso a tus proyectos privados o tokens de GitHub.
- **Conexión y acceso flexible:** soporte para **cuentas individuales** creadas desde `Nexo` o **acceso rápido con clave compartida** (`NEXO_CLAVE_OFICINA`), más soporte para archivo `config-oficina.json` junto al ejecutable para preconfigurar la URL del servidor.
- **Catálogo de aplicaciones en producción:** listado limpio de las herramientas habilitadas con versión actual, descripción, enlace directo de acceso y contador de tickets abiertos.
- **Mesa de tickets con capturas:** creación de peticiones, reportes de errores o mejoras asociando la aplicación correspondiente y adjuntando capturas mediante **`Ctrl + V`**, arrastrar y soltar o selector de archivos.
- **Seguimiento en vivo:** notificaciones en tiempo real vía SSE ante cambios de estado y nuevos comentarios de respuesta, más **auto-actualización nativa firmada**.

### 3. `nexo-servidor` (Backend VPS en Docker)

- **Consumo mínimo:** binario Rust (`Axum` + `SQLite` WAL) con huella en reposo de ~12 MB de RAM y límite sugerido de 128 MB en Docker.
- **Seguridad por roles:** autenticación JWT separada para administrador (`Nexo`) y usuarios de oficina (`Nexo Oficina`).
- **Adjuntos con privacidad configurable:** capturas protegidas detrás de JWT (`NEXO_ADJUNTOS_PUBLICOS=false`) o accesibles por token UUID para incrustar enlaces en GitHub Issues (`NEXO_ADJUNTOS_PUBLICOS=true`).
- **Canal de eventos SSE (`/api/eventos`):** sincronización instantánea entre escritorio, servidor y equipos de oficina.

---

## Actualizaciones Automáticas desde GitHub

Al hacer `push` a `main` (cuando cambie código) o publicar una etiqueta `v*` (o lanzarlo manualmente en **Actions**), el flujo [publicar-actualizacion.yml](.github/workflows/publicar-actualizacion.yml):

1. Compila y firma criptográficamente (Minisign) ambos instaladores NSIS en `windows-latest`.
2. Publica un **GitHub Release** como `latest` adjuntando los instaladores y los manifiestos independientes `actualizacion-dev.json` y `actualizacion-oficina.json`.
3. Publica la imagen Docker actualizada del servidor en `ghcr.io/jastudilloi/nexo-servidor:latest`.

Tanto `Nexo.exe` como `Nexo Oficina.exe` comprueban actualizaciones al iniciar (y manualmente desde el botón de versión en la barra superior), descargan el paquete verificado con su clave pública embebida e instalan la nueva versión automáticamente en modo pasivo.

### Configuración única en GitHub (para activar el auto-actualizador)

1. Cambia el repositorio a **Público** en GitHub (`Settings -> General -> Danger Zone`) para que las aplicaciones puedan descargar los manifiestos sin requerir tokens en cada PC.
2. Copia tu llave privada generada en `%USERPROFILE%\.tauri\nexo.key` y agrégala como secreto del repositorio con el nombre `TAURI_SIGNING_PRIVATE_KEY` en **Settings -> Secrets and variables -> Actions**. *(Si protegiste la llave con contraseña, agrega también `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.)*
3. *(Opcional en la VPS)* Si quieres que el contenedor del servidor también se actualice automáticamente cada 5 minutos al publicarse una nueva imagen en GHCR, levanta Compose con el perfil `auto-actualizar`:

   ```bash
   docker compose -f servidor/docker-compose.yml --profile auto-actualizar up -d
   ```

---

## Cómo Levantar el Proyecto

### 1. Servidor en la VPS (Docker)

Requisitos en la VPS: **Docker** y **Docker Compose**.

1. Copia la plantilla de variables de entorno:

   ```bash
   cp servidor/.env.example servidor/.env
   ```

2. Edita `servidor/.env` y configura al menos:
   - `NEXO_JWT_SECRETO`: clave aleatoria de al menos 16 caracteres.
   - `NEXO_ADMIN_CONTRASENA`: contraseña del usuario administrador inicial (`NEXO_ADMIN_USUARIO`, por defecto `admin`).
   - `NEXO_CLAVE_OFICINA` *(opcional)*: clave compartida para acceso rápido de oficina.
   - `NEXO_ADJUNTOS_PUBLICOS`: `false` para mantener capturas detrás de JWT, o `true` para generar enlaces directos en GitHub Issues.

3. Levanta el contenedor desde la raíz del repositorio:

   - **Usando la imagen precompilada de GHCR:**
     ```bash
     docker compose -f servidor/docker-compose.yml up -d
     ```
   - **O compilando localmente desde el código fuente:**
     ```bash
     docker compose -f servidor/docker-compose.yml up -d --build
     ```

4. Verifica que el servidor responde:

   ```bash
   curl -fsS http://127.0.0.1:4810/api/salud
   ```

> **Proxy inverso HTTPS (Nginx / Caddy / Traefik):** expón el puerto interno `4810` detrás de HTTPS y desactiva el buffering en `/api/eventos` para que los eventos SSE lleguen al instante (en Nginx: `proxy_buffering off;` y `proxy_read_timeout 3600s;`).  
> **Respaldo:** el volumen Docker `nexo_datos` (`/datos`) almacena `nexo_vps.db` y la carpeta `adjuntos/`.

### 2. Aplicaciones de Escritorio en Windows

Requisitos: **Rust (`rustup` / `cargo`)** estable, **Visual Studio 2022 Build Tools (C++ / MSVC)**, **Node.js** y **Edge WebView2** (incluido en Windows 11).

1. Instala las dependencias del frontend una sola vez:

   ```powershell
   npm.cmd --prefix interfaz install
   ```

#### Opción A: Compilar ejecutables e instaladores (`.exe`)

```powershell
powershell -ExecutionPolicy Bypass -File scripts\compilar-windows.ps1 -Objetivo todo
```

*(También puedes compilar por separado usando `-Objetivo dev`, `-Objetivo oficina` o `-Objetivo servidor`. Si existe `%USERPROFILE%\.tauri\nexo.key` o `TAURI_SIGNING_PRIVATE_KEY`, el script firma los artefactos automáticamente.)*

Artefactos generados en `target\release\`:
- Instalador desarrollador: `target\release\bundle\nsis\Nexo_0.1.0_x64-setup.exe`
- Instalador oficina (por usuario, sin exigir administrador): `target\release\bundle\nsis\Nexo Oficina_0.1.0_x64-setup.exe`
- Binarios directos: `nexo-dev.exe`, `nexo-oficina.exe`, `nexo-servidor.exe`

*(Opcional para distribución en oficina)*: coloca un `config-oficina.json` junto a `Nexo Oficina.exe` (tomando `aplicaciones/nexo-oficina/config-oficina.example.json` como base) para dejar prellenada la URL de la VPS.

#### Opción B: Modo desarrollo local

- **Servidor local:**
  ```powershell
  $env:NEXO_JWT_SECRETO="secreto-local-minimo-16-caracteres"
  $env:NEXO_ADMIN_CONTRASENA="admin1234"
  cargo run -p nexo-servidor
  ```
- **Nexo (Desarrollador):**
  ```powershell
  cd aplicaciones\nexo-dev
  ..\..\interfaz\node_modules\.bin\tauri.cmd dev
  ```
- **Nexo Oficina:**
  ```powershell
  cd aplicaciones\nexo-oficina
  ..\..\interfaz\node_modules\.bin\tauri.cmd dev
  ```

---

## Atajos de Teclado (`Nexo`) y Datos Locales

| Atajo | Acción |
| :---: | :--- |
| `Ctrl + K` | Abrir paleta rápida de proyectos y acciones |
| `N` | Enfocar nueva nota en el proyecto activo |
| `F` | Alternar entre Notas y Archivos |
| `T` | Ir a la bandeja de Tickets de Oficina |
| `?` | Abrir guía de atajos y Conventional Commits en español |
| `Esc` | Cerrar modal o visor de capturas |

- **Datos locales de `Nexo`:** `%APPDATA%\Nexo\` (`nexo.db`, `ajustes.json`, ícono personalizado).
- **Datos locales de `Nexo Oficina`:** `%APPDATA%\NexoOficina\` (`config.json`).
- **Convención de commits:** activa el hook local tras clonar con `git config core.hooksPath .githooks`.

---

## Créditos y Agradecimientos

**Nexo** toma como base conceptual, funcional y estética a **[CIMA](https://github.com/Jota216/CIMA)** (*Centro de Mando Personal de Proyectos*), creado originalmente por **[Jota216](https://github.com/Jota216)** y distribuido bajo la **Licencia MIT** (`Copyright (c) 2026 Jota216`).

A partir de las ideas y flujos de trabajo de **CIMA**, este proyecto fue reescrito de forma nativa en **Rust + Tauri v2** para minimizar el consumo de recursos en Windows y ampliado con un servidor ligero en Docker (`nexo-servidor`) y una aplicación independiente para equipos de oficina (`Nexo Oficina`) con gestión de tickets, capturas y vinculación a GitHub Issues.
