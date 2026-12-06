import { createContext, useCallback, useContext, useState, useEffect, useRef } from "react";
import { X, CheckCircle, AlertTriangle, AlertCircle, Info } from "lucide-react";
import { cn } from "@/lib/utils";

type ToastType = "success" | "warning" | "error" | "info";

interface Toast {
  id: string;
  type: ToastType;
  message: string;
  autoDismiss: boolean;
}

interface ToastContextValue {
  addToast: (type: ToastType, message: string, autoDismiss?: boolean) => void;
}

const ToastContext = createContext<ToastContextValue | null>(null);

export function useToast() {
  const ctx = useContext(ToastContext);
  if (!ctx) throw new Error("useToast must be used within ToastProvider");
  return ctx;
}

const toastIcons: Record<ToastType, typeof CheckCircle> = {
  success: CheckCircle,
  warning: AlertTriangle,
  error: AlertCircle,
  info: Info,
};

const toastBorderColors: Record<ToastType, string> = {
  success: "border-l-success",
  warning: "border-l-warning",
  error: "border-l-error",
  info: "border-l-info",
};

const toastIconColors: Record<ToastType, string> = {
  success: "text-success",
  warning: "text-warning",
  error: "text-error",
  info: "text-info",
};

export function ToastProvider({ children }: { children: React.ReactNode }) {
  const [toasts, setToasts] = useState<Toast[]>([]);
  const timersRef = useRef<Map<string, ReturnType<typeof setTimeout>>>(new Map());

  const removeToast = useCallback((id: string) => {
    setToasts((prev) => prev.filter((t) => t.id !== id));
    const timer = timersRef.current.get(id);
    if (timer) {
      clearTimeout(timer);
      timersRef.current.delete(id);
    }
  }, []);

  const addToast = useCallback(
    (type: ToastType, message: string, autoDismiss = true) => {
      const id = crypto.randomUUID();
      setToasts((prev) => [...prev, { id, type, message, autoDismiss }]);

      if (autoDismiss && (type === "success" || type === "info")) {
        const timer = setTimeout(() => removeToast(id), 5000);
        timersRef.current.set(id, timer);
      }
    },
    [removeToast]
  );

  useEffect(() => {
    const timers = timersRef.current;
    return () => {
      timers.forEach((timer) => clearTimeout(timer));
    };
  }, []);

  return (
    <ToastContext.Provider value={{ addToast }}>
      {children}
      <div
        className="fixed bottom-6 right-6 z-[100] flex flex-col gap-2 max-w-sm"
        role="region"
        aria-label="Notificaciones"
        aria-live="polite"
      >
        {toasts.map((toast) => {
          const Icon = toastIcons[toast.type];
          return (
            <div
              key={toast.id}
              className={cn(
                "animate-slide-in-right bg-elevated border border-border border-l-3 rounded-lg p-3 pr-4 flex items-start gap-3 shadow-lg",
                toastBorderColors[toast.type]
              )}
              role="alert"
            >
              <Icon className={cn("w-5 h-5 mt-0.5 shrink-0", toastIconColors[toast.type])} />
              <p className="text-body text-text-primary flex-1">{toast.message}</p>
              <button
                onClick={() => removeToast(toast.id)}
                className="text-text-muted hover:text-text-primary shrink-0 mt-0.5"
                aria-label="Cerrar notificacion"
              >
                <X className="w-4 h-4" />
              </button>
            </div>
          );
        })}
      </div>
    </ToastContext.Provider>
  );
}
