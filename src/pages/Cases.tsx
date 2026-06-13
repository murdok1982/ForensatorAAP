import { useState, useEffect, useRef } from "react";
import { useQuery, useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "@/lib/api";
import type { Case, NewCase } from "@/lib/types";
import { Link } from "react-router-dom";
import { cn, getPriorityColor, getStatusColor, formatDate } from "@/lib/utils";
import { useToast } from "@/components/ui/Toast";
import { SkeletonTableRows } from "@/components/ui/Skeleton";
import { EmptyState } from "@/components/ui/EmptyState";
import {
  Plus,
  Search,
  Filter,
  FolderOpen,
  AlertCircle,
  X,
  ArrowUp,
  ArrowDown,
  Minus,
} from "lucide-react";

const priorityIcons: Record<string, typeof AlertCircle> = {
  critical: AlertCircle,
  high: ArrowUp,
  medium: Minus,
  low: ArrowDown,
};

export default function Cases() {
  const [search, setSearch] = useState("");
  const [statusFilter, setStatusFilter] = useState<string>("all");
  const [showNewCase, setShowNewCase] = useState(false);
  const queryClient = useQueryClient();
  const { addToast } = useToast();
  const searchRef = useRef<HTMLInputElement>(null);

  const { data: cases, isLoading } = useQuery<Case[]>({
    queryKey: ["cases"],
    queryFn: () => api.cases.list(),
  });

  const createMutation = useMutation({
    mutationFn: (data: NewCase) => api.cases.create(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["cases"] });
      setShowNewCase(false);
      addToast("success", "Caso creado exitosamente");
    },
    onError: () => {
      addToast("error", "Error al crear el caso");
    },
  });

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key === "n") {
        e.preventDefault();
        setShowNewCase(true);
      }
      if ((e.ctrlKey || e.metaKey) && e.key === "f") {
        e.preventDefault();
        searchRef.current?.focus();
      }
    };
    document.addEventListener("keydown", handleKeyDown);
    return () => document.removeEventListener("keydown", handleKeyDown);
  }, []);

  const filtered = (cases || []).filter((c: Case) => {
    const matchSearch =
      c.title.toLowerCase().includes(search.toLowerCase()) ||
      c.case_number.toLowerCase().includes(search.toLowerCase());
    const matchStatus = statusFilter === "all" || c.status === statusFilter;
    return matchSearch && matchStatus;
  });

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-heading font-bold">Casos Forenses</h1>
          <p className="text-body text-text-secondary">
            Gestion de casos de investigacion
          </p>
        </div>
        <button
          onClick={() => setShowNewCase(true)}
          className="btn-primary flex items-center gap-2"
          aria-label="Nuevo caso forense (Ctrl+N)"
        >
          <Plus className="w-4 h-4" aria-hidden="true" />
          Nuevo Caso
        </button>
      </div>

      <div className="flex items-center gap-3">
        <div className="relative flex-1">
          <Search className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-text-muted" aria-hidden="true" />
          <input
            ref={searchRef}
            type="text"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Buscar por numero o titulo... (Ctrl+F)"
            className="input-field w-full pl-10"
            aria-label="Buscar casos"
          />
        </div>
        <div className="relative">
          <Filter className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-text-muted" aria-hidden="true" />
          <select
            value={statusFilter}
            onChange={(e) => setStatusFilter(e.target.value)}
            className="input-field pl-10 pr-8 appearance-none cursor-pointer"
            aria-label="Filtrar por estado"
          >
            <option value="all">Todos</option>
            <option value="open">Abiertos</option>
            <option value="in_progress">En progreso</option>
            <option value="closed">Cerrados</option>
          </select>
        </div>
      </div>

      {isLoading ? (
        <SkeletonTableRows count={6} />
      ) : filtered.length === 0 && search === "" && statusFilter === "all" ? (
        <EmptyState
          icon={FolderOpen}
          title="No hay casos registrados"
          description="Cree su primer caso forense para comenzar la investigacion"
          action={{ label: "Crear primer caso", onClick: () => setShowNewCase(true) }}
        />
      ) : filtered.length === 0 ? (
        <EmptyState
          icon={Search}
          title="Sin resultados"
          description={`No se encontraron casos para "${search}" con el filtro seleccionado`}
          secondaryAction={{ label: "Limpiar filtros", onClick: () => { setSearch(""); setStatusFilter("all"); } }}
        />
      ) : (
        <div className="space-y-2" role="list" aria-label="Lista de casos">
          {filtered.map((c: Case) => {
            const PriorityIcon = priorityIcons[c.priority] || AlertCircle;
            return (
              <Link
                key={c.id}
                to={`/cases/${c.id}`}
                className="card flex items-center justify-between hover:border-primary/30 transition-colors duration-150 group"
                role="listitem"
              >
                <div className="flex items-center gap-4">
                  <div
                    className={cn(
                      "w-10 h-10 rounded-lg flex items-center justify-center",
                      c.priority === "critical"
                        ? "bg-error-muted"
                        : c.priority === "high"
                        ? "bg-warning-muted"
                        : c.priority === "medium"
                        ? "bg-info-muted"
                        : "bg-success-muted"
                    )}
                  >
                    <PriorityIcon
                      className={cn(
                        "w-5 h-5",
                        c.priority === "critical"
                          ? "text-error"
                          : c.priority === "high"
                          ? "text-warning"
                          : c.priority === "medium"
                          ? "text-info"
                          : "text-success"
                      )}
                      aria-hidden="true"
                    />
                  </div>
                  <div>
                    <div className="flex items-center gap-2">
                      <span className="text-body font-mono font-medium text-primary">
                        {c.case_number}
                      </span>
                      <span className={getStatusColor(c.status)}>
                        {c.status.replace("_", " ")}
                      </span>
                    </div>
                    <p className="text-body font-medium mt-0.5">{c.title}</p>
                    <p className="text-caption text-text-secondary mt-0.5 line-clamp-1">
                      {c.description}
                    </p>
                  </div>
                </div>
                <div className="flex items-center gap-4">
                  <div className="text-right">
                    <p className={cn("text-caption font-medium", getPriorityColor(c.priority))}>
                      {c.priority.toUpperCase()}
                    </p>
                    <p className="text-caption text-text-muted">{formatDate(c.updated_at)}</p>
                  </div>
                  {c.evidence_count !== undefined && (
                    <div className="bg-elevated px-2 py-1 rounded text-caption text-text-secondary">
                      {c.evidence_count} ev.
                    </div>
                  )}
                </div>
              </Link>
            );
          })}
        </div>
      )}

      {showNewCase && (
        <NewCaseModal
          onClose={() => setShowNewCase(false)}
          onSubmit={(data) => createMutation.mutate(data)}
          isLoading={createMutation.isPending}
        />
      )}
    </div>
  );
}

function NewCaseModal({
  onClose,
  onSubmit,
  isLoading,
}: {
  onClose: () => void;
  onSubmit: (data: NewCase) => void;
  isLoading: boolean;
}) {
  const [form, setForm] = useState<NewCase>({
    case_number: "",
    title: "",
    description: "",
    priority: "medium",
  });
  const closeRef = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    closeRef.current?.focus();
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    document.addEventListener("keydown", handleKeyDown);
    return () => document.removeEventListener("keydown", handleKeyDown);
  }, [onClose]);

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center" role="presentation">
      <div
        className="absolute inset-0 bg-black/75 backdrop-blur-sm animate-fade-in"
        onClick={onClose}
        aria-hidden="true"
      />
      <div
        className="relative card w-full max-w-lg animate-slide-in"
        role="dialog"
        aria-modal="true"
        aria-labelledby="new-case-title"
      >
        <div className="flex items-center justify-between mb-4">
          <h2 id="new-case-title" className="text-small-heading font-semibold">Nuevo Caso Forense</h2>
          <button
            ref={closeRef}
            onClick={onClose}
            className="text-text-muted hover:text-text-primary"
            aria-label="Cerrar modal"
          >
            <X className="w-5 h-5" />
          </button>
        </div>
        <form
          onSubmit={(e) => {
            e.preventDefault();
            onSubmit(form);
          }}
          className="space-y-4"
        >
          <div>
            <label htmlFor="case-number" className="block text-caption font-medium text-text-secondary mb-1">
              Numero de Caso *
            </label>
            <input
              id="case-number"
              type="text"
              value={form.case_number}
              onChange={(e) => setForm({ ...form, case_number: e.target.value })}
              className="input-field w-full"
              placeholder="GC-2026-XXXX"
              required
            />
          </div>
          <div>
            <label htmlFor="case-title" className="block text-caption font-medium text-text-secondary mb-1">
              Titulo *
            </label>
            <input
              id="case-title"
              type="text"
              value={form.title}
              onChange={(e) => setForm({ ...form, title: e.target.value })}
              className="input-field w-full"
              placeholder="Titulo del caso"
              required
            />
          </div>
          <div>
            <label htmlFor="case-desc" className="block text-caption font-medium text-text-secondary mb-1">
              Descripcion
            </label>
            <textarea
              id="case-desc"
              value={form.description}
              onChange={(e) => setForm({ ...form, description: e.target.value })}
              className="input-field w-full h-24 resize-none"
              placeholder="Descripcion detallada del caso..."
            />
          </div>
          <div>
            <label htmlFor="case-priority" className="block text-caption font-medium text-text-secondary mb-1">
              Prioridad *
            </label>
            <select
              id="case-priority"
              value={form.priority}
              onChange={(e) =>
                setForm({ ...form, priority: e.target.value as NewCase["priority"] })
              }
              className="input-field w-full"
            >
              <option value="low">Baja</option>
              <option value="medium">Media</option>
              <option value="high">Alta</option>
              <option value="critical">Critica</option>
            </select>
          </div>
          <p className="text-caption text-text-muted">* Campos obligatorios</p>
          <div className="flex gap-3 pt-2">
            <button type="button" onClick={onClose} className="btn-secondary flex-1">
              Cancelar
            </button>
            <button type="submit" disabled={isLoading} className="btn-primary flex-1">
              {isLoading ? "Creando..." : "Crear Caso"}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
