import { useState, useMemo, useCallback } from "react";
import { cn } from "@/lib/utils";
import type { SleuthKitTimelineEvent } from "@/lib/types";
import { Search, Download, ZoomIn, ZoomOut } from "lucide-react";

interface TimelineViewProps {
  events: SleuthKitTimelineEvent[];
  className?: string;
  onEventSelect?: (event: SleuthKitTimelineEvent) => void;
}

const typeColors: Record<string, { bg: string; text: string; border: string; label: string }> = {
  M: { bg: "bg-primary", text: "text-primary", border: "border-primary", label: "Modificado" },
  A: { bg: "bg-success", text: "text-success", border: "border-success", label: "Accedido" },
  C: { bg: "bg-warning", text: "text-warning", border: "border-warning", label: "Cambiado" },
  B: { bg: "bg-info", text: "text-info", border: "border-info", label: "Nacido" },
  MACB: { bg: "bg-primary", text: "text-primary", border: "border-primary", label: "MACB" },
};

export function TimelineView({ events, className, onEventSelect }: TimelineViewProps) {
  const [search, setSearch] = useState("");
  const [typeFilter, setTypeFilter] = useState<string>("all");
  const [zoom, setZoom] = useState(1);
  const [showDeleted, setShowDeleted] = useState(true);

  const filteredEvents = useMemo(() => {
    return events.filter((ev) => {
      const matchesSearch = !search || ev.file_path.toLowerCase().includes(search.toLowerCase());
      const matchesType = typeFilter === "all" || ev.type === typeFilter;
      const matchesDeleted = showDeleted || !ev.is_deleted;
      return matchesSearch && matchesType && matchesDeleted;
    });
  }, [events, search, typeFilter, showDeleted]);

  const handleExport = useCallback(() => {
    const csv = [
      "timestamp,type,inode,file_path,file_size,is_deleted",
      ...filteredEvents.map(
        (ev) =>
          `${ev.timestamp},${ev.type},${ev.inode},"${ev.file_path}",${ev.file_size},${ev.is_deleted}`
      ),
    ].join("\n");
    const blob = new Blob([csv], { type: "text/csv" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `timeline-${new Date().toISOString().slice(0, 19).replace(/[T:]/g, "-")}.csv`;
    a.click();
    URL.revokeObjectURL(url);
  }, [filteredEvents]);

  return (
    <div className={cn("rounded-lg border border-border bg-surface overflow-hidden", className)}>
      <div className="flex items-center gap-2 px-3 py-2 border-b border-border flex-wrap">
        <div className="relative flex-1 min-w-48 max-w-xs">
          <Search className="absolute left-2.5 top-1/2 -translate-y-1/2 w-3.5 h-3.5 text-text-muted" aria-hidden="true" />
          <input
            type="text"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Filtrar por ruta..."
            className="w-full bg-elevated border border-border rounded pl-8 pr-2.5 py-1 text-caption text-text-primary placeholder-text-muted focus:outline-none focus:border-primary"
            aria-label="Buscar en timeline"
          />
        </div>
        <div className="flex items-center gap-1" role="group" aria-label="Filtrar por tipo">
          {["all", "M", "A", "C", "B"].map((type) => (
            <button
              key={type}
              onClick={() => setTypeFilter(type)}
              className={cn(
                "px-2 py-0.5 rounded text-caption transition-colors",
                typeFilter === type
                  ? "bg-primary-muted text-primary"
                  : "text-text-muted hover:text-text-secondary hover:bg-elevated"
              )}
              aria-pressed={typeFilter === type}
            >
              {type === "all" ? "Todos" : typeColors[type]?.label ?? type}
            </button>
          ))}
        </div>
        <label className="flex items-center gap-1.5 text-caption text-text-secondary cursor-pointer ml-auto">
          <input
            type="checkbox"
            checked={showDeleted}
            onChange={(e) => setShowDeleted(e.target.checked)}
            className="rounded border-border"
          />
          Eliminados
        </label>
        <div className="flex items-center gap-1">
          <button
            onClick={() => setZoom((z) => Math.max(0.5, z - 0.25))}
            className="p-1 rounded text-text-muted hover:text-text-secondary hover:bg-elevated transition-colors"
            aria-label="Reducir zoom"
          >
            <ZoomOut className="w-3.5 h-3.5" />
          </button>
          <span className="text-caption text-text-muted tabular-nums w-10 text-center">{Math.round(zoom * 100)}%</span>
          <button
            onClick={() => setZoom((z) => Math.min(2, z + 0.25))}
            className="p-1 rounded text-text-muted hover:text-text-secondary hover:bg-elevated transition-colors"
            aria-label="Aumentar zoom"
          >
            <ZoomIn className="w-3.5 h-3.5" />
          </button>
        </div>
        <button
          onClick={handleExport}
          className="p-1 rounded text-text-muted hover:text-text-secondary hover:bg-elevated transition-colors"
          aria-label="Exportar CSV"
          title="Exportar CSV"
        >
          <Download className="w-3.5 h-3.5" />
        </button>
      </div>
      <div className="overflow-y-auto max-h-96 p-3" style={{ fontSize: `${zoom * 100}%` }}>
        {filteredEvents.length === 0 ? (
          <p className="text-caption text-text-muted text-center py-8">Sin eventos en el timeline</p>
        ) : (
          <div className="relative">
            <div className="absolute left-2 top-0 bottom-0 w-px bg-border" aria-hidden="true" />
            {filteredEvents.map((ev, i) => {
              const colors = typeColors[ev.type] ?? typeColors.MACB;
              return (
                <div
                  key={`${ev.timestamp}-${ev.inode}-${i}`}
                  className="relative flex items-start gap-3 mb-3 cursor-pointer group"
                  onClick={() => onEventSelect?.(ev)}
                  onKeyDown={(e) => { if (e.key === "Enter") onEventSelect?.(ev); }}
                  tabIndex={0}
                  role="button"
                  aria-label={`Evento ${ev.type} en ${ev.file_path}`}
                >
                  <div className={cn("relative z-10 w-4 h-4 rounded-full border-2 shrink-0 mt-0.5", colors.bg, colors.border)} aria-hidden="true" />
                  <div className="flex-1 min-w-0">
                    <div className="flex items-center gap-2 mb-0.5">
                      <time className="text-caption font-mono text-text-muted tabular-nums">
                        {new Date(ev.timestamp).toLocaleString("es-ES")}
                      </time>
                      <span className={cn("text-[10px] font-medium px-1.5 py-0 rounded", colors.bg + "/15", colors.text)}>
                        {ev.type}
                      </span>
                      {ev.is_deleted && (
                        <span className="badge-error text-[10px] px-1.5 py-0">Eliminado</span>
                      )}
                    </div>
                    <p className="text-caption text-text-primary truncate font-mono group-hover:text-primary transition-colors">
                      {ev.file_path}
                    </p>
                    <p className="text-[10px] text-text-muted">
                      Inodo: {ev.inode} | {ev.file_size} bytes
                    </p>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </div>
    </div>
  );
}
