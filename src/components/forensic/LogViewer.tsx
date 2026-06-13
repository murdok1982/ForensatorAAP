import { useEffect, useRef, useState, useCallback } from "react";
import { cn } from "@/lib/utils";
import { Search, Download, ArrowDownToLine } from "lucide-react";

type LogLevel = "info" | "warning" | "error" | "success";

interface LogViewerProps {
  entries: string[];
  maxHeight?: string;
  autoScroll?: boolean;
  className?: string;
}

const levelColors: Record<LogLevel, string> = {
  info: "text-text-secondary",
  warning: "text-warning",
  error: "text-error",
  success: "text-success",
};

function detectLevel(entry: string): LogLevel {
  const lower = entry.toLowerCase();
  if (lower.includes("error") || lower.includes("fail") || lower.includes("critical")) return "error";
  if (lower.includes("warn") || lower.includes("caution")) return "warning";
  if (lower.includes("success") || lower.includes("complet") || lower.includes("verified") || lower.includes("ok")) return "success";
  return "info";
}

export function LogViewer({ entries, maxHeight = "200px", autoScroll = true, className }: LogViewerProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const [filter, setFilter] = useState("");
  const [levelFilter, setLevelFilter] = useState<LogLevel | "all">("all");
  const [isAutoScroll, setIsAutoScroll] = useState(autoScroll);

  useEffect(() => {
    if (isAutoScroll && containerRef.current) {
      containerRef.current.scrollTop = containerRef.current.scrollHeight;
    }
  }, [entries, isAutoScroll]);

  const handleScroll = useCallback(() => {
    if (!containerRef.current) return;
    const { scrollTop, scrollHeight, clientHeight } = containerRef.current;
    const atBottom = scrollHeight - scrollTop - clientHeight < 20;
    setIsAutoScroll(atBottom);
  }, []);

  const filteredEntries = entries.filter((entry) => {
    const matchesText = !filter || entry.toLowerCase().includes(filter.toLowerCase());
    const level = detectLevel(entry);
    const matchesLevel = levelFilter === "all" || level === levelFilter;
    return matchesText && matchesLevel;
  });

  const handleExport = useCallback(() => {
    const blob = new Blob([entries.join("\n")], { type: "text/plain" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `forensator-log-${new Date().toISOString().slice(0, 19).replace(/[T:]/g, "-")}.log`;
    a.click();
    URL.revokeObjectURL(url);
  }, [entries]);

  return (
    <div className={cn("rounded-lg border border-border bg-base", className)}>
      <div className="flex items-center gap-2 px-3 py-2 border-b border-border">
        <div className="relative flex-1 max-w-xs">
          <Search className="absolute left-2.5 top-1/2 -translate-y-1/2 w-3.5 h-3.5 text-text-muted" aria-hidden="true" />
          <input
            type="text"
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
            placeholder="Buscar en log..."
            className="w-full bg-elevated border border-border rounded pl-8 pr-2.5 py-1 text-caption text-text-primary placeholder-text-muted focus:outline-none focus:border-primary"
            aria-label="Buscar en log"
          />
        </div>
        <div className="flex items-center gap-1" role="group" aria-label="Filtrar por nivel">
          {(["all", "info", "success", "warning", "error"] as const).map((level) => (
            <button
              key={level}
              onClick={() => setLevelFilter(level)}
              className={cn(
                "px-2 py-0.5 rounded text-caption transition-colors",
                levelFilter === level
                  ? "bg-primary-muted text-primary"
                  : "text-text-muted hover:text-text-secondary hover:bg-elevated"
              )}
              aria-pressed={levelFilter === level}
            >
              {level === "all" ? "Todos" : level.charAt(0).toUpperCase() + level.slice(1)}
            </button>
          ))}
        </div>
        <div className="flex items-center gap-1 ml-auto">
          <button
            onClick={handleExport}
            className="p-1.5 rounded text-text-muted hover:text-text-secondary hover:bg-elevated transition-colors"
            aria-label="Exportar log"
            title="Exportar log"
          >
            <Download className="w-3.5 h-3.5" />
          </button>
          <button
            onClick={() => {
              setIsAutoScroll(true);
              if (containerRef.current) {
                containerRef.current.scrollTop = containerRef.current.scrollHeight;
              }
            }}
            className={cn(
              "p-1.5 rounded transition-colors",
              isAutoScroll ? "text-primary bg-primary-muted" : "text-text-muted hover:text-text-secondary hover:bg-elevated"
            )}
            aria-label="Auto-scroll activado"
            title="Ir al final"
          >
            <ArrowDownToLine className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>
      <div
        ref={containerRef}
        onScroll={handleScroll}
        className="overflow-y-auto font-mono text-caption leading-5 p-3"
        style={{ maxHeight }}
        role="log"
        aria-label="Log en tiempo real"
        aria-live="polite"
      >
        {filteredEntries.length === 0 ? (
          <p className="text-text-muted text-center py-4">
            {entries.length === 0 ? "Sin entradas de log" : "No hay resultados para el filtro"}
          </p>
        ) : (
          filteredEntries.map((entry, i) => {
            const level = detectLevel(entry);
            return (
              <div key={i} className={cn("whitespace-pre-wrap break-all", levelColors[level])}>
                {entry}
              </div>
            );
          })
        )}
      </div>
    </div>
  );
}
