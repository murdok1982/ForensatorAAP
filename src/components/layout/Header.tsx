import { useAuthStore } from "@/stores/authStore";
import { useCaseStore } from "@/stores/caseStore";
import { LogOut, User, Clock, Briefcase } from "lucide-react";
import { useEffect, useState } from "react";

export default function Header() {
  const { user, logout } = useAuthStore();
  const activeCase = useCaseStore((s) => s.activeCase);
  const [time, setTime] = useState(new Date());

  useEffect(() => {
    const interval = setInterval(() => setTime(new Date()), 1000);
    return () => clearInterval(interval);
  }, []);

  return (
    <header className="h-14 bg-surface border-b border-border flex items-center justify-between px-6" role="banner">
      <div className="flex items-center gap-4">
        {activeCase && (
          <div className="flex items-center gap-2 bg-elevated px-3 py-1.5 rounded-lg border border-border">
            <Briefcase className="w-4 h-4 text-primary" aria-hidden="true" />
            <span className="text-caption font-medium text-text-primary">
              {activeCase.case_number}
            </span>
            <span className="text-caption text-text-secondary" aria-hidden="true">-</span>
            <span className="text-caption text-text-secondary truncate max-w-64">
              {activeCase.title}
            </span>
          </div>
        )}
      </div>

      <div className="flex items-center gap-4">
        <div className="flex items-center gap-2 text-caption text-text-secondary">
          <Clock className="w-4 h-4" aria-hidden="true" />
          <span className="font-mono" aria-label={`Hora actual: ${time.toLocaleTimeString("es-ES")}`}>
            {time.toLocaleDateString("es-ES")} {time.toLocaleTimeString("es-ES")}
          </span>
        </div>

        <div className="h-6 w-px bg-border" aria-hidden="true" />

        <div className="flex items-center gap-2">
          <div className="w-8 h-8 rounded-full bg-primary-muted flex items-center justify-center" aria-hidden="true">
            <User className="w-4 h-4 text-primary" />
          </div>
          <div className="text-caption">
            <p className="font-medium text-text-primary">{user?.full_name}</p>
            <p className="text-text-muted">{user?.agency}</p>
          </div>
        </div>

        <button
          onClick={logout}
          className="p-2 rounded-lg text-text-muted hover:text-error hover:bg-error-muted transition-colors duration-150"
          aria-label="Cerrar sesion"
        >
          <LogOut className="w-4 h-4" />
        </button>
      </div>
    </header>
  );
}
