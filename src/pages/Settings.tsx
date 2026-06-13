import { useEffect, useState } from "react";
import { useAuthStore } from "@/stores/authStore";
import { useSettingsStore } from "@/stores/settingsStore";
import type { AppSettings } from "@/lib/types";
import { User, Shield, HardDrive, Settings2, Save, CheckCircle } from "lucide-react";
import { useToast } from "@/components/ui/Toast";

export default function Settings() {
  const user = useAuthStore((s) => s.user);
  const { addToast } = useToast();
  const { settings, cargado, cargar, guardar } = useSettingsStore();
  const [guardado, setGuardado] = useState(false);
  const [form, setForm] = useState<AppSettings>(settings);

  useEffect(() => {
    if (!cargado) {
      cargar();
    }
  }, [cargado, cargar]);

  useEffect(() => {
    if (cargado) {
      setForm(settings);
    }
  }, [cargado, settings]);

  const actualizarSeccion = <K extends keyof AppSettings>(
    seccion: K,
    campo: keyof AppSettings[K],
    valor: AppSettings[K][keyof AppSettings[K]]
  ) => {
    setForm((prev) => ({
      ...prev,
      [seccion]: { ...prev[seccion], [campo]: valor },
    }));
  };

  const handleGuardar = () => {
    guardar(form);
    setGuardado(true);
    addToast("success", "Configuracion guardada correctamente");
    setTimeout(() => setGuardado(false), 3000);
  };

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-heading font-bold">Configuracion</h1>
        <p className="text-body text-text-secondary">Preferencias de la aplicacion y herramientas forenses</p>
      </div>

      <div className="grid grid-cols-2 gap-6">
        <div className="card space-y-4">
          <div className="flex items-center gap-2">
            <User className="w-4 h-4 text-text-muted" aria-hidden="true" />
            <h2 className="text-small-heading font-semibold">Perfil</h2>
          </div>
          <div className="space-y-3">
            <div>
              <label htmlFor="settings-name" className="block text-caption font-medium text-text-secondary mb-1">Nombre completo</label>
              <input
                id="settings-name"
                type="text"
                className="input-field w-full"
                value={form.perfil.nombreCompleto}
                onChange={(e) => actualizarSeccion("perfil", "nombreCompleto", e.target.value)}
                placeholder={user?.full_name ?? ""}
              />
            </div>
            <div>
              <label htmlFor="settings-badge" className="block text-caption font-medium text-text-secondary mb-1">Numero de placa</label>
              <input
                id="settings-badge"
                type="text"
                className="input-field w-full"
                value={form.perfil.numeroPlaca}
                onChange={(e) => actualizarSeccion("perfil", "numeroPlaca", e.target.value)}
                placeholder={user?.badge_number ?? ""}
              />
            </div>
            <div>
              <label htmlFor="settings-agency" className="block text-caption font-medium text-text-secondary mb-1">Agencia</label>
              <input
                id="settings-agency"
                type="text"
                className="input-field w-full"
                value={form.perfil.agencia}
                onChange={(e) => actualizarSeccion("perfil", "agencia", e.target.value)}
                placeholder={user?.agency ?? ""}
              />
            </div>
          </div>
        </div>

        <div className="card space-y-4">
          <div className="flex items-center gap-2">
            <Shield className="w-4 h-4 text-text-muted" aria-hidden="true" />
            <h2 className="text-small-heading font-semibold">Seguridad</h2>
          </div>
          <div className="space-y-3">
            <div>
              <label htmlFor="settings-hash" className="block text-caption font-medium text-text-secondary mb-1">Algoritmo de hash</label>
              <select
                id="settings-hash"
                className="input-field w-full"
                value={form.seguridad.algoritmoHash}
                onChange={(e) => actualizarSeccion("seguridad", "algoritmoHash", e.target.value)}
              >
                <option>SHA-256 + MD5</option>
                <option>SHA-256 + SHA-512</option>
                <option>SHA-256 solamente</option>
              </select>
            </div>
            <div>
              <label htmlFor="settings-encrypt" className="block text-caption font-medium text-text-secondary mb-1">Cifrado de base de datos</label>
              <select
                id="settings-encrypt"
                className="input-field w-full"
                value={form.seguridad.cifradoBD}
                onChange={(e) => actualizarSeccion("seguridad", "cifradoBD", e.target.value)}
              >
                <option>AES-256-GCM</option>
                <option>AES-128-GCM</option>
                <option>Sin cifrado</option>
              </select>
            </div>
            <div>
              <label htmlFor="settings-lock" className="block text-caption font-medium text-text-secondary mb-1">Autobloqueo (minutos)</label>
              <input
                id="settings-lock"
                type="number"
                className="input-field w-full"
                value={form.seguridad.autobloqueoMinutos}
                onChange={(e) => actualizarSeccion("seguridad", "autobloqueoMinutos", parseInt(e.target.value) || 0)}
              />
            </div>
          </div>
        </div>

        <div className="card space-y-4">
          <div className="flex items-center gap-2">
            <HardDrive className="w-4 h-4 text-text-muted" aria-hidden="true" />
            <h2 className="text-small-heading font-semibold">Herramientas Externas</h2>
          </div>
          <div className="space-y-3">
            <div>
              <label htmlFor="tool-dd" className="block text-caption font-medium text-text-secondary mb-1">dd / dc3dd</label>
              <input
                id="tool-dd"
                type="text"
                className="input-field w-full font-mono text-caption"
                value={form.herramientas.dd}
                onChange={(e) => actualizarSeccion("herramientas", "dd", e.target.value)}
              />
            </div>
            <div>
              <label htmlFor="tool-vol" className="block text-caption font-medium text-text-secondary mb-1">Volatility 3</label>
              <input
                id="tool-vol"
                type="text"
                className="input-field w-full font-mono text-caption"
                value={form.herramientas.volatility}
                onChange={(e) => actualizarSeccion("herramientas", "volatility", e.target.value)}
              />
            </div>
            <div>
              <label htmlFor="tool-adb" className="block text-caption font-medium text-text-secondary mb-1">ADB</label>
              <input
                id="tool-adb"
                type="text"
                className="input-field w-full font-mono text-caption"
                value={form.herramientas.adb}
                onChange={(e) => actualizarSeccion("herramientas", "adb", e.target.value)}
              />
            </div>
            <div>
              <label htmlFor="tool-binwalk" className="block text-caption font-medium text-text-secondary mb-1">binwalk</label>
              <input
                id="tool-binwalk"
                type="text"
                className="input-field w-full font-mono text-caption"
                value={form.herramientas.binwalk}
                onChange={(e) => actualizarSeccion("herramientas", "binwalk", e.target.value)}
              />
            </div>
            <div>
              <label htmlFor="tool-tshark" className="block text-caption font-medium text-text-secondary mb-1">Wireshark/tshark</label>
              <input
                id="tool-tshark"
                type="text"
                className="input-field w-full font-mono text-caption"
                value={form.herramientas.tshark}
                onChange={(e) => actualizarSeccion("herramientas", "tshark", e.target.value)}
              />
            </div>
          </div>
        </div>

        <div className="card space-y-4">
          <div className="flex items-center gap-2">
            <Settings2 className="w-4 h-4 text-text-muted" aria-hidden="true" />
            <h2 className="text-small-heading font-semibold">Almacenamiento</h2>
          </div>
          <div className="space-y-3">
            <div>
              <label htmlFor="dir-cases" className="block text-caption font-medium text-text-secondary mb-1">Directorio de casos</label>
              <input
                id="dir-cases"
                type="text"
                className="input-field w-full font-mono text-caption"
                value={form.almacenamiento.directorioCasos}
                onChange={(e) => actualizarSeccion("almacenamiento", "directorioCasos", e.target.value)}
              />
            </div>
            <div>
              <label htmlFor="dir-images" className="block text-caption font-medium text-text-secondary mb-1">Directorio de imagenes</label>
              <input
                id="dir-images"
                type="text"
                className="input-field w-full font-mono text-caption"
                value={form.almacenamiento.directorioImagenes}
                onChange={(e) => actualizarSeccion("almacenamiento", "directorioImagenes", e.target.value)}
              />
            </div>
            <div>
              <label htmlFor="dir-reports" className="block text-caption font-medium text-text-secondary mb-1">Directorio de informes</label>
              <input
                id="dir-reports"
                type="text"
                className="input-field w-full font-mono text-caption"
                value={form.almacenamiento.directorioInformes}
                onChange={(e) => actualizarSeccion("almacenamiento", "directorioInformes", e.target.value)}
              />
            </div>
            <div>
              <label htmlFor="dir-tmp" className="block text-caption font-medium text-text-secondary mb-1">Directorio temporal</label>
              <input
                id="dir-tmp"
                type="text"
                className="input-field w-full font-mono text-caption"
                value={form.almacenamiento.directorioTemporal}
                onChange={(e) => actualizarSeccion("almacenamiento", "directorioTemporal", e.target.value)}
              />
            </div>
          </div>
        </div>
      </div>

      <div className="flex justify-end items-center gap-3">
        {guardado && (
          <div className="flex items-center gap-2 text-success text-caption">
            <CheckCircle className="w-4 h-4" aria-hidden="true" />
            Configuracion guardada correctamente
          </div>
        )}
        <button onClick={handleGuardar} className="btn-primary flex items-center gap-2">
          <Save className="w-4 h-4" aria-hidden="true" />
          Guardar Configuracion
        </button>
      </div>
    </div>
  );
}
