# Nexo

Instrucciones para levantar el servidor en la VPS (Docker) y las aplicaciones de escritorio en Windows (`Nexo` y `Nexo Oficina`).

## 1. Levantar el servidor en la VPS (Docker)

Requisitos en la VPS: **Docker** y **Docker Compose**.

1. Copia la plantilla de variables de entorno:

   ```bash
   cp servidor/.env.example servidor/.env
   ```

2. Edita `servidor/.env` y configura al menos:
   - `NEXO_JWT_SECRETO`: clave aleatoria de al menos 16 caracteres.
   - `NEXO_ADMIN_CONTRASENA`: contraseña del usuario administrador inicial (`NEXO_ADMIN_USUARIO`, por defecto `admin`).
   - `NEXO_CLAVE_OFICINA` *(opcional)*: clave compartida para acceso rápido de oficina.

3. Construye y levanta el contenedor desde la raíz del repositorio:

   ```bash
   docker compose -f servidor/docker-compose.yml up -d --build
   ```

4. Verifica que el servidor responde:

   ```bash
   curl -fsS http://127.0.0.1:4810/api/salud
   ```

> Si publicas el servicio detrás de un proxy inverso HTTPS (Nginx, Caddy o Traefik), apunta al puerto `4810` y desactiva el buffering en `/api/eventos` para que las notificaciones en tiempo real (SSE) funcionen sin retrasos.

---

## 2. Levantar las aplicaciones en Windows

Requisitos: **Rust (`cargo`)**, **Visual Studio 2022 Build Tools (C++)**, **Node.js** y **Edge WebView2** (incluido en Windows 11).

1. Instala las dependencias de la interfaz (solo la primera vez):

   ```powershell
   npm.cmd --prefix interfaz install
   ```

### Opción A: Compilar ejecutables e instaladores (`.exe`)

Desde la raíz del repositorio:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\compilar-windows.ps1 -Objetivo todo
```

*(También puedes compilar por separado usando `-Objetivo dev`, `-Objetivo oficina` o `-Objetivo servidor`.)*

Instaladores generados en `target\release\bundle\nsis\`:
- `Nexo_0.1.0_x64-setup.exe` (desarrollador)
- `Nexo Oficina_0.1.0_x64-setup.exe` (oficina)

*(Opcional para oficina)*: coloca un `config-oficina.json` (usando `aplicaciones/nexo-oficina/config-oficina.example.json` como base) junto a `Nexo Oficina.exe` para dejar preconfigurada la URL de la VPS.

### Opción B: Ejecutar en modo desarrollo local

- **Servidor local** (opcional, sin Docker):

  ```powershell
  $env:NEXO_JWT_SECRETO="secreto-local-minimo-16-caracteres"
  $env:NEXO_ADMIN_CONTRASENA="admin1234"
  cargo run -p nexo-servidor
  ```

- **App desarrollador (`Nexo`)**:

  ```powershell
  cd aplicaciones\nexo-dev
  ..\..\interfaz\node_modules\.bin\tauri.cmd dev
  ```

- **App oficina (`Nexo Oficina`)**:

  ```powershell
  cd aplicaciones\nexo-oficina
  ..\..\interfaz\node_modules\.bin\tauri.cmd dev
  ```
