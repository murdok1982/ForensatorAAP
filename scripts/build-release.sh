#!/bin/bash
# ==============================================================================
# ForensatorAAP - Script de build de produccion
# Compila la aplicacion, genera checksums SHA-256 y prepara artefactos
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
RELEASE_DIR="$PROJECT_DIR/release"
VERSION=$(grep -oP '"version":\s*"\K[^"]+' "$PROJECT_DIR/src-tauri/Cargo.toml" | head -1)

log_info "======================================"
log_info "ForensatorAAP - Build de Produccion"
log_info "Version: $VERSION"
log_info "======================================"

# ==============================================================================
# Limpiar build anterior
# ==============================================================================
clean() {
    log_info "Limpiando build anterior..."
    rm -rf "$RELEASE_DIR"
    mkdir -p "$RELEASE_DIR"
}

# ==============================================================================
# Build frontend
# ==============================================================================
build_frontend() {
    log_info "Compilando frontend..."
    cd "$PROJECT_DIR"
    npm ci
    npm run build
    log_info "Frontend compilado."
}

# ==============================================================================
# Build Tauri
# ==============================================================================
build_tauri() {
    log_info "Compilando Tauri..."
    cd "$PROJECT_DIR"
    npx tauri build
    log_info "Tauri compilado."
}

# ==============================================================================
# Recopilar artefactos
# ==============================================================================
collect_artifacts() {
    log_info "Recopilando artefactos..."
    cd "$PROJECT_DIR"

    BUNDLE_DIR="src-tauri/target/release/bundle"

    if [ -d "$BUNDLE_DIR" ]; then
        find "$BUNDLE_DIR" -type f \( \
            -name "*.msi" -o \
            -name "*.exe" -o \
            -name "*.dmg" -o \
            -name "*.AppImage" -o \
            -name "*.deb" -o \
            -name "*.app.tar.gz" \
        \) -exec cp {} "$RELEASE_DIR/" \;

        log_info "Artefactos recopilados en $RELEASE_DIR:"
        ls -lh "$RELEASE_DIR/"
    else
        log_error "Directorio de bundle no encontrado: $BUNDLE_DIR"
        exit 1
    fi
}

# ==============================================================================
# Generar checksums SHA-256
# ==============================================================================
generate_checksums() {
    log_info "Generando checksums SHA-256..."
    cd "$RELEASE_DIR"

    if [ "$(uname -s)" = "Darwin" ]; then
        shasum -a 256 * > "SHA256SUMS.txt" 2>/dev/null || true
    else
        sha256sum * > "SHA256SUMS.txt" 2>/dev/null || true
    fi

    if [ -f "SHA256SUMS.txt" ]; then
        log_info "Checksums generados:"
        cat "SHA256SUMS.txt"
    fi
}

# ==============================================================================
# Firmar binarios (si hay certificado)
# ==============================================================================
sign_binaries() {
    if [ -n "${SIGNING_CERT:-}" ] && [ -n "${SIGNING_KEY:-}" ]; then
        log_info "Firmando binarios..."
        cd "$RELEASE_DIR"
        for file in *.msi *.exe *.dmg *.AppImage *.deb; do
            if [ -f "$file" ]; then
                log_info "Firmando $file..."
                # Implementar firma segun el tipo de certificado
                # Ejemplo con osslsigncode para Windows:
                # osslsigncode sign -certs "$SIGNING_CERT" -key "$SIGNING_KEY" -n "ForensatorAAP" -i "https://forensator.app" -in "$file" -out "$file.signed"
                log_warn "Firma de binarios no implementada automaticamente. Configura SIGNING_CERT y SIGNING_KEY."
            fi
        done
    else
        log_warn "Variables SIGNING_CERT/SIGNING_KEY no definidas. Omitiendo firma de binarios."
    fi
}

# ==============================================================================
# Principal
# ==============================================================================
main() {
    clean
    build_frontend
    build_tauri
    collect_artifacts
    generate_checksums
    sign_binaries

    log_info "======================================"
    log_info "Build de produccion completado."
    log_info "Artefactos en: $RELEASE_DIR"
    log_info "Version: $VERSION"
    log_info "======================================"
}

main "$@"
