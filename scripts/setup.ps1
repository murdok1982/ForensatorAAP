# ==============================================================================
# ForensatorAAP - Script de configuracion inicial (Windows PowerShell)
# Instala dependencias de sistema, herramientas forenses y configura el entorno
# ==============================================================================

#Requires -RunAsAdministrator

$ErrorActionPreference = "Stop"

function Write-Info { param($msg) Write-Host "[INFO] $msg" -ForegroundColor Green }
function Write-Warn { param($msg) Write-Host "[WARN] $msg" -ForegroundColor Yellow }
function Write-Err { param($msg) Write-Host "[ERROR] $msg" -ForegroundColor Red }

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ProjectDir = Split-Path -Parent $ScriptDir

# ==============================================================================
# Verificar/instalar Chocolatey
# ==============================================================================
function Install-Chocolatey {
    if (Get-Command choco -ErrorAction SilentlyContinue) {
        Write-Info "Chocolatey ya instalado: $(choco --version)"
    } else {
        Write-Info "Instalando Chocolatey..."
        Set-ExecutionPolicy Bypass -Scope Process -Force
        [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072
        Invoke-Expression ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))
        Write-Info "Chocolatey instalado."
    }
}

# ==============================================================================
# Dependencias de sistema para Tauri (Windows)
# ==============================================================================
function Install-TauriDeps {
    Write-Info "Instalando dependencias de Tauri para Windows..."

    # Microsoft Visual Studio C++ Build Tools (necesario para Rust en Windows)
    if (-not (Test-Path "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe")) {
        Write-Info "Instalando Visual Studio Build Tools..."
        choco install visualstudio2022buildtools -y
        choco install visualstudio2022-workload-vctools -y
    } else {
        Write-Info "Visual Studio Build Tools ya instalado."
    }

    # WebView2 (viene con Windows 10/11, pero verificar)
    $webview2 = Get-ItemProperty "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BEB-E154F8FFCD6A}" -ErrorAction SilentlyContinue
    if ($webview2) {
        Write-Info "WebView2 ya instalado."
    } else {
        Write-Warn "WebView2 no encontrado. Descarga: https://developer.microsoft.com/en-us/microsoft-edge/webview2/"
    }
}

# ==============================================================================
# Rust
# ==============================================================================
function Install-Rust {
    if (Get-Command rustc -ErrorAction SilentlyContinue) {
        Write-Info "Rust ya instalado: $(rustc --version)"
        rustup update stable 2>$null
    } else {
        Write-Info "Instalando Rust..."
        $rustupUrl = "https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe"
        $rustupPath = "$env:TEMP\rustup-init.exe"
        Invoke-WebRequest -Uri $rustupUrl -OutFile $rustupPath
        & $rustupPath -y --default-toolchain stable
        $env:Path += ";$env:USERPROFILE\.cargo\bin"
        Remove-Item $rustupPath -Force
        Write-Info "Rust instalado: $(rustc --version)"
    }
}

# ==============================================================================
# Node.js
# ==============================================================================
function Install-Node {
    if (Get-Command node -ErrorAction SilentlyContinue) {
        Write-Info "Node.js ya instalado: $(node --version)"
    } else {
        Write-Info "Instalando Node.js 18..."
        choco install nodejs-lts -y --version=18.20.8
        $env:Path = [System.Environment]::GetEnvironmentVariable("Path", "Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path", "User")
        Write-Info "Node.js instalado: $(node --version)"
    }
}

# ==============================================================================
# Herramientas forenses
# ==============================================================================
function Install-ForensicTools {
    Write-Info "Instalando herramientas forenses..."

    $chocoTools = @(
        @{ Name = "sleuthkit"; Package = "sleuthkit" },
        @{ Name = "dc3dd"; Package = "dc3dd" },
        @{ Name = "affcat"; Package = "aff4" },
        @{ Name = "photorec"; Package = "photorec" },
        @{ Name = "testdisk"; Package = "testdisk" },
        @{ Name = "tshark"; Package = "wireshark" },
        @{ Name = "binwalk"; Package = "binwalk" },
        @{ Name = "adb"; Package = "adb" }
    )

    foreach ($tool in $chocoTools) {
        if (Get-Command $tool.Name -ErrorAction SilentlyContinue) {
            Write-Info "  [OK] $($tool.Name) ya instalado"
        } else {
            Write-Info "  Instalando $($tool.Package)..."
            choco install $tool.Package -y 2>$null
            if ($LASTEXITCODE -ne 0) {
                Write-Warn "  [--] $($tool.Name): no se pudo instalar automaticamente"
            }
        }
    }

    # Volatility 3
    if (-not (Get-Command vol -ErrorAction SilentlyContinue)) {
        Write-Info "Instalando Volatility 3..."
        pip install volatility3 2>$null
        if ($LASTEXITCODE -ne 0) {
            Write-Warn "Volatility 3: fallo de instalacion. Requiere Python 3.8+."
        }
    } else {
        Write-Info "Volatility 3 ya instalado"
    }

    # python-evtx
    if (-not (Get-Command evtxdump -ErrorAction SilentlyContinue)) {
        Write-Info "Instalando python-evtx..."
        pip install python-evtx 2>$null
        if ($LASTEXITCODE -ne 0) {
            Write-Warn "python-evtx: fallo de instalacion."
        }
    } else {
        Write-Info "python-evtx ya instalado"
    }

    # WinPMem (memory acquisition)
    $winpmemPath = "C:\Tools\winpmem.exe"
    if (-not (Test-Path $winpmemPath)) {
        Write-Info "Descargando WinPMem..."
        if (-not (Test-Path "C:\Tools")) {
            New-Item -ItemType Directory -Path "C:\Tools" -Force | Out-Null
        }
        try {
            Invoke-WebRequest -Uri "https://github.com/Velocidex/WinPmem/releases/latest/download/winpmem.exe" -OutFile $winpmemPath -UseBasicParsing
            Write-Info "WinPMem descargado en $winpmemPath"
        } catch {
            Write-Warn "WinPMem: no se pudo descargar. Descarga manual desde https://github.com/Velocidex/WinPmem/releases"
        }
    } else {
        Write-Info "WinPMem ya instalado"
    }

    # Verificacion final
    Write-Info "Verificacion de herramientas forenses:"
    $checkTools = @("dd", "dc3dd", "tshark", "binwalk", "adb", "vol", "photorec", "testdisk", "evtxdump")
    foreach ($t in $checkTools) {
        $found = Get-Command $t -ErrorAction SilentlyContinue
        if ($found) {
            Write-Info "  [OK] ${t}: $($found.Source)"
        } else {
            Write-Warn "  [--] ${t}: no encontrado"
        }
    }
}

# ==============================================================================
# Dependencias del proyecto
# ==============================================================================
function Install-ProjectDeps {
    Write-Info "Instalando dependencias del proyecto..."
    Set-Location $ProjectDir

    Write-Info "Instalando dependencias npm..."
    npm ci

    Write-Info "Instalando dependencias Rust..."
    Set-Location src-tauri
    cargo fetch
    Set-Location ..

    Write-Info "Dependencias del proyecto instaladas."
}

# ==============================================================================
# Estructura de directorios
# ==============================================================================
function New-Directories {
    Write-Info "Creando estructura de directorios forense..."
    Set-Location $ProjectDir

    $dirs = @(
        "evidence\inbox", "evidence\active", "evidence\archived", "evidence\quarantine",
        "reports\templates", "reports\drafts", "reports\final", "reports\output",
        "temp\imaging", "temp\extraction", "temp\analysis",
        "config", "logs", "scripts"
    )

    foreach ($dir in $dirs) {
        if (-not (Test-Path $dir)) {
            New-Item -ItemType Directory -Path $dir -Force | Out-Null
        }
    }

    Write-Info "Estructura de directorios creada."
}

# ==============================================================================
# Principal
# ==============================================================================
function Main {
    Write-Info "======================================"
    Write-Info "ForensatorAAP - Configuracion Inicial"
    Write-Info "======================================"

    New-Directories
    Install-Chocolatey
    Install-TauriDeps
    Install-Rust
    Install-Node
    Install-ForensicTools
    Install-ProjectDeps

    Write-Info "======================================"
    Write-Info "Configuracion completada."
    Write-Info "Ejecuta 'npm run tauri dev' para iniciar la aplicacion."
    Write-Info "======================================"
}

Main
