import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import { useAuthStore } from "@/stores/authStore";
import { api } from "@/lib/api";
import { Shield, Eye, EyeOff, Lock, User, BadgeCheck, Building2, AlertTriangle } from "lucide-react";

type Mode = "checking" | "login" | "bootstrap" | "unavailable";

export default function Login() {
  const [mode, setMode] = useState<Mode>("checking");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [fullName, setFullName] = useState("");
  const [badgeNumber, setBadgeNumber] = useState("");
  const [agency, setAgency] = useState("");
  const [showPassword, setShowPassword] = useState(false);
  const [isLoading, setIsLoading] = useState(false);
  const [localError, setLocalError] = useState<string | null>(null);
  const { login, bootstrap, error } = useAuthStore();
  const navigate = useNavigate();

  useEffect(() => {
    let cancelled = false;
    api.auth
      .bootstrapStatus()
      .then((status) => {
        if (!cancelled) setMode(status.bootstrap_required ? "bootstrap" : "login");
      })
      .catch((err) => {
        if (!cancelled) {
          setLocalError(String(err));
          setMode("unavailable");
        }
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const handleLogin = async (event: React.FormEvent) => {
    event.preventDefault();
    setLocalError(null);
    setIsLoading(true);
    try {
      await login(username, password);
      navigate("/");
    } catch {
      // handled by the store
    } finally {
      setIsLoading(false);
    }
  };

  const handleBootstrap = async (event: React.FormEvent) => {
    event.preventDefault();
    setLocalError(null);
    if (password !== confirmPassword) {
      setLocalError("Las contrasenas no coinciden");
      return;
    }
    if (password.length < 12) {
      setLocalError("La contrasena debe tener al menos 12 caracteres");
      return;
    }
    setIsLoading(true);
    try {
      await bootstrap({ username, password, fullName, badgeNumber, agency });
      navigate("/");
    } catch {
      // handled by the store
    } finally {
      setIsLoading(false);
    }
  };

  const displayError = localError || error;

  return (
    <div className="min-h-screen bg-base flex items-center justify-center">
      <div className="w-full max-w-md">
        <div className="text-center mb-8">
          <div className="inline-flex items-center justify-center w-16 h-16 rounded-2xl bg-primary-muted mb-4">
            <Shield className="w-8 h-8 text-primary" aria-hidden="true" />
          </div>
          <h1 className="text-title font-bold text-text-primary">ForensatorAAP</h1>
          <p className="text-body text-text-secondary mt-2">
            {mode === "bootstrap" ? "Configuracion inicial del administrador" : "Plataforma de analisis forense digital"}
          </p>
        </div>

        {mode === "checking" && (
          <div className="card text-center text-caption text-text-muted" role="status">
            Comprobando el estado del sistema...
          </div>
        )}

        {mode === "unavailable" && (
          <div className="card space-y-3" role="alert">
            <div className="flex items-center gap-2 text-error">
              <AlertTriangle className="w-5 h-5" aria-hidden="true" />
              <h2 className="text-small-heading font-semibold">Aplicacion de escritorio requerida</h2>
            </div>
            <p className="text-caption text-text-secondary">
              No hay conexion con el backend Tauri. No se muestran datos simulados ni credenciales por defecto.
              Ejecute la aplicacion con Tauri.
            </p>
            {displayError && <p className="text-caption text-text-muted font-mono break-all">{displayError}</p>}
          </div>
        )}

        {mode === "login" && (
          <form onSubmit={handleLogin} className="card space-y-4" aria-label="Formulario de inicio de sesion">
            <div>
              <label htmlFor="login-user" className="block text-caption font-medium text-text-secondary mb-1.5">Usuario</label>
              <div className="relative">
                <User className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-text-muted" aria-hidden="true" />
                <input id="login-user" type="text" value={username} onChange={(event) => setUsername(event.target.value)} className="input-field w-full pl-10" placeholder="Usuario" required autoFocus autoComplete="username" />
              </div>
            </div>

            <div>
              <label htmlFor="login-pass" className="block text-caption font-medium text-text-secondary mb-1.5">Contrasena</label>
              <div className="relative">
                <Lock className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-text-muted" aria-hidden="true" />
                <input id="login-pass" type={showPassword ? "text" : "password"} value={password} onChange={(event) => setPassword(event.target.value)} className="input-field w-full pl-10 pr-10" placeholder="Contrasena" required autoComplete="current-password" />
                <button type="button" onClick={() => setShowPassword(!showPassword)} className="absolute right-3 top-1/2 -translate-y-1/2 text-text-muted hover:text-text-secondary" aria-label={showPassword ? "Ocultar contrasena" : "Mostrar contrasena"}>
                  {showPassword ? <EyeOff className="w-4 h-4" /> : <Eye className="w-4 h-4" />}
                </button>
              </div>
            </div>

            {displayError && (
              <div className="bg-error-muted border border-error/20 rounded-lg px-3 py-2 text-caption text-error" role="alert">{displayError}</div>
            )}

            <button type="submit" disabled={isLoading} className="btn-primary w-full flex items-center justify-center gap-2">
              {isLoading && <div className="w-4 h-4 border-2 border-base/30 border-t-base rounded-full animate-spin" aria-hidden="true" />}
              {isLoading ? "Autenticando..." : "Iniciar sesion"}
            </button>

            <p className="text-caption text-text-muted text-center pt-2">
              No existen credenciales administrativas preconfiguradas.
            </p>
          </form>
        )}

        {mode === "bootstrap" && (
          <form onSubmit={handleBootstrap} className="card space-y-3" aria-label="Alta del primer administrador">
            <div className="flex items-center gap-2 text-warning">
              <BadgeCheck className="w-5 h-5" aria-hidden="true" />
              <h2 className="text-small-heading font-semibold">Primer administrador</h2>
            </div>
            <p className="text-caption text-text-secondary">
              Elija las credenciales del administrador. Esta accion solo esta disponible mientras no exista
              ningun administrador activo.
            </p>

            <div>
              <label htmlFor="boot-user" className="block text-caption font-medium text-text-secondary mb-1">Usuario</label>
              <input id="boot-user" className="input-field w-full" value={username} onChange={(event) => setUsername(event.target.value)} required minLength={3} maxLength={64} autoComplete="username" />
            </div>
            <div>
              <label htmlFor="boot-name" className="block text-caption font-medium text-text-secondary mb-1">Nombre completo</label>
              <input id="boot-name" className="input-field w-full" value={fullName} onChange={(event) => setFullName(event.target.value)} required />
            </div>
            <div>
              <label htmlFor="boot-pass" className="block text-caption font-medium text-text-secondary mb-1">Contrasena (minimo 12 caracteres)</label>
              <input id="boot-pass" type="password" className="input-field w-full" value={password} onChange={(event) => setPassword(event.target.value)} required minLength={12} autoComplete="new-password" />
            </div>
            <div>
              <label htmlFor="boot-confirm" className="block text-caption font-medium text-text-secondary mb-1">Repetir contrasena</label>
              <input id="boot-confirm" type="password" className="input-field w-full" value={confirmPassword} onChange={(event) => setConfirmPassword(event.target.value)} required minLength={12} autoComplete="new-password" />
            </div>
            <div className="grid grid-cols-2 gap-2">
              <div>
                <label htmlFor="boot-badge" className="block text-caption font-medium text-text-secondary mb-1">Placa</label>
                <input id="boot-badge" className="input-field w-full" value={badgeNumber} onChange={(event) => setBadgeNumber(event.target.value)} />
              </div>
              <div>
                <label htmlFor="boot-agency" className="block text-caption font-medium text-text-secondary mb-1">Agencia</label>
                <div className="relative">
                  <Building2 className="absolute left-2 top-1/2 -translate-y-1/2 w-3.5 h-3.5 text-text-muted" aria-hidden="true" />
                  <input id="boot-agency" className="input-field w-full pl-7" value={agency} onChange={(event) => setAgency(event.target.value)} />
                </div>
              </div>
            </div>

            {displayError && (
              <div className="bg-error-muted border border-error/20 rounded-lg px-3 py-2 text-caption text-error" role="alert">{displayError}</div>
            )}

            <button type="submit" disabled={isLoading} className="btn-primary w-full">
              {isLoading ? "Creando administrador..." : "Crear administrador"}
            </button>
          </form>
        )}
      </div>
    </div>
  );
}
