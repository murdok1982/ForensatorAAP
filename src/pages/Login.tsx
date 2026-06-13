import { useState } from "react";
import { useNavigate } from "react-router-dom";
import { useAuthStore } from "@/stores/authStore";
import { Shield, Eye, EyeOff, Lock, User } from "lucide-react";

export default function Login() {
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [showPassword, setShowPassword] = useState(false);
  const [isLoading, setIsLoading] = useState(false);
  const { login, error } = useAuthStore();
  const navigate = useNavigate();

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setIsLoading(true);
    try {
      await login(username, password);
      navigate("/");
    } catch {
      // error handled by store
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <div className="min-h-screen bg-base flex items-center justify-center">
      <div className="w-full max-w-md">
        <div className="text-center mb-8">
          <div className="inline-flex items-center justify-center w-16 h-16 rounded-2xl bg-primary-muted mb-4">
            <Shield className="w-8 h-8 text-primary" aria-hidden="true" />
          </div>
          <h1 className="text-title font-bold text-text-primary">ForensatorAAP</h1>
          <p className="text-body text-text-secondary mt-2">
            Plataforma de Forensia Digital
          </p>
        </div>

        <form onSubmit={handleSubmit} className="card space-y-4" aria-label="Formulario de inicio de sesion">
          <div>
            <label htmlFor="login-user" className="block text-caption font-medium text-text-secondary mb-1.5">
              Usuario
            </label>
            <div className="relative">
              <User className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-text-muted" aria-hidden="true" />
              <input
                id="login-user"
                type="text"
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                className="input-field w-full pl-10"
                placeholder="Ingrese su usuario"
                required
                autoFocus
                autoComplete="username"
              />
            </div>
          </div>

          <div>
            <label htmlFor="login-pass" className="block text-caption font-medium text-text-secondary mb-1.5">
              Contrasena
            </label>
            <div className="relative">
              <Lock className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-text-muted" aria-hidden="true" />
              <input
                id="login-pass"
                type={showPassword ? "text" : "password"}
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                className="input-field w-full pl-10 pr-10"
                placeholder="Ingrese su contrasena"
                required
                autoComplete="current-password"
              />
              <button
                type="button"
                onClick={() => setShowPassword(!showPassword)}
                className="absolute right-3 top-1/2 -translate-y-1/2 text-text-muted hover:text-text-secondary"
                aria-label={showPassword ? "Ocultar contrasena" : "Mostrar contrasena"}
              >
                {showPassword ? <EyeOff className="w-4 h-4" /> : <Eye className="w-4 h-4" />}
              </button>
            </div>
          </div>

          {error && (
            <div className="bg-error-muted border border-error/20 rounded-lg px-3 py-2 text-caption text-error" role="alert">
              {error}
            </div>
          )}

          <button
            type="submit"
            disabled={isLoading}
            className="btn-primary w-full flex items-center justify-center gap-2"
          >
            {isLoading ? (
              <div className="w-4 h-4 border-2 border-base/30 border-t-base rounded-full animate-spin" aria-hidden="true" />
            ) : null}
            {isLoading ? "Autenticando..." : "Iniciar Sesion"}
          </button>

          <p className="text-caption text-text-muted text-center pt-2">
            Acceso restringido a personal autorizado
          </p>
        </form>
      </div>
    </div>
  );
}
