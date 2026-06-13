import { create } from "zustand";
import type { AppSettings } from "@/lib/types";

const STORAGE_KEY = "forensator_settings";

const configuracionInicial: AppSettings = {
  perfil: {
    nombreCompleto: "",
    numeroPlaca: "",
    agencia: "",
  },
  seguridad: {
    algoritmoHash: "SHA-256 + MD5",
    cifradoBD: "AES-256-GCM",
    autobloqueoMinutos: 15,
  },
  herramientas: {
    dd: "/usr/bin/dd",
    volatility: "/usr/local/bin/vol",
    adb: "/usr/bin/adb",
    binwalk: "/usr/bin/binwalk",
    tshark: "/usr/bin/tshark",
  },
  almacenamiento: {
    directorioCasos: "/forensics/cases",
    directorioImagenes: "/forensics/images",
    directorioInformes: "/forensics/reports",
    directorioTemporal: "/forensics/tmp",
  },
};

function cargarDesdeStorage(): AppSettings {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw) {
      return JSON.parse(raw) as AppSettings;
    }
  } catch {
    // storage corrupto, usar inicial
  }
  return configuracionInicial;
}

interface SettingsState {
  settings: AppSettings;
  cargado: boolean;
  cargar: () => void;
  guardar: (settings: AppSettings) => void;
  actualizar: (parcial: Partial<AppSettings>) => void;
}

export const useSettingsStore = create<SettingsState>((set) => ({
  settings: configuracionInicial,
  cargado: false,

  cargar: () => {
    const settings = cargarDesdeStorage();
    set({ settings, cargado: true });
  },

  guardar: (settings: AppSettings) => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
    set({ settings });
  },

  actualizar: (parcial: Partial<AppSettings>) => {
    set((estado) => ({
      settings: { ...estado.settings, ...parcial },
    }));
  },
}));
