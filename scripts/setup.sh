#!/bin/bash
# ==============================================================================
# ForensatorAAP - Script de configuracion inicial (Linux/macOS)
# Instala dependencias de sistema, herramientas forenses y configura el entorno
# ==============================================================================

set -euo pipefail

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

log_info() { echo -e "${GREEN}[INFO]${NC} $1"; }
log_warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
log_error() { echo -e "${RED}[ERROR]${NC} $1"; }

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

# Detectar sistema operativo
detect_os() {
    case "$(uname -s)" in
        Linux*)  echo "linux";;
        Darwin*) echo "macos";;
        *)       echo "unknown";;
    esac
}

OS=$(detect_os)
log_info "Sistema operativo detectado: $OS"

# ==============================================================================
# Dependencias de sistema para Tauri
# ==============================================================================
install_tauri_deps_linux() {
    log_info "Instalando dependencias de Tauri para Linux..."
    if command -v apt-get &>/dev/null; then
        sudo apt-get update
        sudo apt-get install -y \
            build-essential \
            curl \
            wget \
            file \
            libssl-dev \
            libgtk-3-dev \
            libayatana-appindicator3-dev \
            librsvg2-dev \
            libwebkit2gtk-4.1-dev \
            libjavascriptcoregtk-4.1-dev \
            libsoup-3.0-dev \
            libjavascriptcoregtk-4.0-dev \
            libsoup-2.4-dev \
            patchelf \
            pkg-config
    elif command -v dnf &>/dev/null; then
        sudo dnf install -y \
            gcc gcc-c++ make \
            curl wget file \
            openssl-devel \
            gtk3-devel \
            libappindicator-gtk3-devel \
            librsvg2-devel \
            webkit2gtk4.1-devel \
            patchelf
    elif command -v pacman &>/dev/null; then
        sudo pacman -S --noconfirm \
            base-devel \
            curl wget file \
            openssl \
            gtk3 \
            libappindicator-gtk3 \
            librsvg \
            webkit2gtk-4.1 \
            patchelf
    else
        log_error "Gestor de paquetes no soportado. Instala las dependencias manualmente."
        exit 1
    fi
}

install_tauri_deps_macos() {
    log_info "Instalando dependencias de Tauri para macOS..."
    if ! command -v brew &>/dev/null; then
        log_error "Homebrew no esta instalado. Instala: https://brew.sh"
        exit 1
    fi
    brew install cmake pkg-config
}

# ==============================================================================
# Rust
# ==============================================================================
install_rust() {
    if command -v rustc &>/dev/null; then
        log_info "Rust ya instalado: $(rustc --version)"
        rustup update stable 2>/dev/null || true
    else
        log_info "Instalando Rust..."
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
        source "$HOME/.cargo/env"
        log_info "Rust instalado: $(rustc --version)"
    fi
}

# ==============================================================================
# Node.js
# ==============================================================================
install_node() {
    if command -v node &>/dev/null; then
        log_info "Node.js ya instalado: $(node --version)"
    else
        log_info "Instalando Node.js 18..."
        if command -v nvm &>/dev/null; then
            nvm install 18
            nvm use 18
        else
            curl -fsSL https://deb.nodesource.com/setup_18.x | sudo -E bash - 2>/dev/null || true
            if command -v apt-get &>/dev/null; then
                sudo apt-get install -y nodejs
            elif command -v brew &>/dev/null; then
                brew install node@18
            fi
        fi
        log_info "Node.js instalado: $(node --version)"
    fi
}

# ==============================================================================
# Herramientas forenses
# ==============================================================================
install_forensic_tools() {
    log_info "Instalando herramientas forenses..."

    if [ "$OS" = "linux" ]; then
        # SleuthKit
        if ! command -v mmls &>/dev/null; then
            log_info "Instalando SleuthKit..."
            sudo apt-get install -y sleuthkit sleuthkit-java 2>/dev/null || log_warn "SleuthKit: fallo de instalacion"
        else
            log_info "SleuthKit ya instalado"
        fi

        # dc3dd
        if ! command -v dc3dd &>/dev/null; then
            log_info "Instalando dc3dd..."
            sudo apt-get install -y dc3dd 2>/dev/null || log_warn "dc3dd: fallo de instalacion"
        else
            log_info "dc3dd ya instalado"
        fi

        # AFF4
        if ! command -v affcat &>/dev/null; then
            log_info "Instalando AFF4 tools..."
            sudo apt-get install -y afflib-tools ewf-tools 2>/dev/null || log_warn "AFF4: fallo de instalacion"
        else
            log_info "AFF4 tools ya instaladas"
        fi

        # PhotoRec/TestDisk
        if ! command -v photorec &>/dev/null; then
            log_info "Instalando PhotoRec/TestDisk..."
            sudo apt-get install -y testdisk 2>/dev/null || log_warn "PhotoRec/TestDisk: fallo de instalacion"
        else
            log_info "PhotoRec/TestDisk ya instalados"
        fi

        # tshark
        if ! command -v tshark &>/dev/null; then
            log_info "Instalando tshark..."
            sudo apt-get install -y tshark wireshark-common 2>/dev/null || log_warn "tshark: fallo de instalacion"
        else
            log_info "tshark ya instalado"
        fi

        # binwalk
        if ! command -v binwalk &>/dev/null; then
            log_info "Instalando binwalk..."
            sudo apt-get install -y binwalk 2>/dev/null || log_warn "binwalk: fallo de instalacion"
        else
            log_info "binwalk ya instalado"
        fi

        # ADB
        if ! command -v adb &>/dev/null; then
            log_info "Instalando ADB..."
            sudo apt-get install -y adb android-tools-adb 2>/dev/null || log_warn "ADB: fallo de instalacion"
        else
            log_info "ADB ya instalado"
        fi

        # libimobiledevice
        if ! command -v idevice_id &>/dev/null; then
            log_info "Instalando libimobiledevice..."
            sudo apt-get install -y libimobiledevice6 ifuse 2>/dev/null || log_warn "libimobiledevice: fallo de instalacion"
        else
            log_info "libimobiledevice ya instalado"
        fi

        # hivex (Registry)
        if ! command -v hivexregedit &>/dev/null; then
            log_info "Instalando hivex..."
            sudo apt-get install -y hivex 2>/dev/null || log_warn "hivex: fallo de instalacion"
        else
            log_info "hivex ya instalado"
        fi

        # Volatility 3
        if ! command -v vol &>/dev/null; then
            log_info "Instalando Volatility 3..."
            if command -v pip3 &>/dev/null; then
                pip3 install volatility3 2>/dev/null || log_warn "Volatility 3 requiere Python 3.8+. Instala manualmente."
            else
                log_warn "pip3 no encontrado. Instala Volatility 3 manualmente."
            fi
        else
            log_info "Volatility 3 ya instalado"
        fi

        # evtxdump (python-evtx)
        if ! command -v evtxdump &>/dev/null; then
            log_info "Instalando python-evtx..."
            if command -v pip3 &>/dev/null; then
                pip3 install python-evtx 2>/dev/null || log_warn "python-evtx: fallo de instalacion"
            else
                log_warn "pip3 no encontrado. Instala python-evtx manualmente."
            fi
        else
            log_info "python-evtx ya instalado"
        fi

    elif [ "$OS" = "macos" ]; then
        # SleuthKit
        if ! command -v mmls &>/dev/null; then
            log_info "Instalando SleuthKit..."
            brew install sleuthkit 2>/dev/null || log_warn "SleuthKit: fallo de instalacion"
        fi

        # dc3dd
        if ! command -v dc3dd &>/dev/null; then
            log_info "Instalando dc3dd..."
            brew install dc3dd 2>/dev/null || log_warn "dc3dd: fallo de instalacion"
        fi

        # AFF4
        if ! command -v affcat &>/dev/null; then
            log_info "Instalando AFF4 tools..."
            brew install afflib 2>/dev/null || log_warn "AFF4: fallo de instalacion"
        fi

        # PhotoRec/TestDisk
        if ! command -v photorec &>/dev/null; then
            log_info "Instalando PhotoRec/TestDisk..."
            brew install testdisk 2>/dev/null || log_warn "PhotoRec/TestDisk: fallo de instalacion"
        fi

        # tshark
        if ! command -v tshark &>/dev/null; then
            log_info "Instalando tshark..."
            brew install wireshark 2>/dev/null || log_warn "tshark: fallo de instalacion"
        fi

        # binwalk
        if ! command -v binwalk &>/dev/null; then
            log_info "Instalando binwalk..."
            brew install binwalk 2>/dev/null || log_warn "binwalk: fallo de instalacion"
        fi

        # ADB
        if ! command -v adb &>/dev/null; then
            log_info "Instalando ADB..."
            brew install android-platform-tools 2>/dev/null || log_warn "ADB: fallo de instalacion"
        fi

        # libimobiledevice
        if ! command -v idevice_id &>/dev/null; then
            log_info "Instalando libimobiledevice..."
            brew install libimobiledevice 2>/dev/null || log_warn "libimobiledevice: fallo de instalacion"
        fi

        # hivex
        if ! command -v hivexregedit &>/dev/null; then
            log_info "Instalando hivex..."
            brew install hivex 2>/dev/null || log_warn "hivex: no disponible en brew. Instala manualmente."
        fi

        # Volatility 3
        if ! command -v vol &>/dev/null; then
            log_info "Instalando Volatility 3..."
            pip3 install volatility3 2>/dev/null || log_warn "Volatility 3: fallo de instalacion"
        fi

        # evtxdump
        if ! command -v evtxdump &>/dev/null; then
            log_info "Instalando python-evtx..."
            pip3 install python-evtx 2>/dev/null || log_warn "python-evtx: fallo de instalacion"
        fi
    fi

    log_info "Verificacion de herramientas forenses:"
    for tool in mmls dc3dd affcat photorec tshark binwalk adb idevice_id vol hivexregedit evtxdump; do
        if command -v "$tool" &>/dev/null; then
            log_info "  [OK] $tool: $(command -v "$tool")"
        else
            log_warn "  [--] $tool: no encontrado"
        fi
    done
}

# ==============================================================================
# Dependencias del proyecto
# ==============================================================================
install_project_deps() {
    log_info "Instalando dependencias del proyecto..."
    cd "$PROJECT_DIR"

    # Frontend
    log_info "Instalando dependencias npm..."
    npm ci

    # Backend
    log_info "Instalando dependencias Rust..."
    cd src-tauri
    cargo fetch
    cd ..

    log_info "Dependencias del proyecto instaladas."
}

# ==============================================================================
# Estructura de directorios
# ==============================================================================
create_directories() {
    log_info "Creando estructura de directorios forense..."
    cd "$PROJECT_DIR"

    mkdir -p evidence/{inbox,active,archived,quarantine}
    mkdir -p reports/{templates,drafts,final,output}
    mkdir -p temp/{imaging,extraction,analysis}
    mkdir -p config
    mkdir -p logs
    mkdir -p scripts

    log_info "Estructura de directorios creada."
}

# ==============================================================================
# Principal
# ==============================================================================
main() {
    log_info "======================================"
    log_info "ForensatorAAP - Configuracion Inicial"
    log_info "======================================"

    create_directories

    case "$OS" in
        linux)
            install_tauri_deps_linux
            ;;
        macos)
            install_tauri_deps_macos
            ;;
        *)
            log_error "Sistema operativo no soportado: $OS"
            exit 1
            ;;
    esac

    install_rust
    install_node
    install_forensic_tools
    install_project_deps

    log_info "======================================"
    log_info "Configuracion completada."
    log_info "Ejecuta 'npm run tauri dev' para iniciar la aplicacion."
    log_info "======================================"
}

main "$@"
