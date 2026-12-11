param(
    [ValidateSet('todo', 'dev', 'oficina', 'servidor')]
    [string]$Objetivo = 'todo'
)

$ErrorActionPreference = 'Stop'
$raiz = Split-Path -Parent $PSScriptRoot
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
$tauriCmd = Join-Path $raiz 'interfaz\node_modules\.bin\tauri.cmd'

if (-not (Test-Path $tauriCmd)) {
    throw "No se encontró tauri.cmd en $tauriCmd. Ejecuta: npm.cmd --prefix interfaz install"
}

$rutaLlaveLocal = Join-Path (Join-Path $env:USERPROFILE '.tauri') 'nexo.key'
if ([string]::IsNullOrWhiteSpace($env:TAURI_SIGNING_PRIVATE_KEY) -and (Test-Path $rutaLlaveLocal)) {
    $env:TAURI_SIGNING_PRIVATE_KEY = (Get-Content $rutaLlaveLocal -Raw).Trim()
    Write-Host "==> Usando llave local de firma en $rutaLlaveLocal"
}

$configSinFirma = $null
$argsTauri = @('build')
if ([string]::IsNullOrWhiteSpace($env:TAURI_SIGNING_PRIVATE_KEY)) {
    Write-Warning 'No se encontró TAURI_SIGNING_PRIVATE_KEY ni ~/.tauri/nexo.key; se compilará sin artefactos firmados de auto-actualización.'
    $configSinFirma = Join-Path $env:TEMP "nexo-sin-firma-$PID.json"
    [System.IO.File]::WriteAllText(
        $configSinFirma,
        '{"bundle":{"createUpdaterArtifacts":false}}',
        [System.Text.UTF8Encoding]::new($false)
    )
    $argsTauri = @('build', '-c', $configSinFirma)
}

Push-Location $raiz
try {
    if ($Objetivo -eq 'todo' -or $Objetivo -eq 'dev') {
        Write-Host '==> Compilando Nexo (Desarrollador)...'
        Push-Location (Join-Path $raiz 'aplicaciones\nexo-dev')
        try {
            & $tauriCmd @argsTauri
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        } finally {
            Pop-Location
        }
    }

    if ($Objetivo -eq 'todo' -or $Objetivo -eq 'oficina') {
        Write-Host '==> Compilando Nexo Oficina...'
        Push-Location (Join-Path $raiz 'aplicaciones\nexo-oficina')
        try {
            & $tauriCmd @argsTauri
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        } finally {
            Pop-Location
        }
    }

    if ($Objetivo -eq 'todo' -or $Objetivo -eq 'servidor') {
        Write-Host '==> Compilando nexo-servidor (release)...'
        cargo build --release -p nexo-servidor
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }

    Write-Host ''
    Write-Host '==> Artefactos generados en target\release:'
    $patrones = @(
        'target\release\nexo-servidor.exe',
        'target\release\nexo-dev.exe',
        'target\release\nexo-oficina.exe',
        'target\release\bundle\nsis\*.exe',
        'target\release\bundle\nsis\*.sig'
    )
    foreach ($patron in $patrones) {
        Get-Item (Join-Path $raiz $patron) -ErrorAction SilentlyContinue | ForEach-Object {
            $mb = [math]::Round($_.Length / 1MB, 2)
            Write-Host (" - {0} ({1} MB)" -f $_.FullName, $mb)
        }
    }
} finally {
    if ($configSinFirma -and (Test-Path $configSinFirma)) {
        Remove-Item $configSinFirma -Force -ErrorAction SilentlyContinue
    }
    Pop-Location
}
