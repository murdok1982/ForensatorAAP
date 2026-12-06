import { useState } from "react";
import { useAuthStore } from "@/stores/authStore";
import { api } from "@/lib/api";
import { User, Shield, HardDrive, Wrench, KeyRound, Info, AlertTriangle } from "lucide-react";
import { useToast } from "@/components/ui/Toast";

const toolRequirements = [
  "ewfacquire / ewfverify (E01)",
  "aff4imager (AFF4)",
  "mmls, fls, istat, icat, blkls (The Sleuth Kit)",
  "vol (Volatility 3)",
  "photorec (PhotoRec)",
  "tshark (Wireshark)",
  "adb (Android)",
  "idevice_id / ideviceinfo (libimobiledevice)",
  "binwalk, strings",
  "hivexregedit, evtxdump",
];

export default function Settings() {
  const user = useAuthStore((state) => state.user);
  const { addToast } = useToast();
  const [currentPassword, setCurrentPassword] = useState("");
  const [newPassword, setNewPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [isSaving, setIsSaving] = useState(false);

  const handlePasswordChange = async (event: React.FormEvent) => {
    event.preventDefault();
    if (newPassword !== confirmPassword) {
      addToast("error", "Las contrasenas nuevas no coinciden");
      return;
    }
    setIsSaving(true);
    try {
      await api.auth.changePassword(currentPassword, newPassword);
      addToast("success", "Contrasena actualizada; las demas sesiones fueron revocadas.");
      setCurrentPassword("");
      setNewPassword("");
      setConfirmPassword("");
    } catch (error) {
      addToast("error", String(error));
    } finally {
      setIsSaving(false);
    }
  };

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-heading font-bold">Configuracion</h1>
        <p className="text-body text-text-secondary">
          Estado real de la cuenta y del entorno. No hay ajustes que simulen cifrado o herramientas.
        </p>
      </div>

      <div className="grid grid-cols-2 gap-6">
        <div className="card space-y-4">
          <div className="flex items-center gap-2">
            <User className="w-4 h-4 text-text-muted" aria-hidden="true" />
            <h2 className="text-small-heading font-semibold">Cuenta</h2>
          </div>
          <dl className="space-y-2 text-caption">
            <div className="flex justify-between gap-4"><dt className="text-text-secondary">Usuario</dt><dd className="font-mono">{user?.username ?? "—"}</dd></div>
            <div className="flex justify-between gap-4"><dt className="text-text-secondary">Nombre</dt><dd>{user?.full_name ?? "no registrado"}</dd></div>
            <div className="flex justify-between gap-4"><dt className="text-text-secondary">Rol</dt><dd className="font-mono">{user?.role ?? "—"}</dd></div>
            <div className="flex justify-between gap-4"><dt className="text-text-secondary">Placa</dt><dd>{user?.badge_number ?? "—"}</dd></div>
            <div className="flex justify-between gap-4"><dt className="text-text-secondary">Agencia</dt><dd>{user?.agency ?? "—"}</dd></div>
          </dl>
          <p className="text-caption text-text-muted border-t border-border pt-3">
            La edicion de perfil no esta implementada. Estos datos se gestionan desde la base de datos y la administracion.
          </p>
        </div>

        <div className="card space-y-4">
          <div className="flex items-center gap-2">
            <KeyRound className="w-4 h-4 text-text-muted" aria-hidden="true" />
            <h2 className="text-small-heading font-semibold">Cambiar contrasena</h2>
          </div>
          <form onSubmit={handlePasswordChange} className="space-y-3">
            <div>
              <label htmlFor="pw-current" className="block text-caption font-medium text-text-secondary mb-1">Contrasena actual</label>
              <input id="pw-current" type="password" className="input-field w-full" value={currentPassword} onChange={(event) => setCurrentPassword(event.target.value)} required autoComplete="current-password" />
            </div>
            <div>
              <label htmlFor="pw-new" className="block text-caption font-medium text-text-secondary mb-1">Nueva contrasena (minimo 12 caracteres)</label>
              <input id="pw-new" type="password" className="input-field w-full" value={newPassword} onChange={(event) => setNewPassword(event.target.value)} required minLength={12} autoComplete="new-password" />
            </div>
            <div>
              <label htmlFor="pw-confirm" className="block text-caption font-medium text-text-secondary mb-1">Repetir nueva contrasena</label>
              <input id="pw-confirm" type="password" className="input-field w-full" value={confirmPassword} onChange={(event) => setConfirmPassword(event.target.value)} required minLength={12} autoComplete="new-password" />
            </div>
            <button type="submit" className="btn-primary w-full" disabled={isSaving}>
              {isSaving ? "Actualizando..." : "Actualizar contrasena"}
            </button>
          </form>
        </div>

        <div className="card space-y-3">
          <div className="flex items-center gap-2">
            <Shield className="w-4 h-4 text-text-muted" aria-hidden="true" />
            <h2 className="text-small-heading font-semibold">Seguridad efectiva</h2>
          </div>
          <ul className="space-y-2 text-caption text-text-secondary">
            <li>SHA-256 obligatorio; SHA-512 y MD5 se calculan para compatibilidad.</li>
            <li>Sesiones con caducidad de 8 horas y revocacion en servidor.</li>
            <li>Tokens de sesion almacenados solo como SHA-256, nunca en claro.</li>
            <li>RBAC por rol y pertenencia explicita al caso.</li>
            <li>Registro de auditoria y custodia encadenado y append-only.</li>
          </ul>
          <div className="flex gap-2 text-caption text-warning border-t border-border pt-3">
            <AlertTriangle className="w-4 h-4 shrink-0" aria-hidden="true" />
            <span>
              La base de datos SQLite NO esta cifrada en reposo actualmente. No se presenta como cifrada.
            </span>
          </div>
        </div>

        <div className="card space-y-3">
          <div className="flex items-center gap-2">
            <HardDrive className="w-4 h-4 text-text-muted" aria-hidden="true" />
            <h2 className="text-small-heading font-semibold">Rutas autorizadas</h2>
          </div>
          <p className="text-caption text-text-secondary">
            Las escrituras solo se permiten dentro del directorio de datos de la aplicacion y de las rutas
            declaradas en <code className="font-mono">FORENSATOR_WRITE_ROOTS</code>. Las lecturas se canonicalizan
            y los artefactos sensibles requieren permiso explicito.
          </p>
          <p className="text-caption text-text-muted">
            Las rutas no se editan desde esta interfaz para evitar que la UI sugiera una autorizacion que el
            backend no aplica.
          </p>
        </div>

        <div className="card col-span-2 space-y-3">
          <div className="flex items-center gap-2">
            <Wrench className="w-4 h-4 text-text-muted" aria-hidden="true" />
            <h2 className="text-small-heading font-semibold">Herramientas externas requeridas</h2>
          </div>
          <p className="text-caption text-text-secondary">
            ForensatorAAP no instala herramientas silenciosamente. Cada adaptador falla con un error explicito
            si la herramienta no esta disponible. Los requisitos por plataforma estan en
            <code className="font-mono"> docs/forensic-tools.md</code>.
          </p>
          <div className="grid grid-cols-2 gap-2">
            {toolRequirements.map((tool) => (
              <div key={tool} className="bg-elevated rounded-lg px-3 py-2 text-caption font-mono text-text-secondary flex items-center gap-2">
                <Info className="w-3.5 h-3.5 text-text-muted shrink-0" aria-hidden="true" />
                {tool}
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
