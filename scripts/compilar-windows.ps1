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

Push-Location $raiz
try {
    if ($Objetivo -eq 'todo' -or $Objetivo -eq 'dev') {
        Write-Host '==> Compilando Nexo (Desarrollador)...'
        Push-Location (Join-Path $raiz 'aplicaciones\nexo-dev')
        try {
            & $tauriCmd build
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        } finally {
            Pop-Location
        }
    }

    if ($Objetivo -eq 'todo' -or $Objetivo -eq 'oficina') {
        Write-Host '==> Compilando Nexo Oficina...'
        Push-Location (Join-Path $raiz 'aplicaciones\nexo-oficina')
        try {
            & $tauriCmd build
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
        'target\release\bundle\nsis\*.exe'
    )
    foreach ($patron in $patrones) {
        Get-Item (Join-Path $raiz $patron) -ErrorAction SilentlyContinue | ForEach-Object {
            $mb = [math]::Round($_.Length / 1MB, 2)
            Write-Host (" - {0} ({1} MB)" -f $_.FullName, $mb)
        }
    }
} finally {
    Pop-Location
}
