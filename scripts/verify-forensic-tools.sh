#!/bin/bash
# ==============================================================================
# ForensatorAAP - Verificacion de herramientas forenses instaladas
# Comprueba que todas las herramientas necesarias estan disponibles
# ==============================================================================

set -euo pipefail

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

TOOLS=(
    "mmls:SleuthKit"
    "dc3dd:dc3dd"
    "affcat:AFF4"
    "photorec:PhotoRec"
    "testdisk:TestDisk"
    "tshark:tshark"
    "binwalk:binwalk"
    "adb:ADB"
    "idevice_id:libimobiledevice"
    "vol:Volatility3"
    "hivexregedit:hivex"
    "evtxdump:python-evtx"
)

echo "Verificando herramientas forenses..."
echo "===================================="

MISSING=0
OPTIONAL=0

for tool_info in "${TOOLS[@]}"; do
    IFS=':' read -r tool name <<< "$tool_info"
    if command -v "$tool" &>/dev/null; then
        VERSION=$(command -v "$tool")
        echo -e "  ${GREEN}[OK]${NC} $name ($tool) -> $VERSION"
    else
        echo -e "  ${RED}[--]${NC} $name ($tool) - NO INSTALADO"
        MISSING=$((MISSING + 1))
    fi
done

echo "===================================="
TOTAL=${#TOOLS[@]}
INSTALLED=$((TOTAL - MISSING))

echo -e "Instaladas: ${GREEN}${INSTALLED}${NC}/${TOTAL}"

if [ $MISSING -eq 0 ]; then
    echo -e "${GREEN}Todas las herramientas forenses estan instaladas${NC}"
    exit 0
else
    echo -e "${RED}Faltan ${MISSING} herramienta(s). Ejecuta scripts/setup.sh${NC}"
    echo ""
    echo "Herramientas faltantes opcionales (no bloqueantes):"
    echo "  - libimobiledevice: solo necesaria para forense iOS"
    echo "  - hivex: solo necesaria para analisis de Registry Windows"
    echo "  - evtxdump: solo necesario para Event Logs Windows"
    exit 1
fi
