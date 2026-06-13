import { useState } from "react";
import { useMutation } from "@tanstack/react-query";
import { api } from "@/lib/api";
import type { SleuthKitAnalysisResult, SleuthKitFileEntry, SleuthKitTimelineEvent } from "@/lib/types";
import { cn, formatBytes, formatDate } from "@/lib/utils";
import {
  Search,
  Play,
  Loader2,
  CheckCircle,
  FileText,
  FolderTree,
  Clock,
  Trash2,
  Download,
  ChevronRight,
  ChevronDown,
  File,
  Folder,
  AlertTriangle,
  Hash,
  Database,
} from "lucide-react";
import { useToast } from "@/components/ui/Toast";

type AnalysisTab = "filesystem" | "filetree" | "timeline" | "deleted";

const tabConfig: { id: AnalysisTab; label: string; icon: typeof FileText }[] = [
  { id: "filesystem", label: "Filesystem Info", icon: Database },
  { id: "filetree", label: "Árbol de Archivos", icon: FolderTree },
  { id: "timeline", label: "Timeline", icon: Clock },
  { id: "deleted", label: "Archivos Eliminados", icon: Trash2 },
];

export default function SleuthKitAnalysis() {
  const { addToast } = useToast();
  const [imagePath, setImagePath] = useState("/forensics/images/evidence.raw");
  const [options, setOptions] = useState({
    fs_detect: true,
    file_listing: true,
    timeline: true,
    deleted_recovery: true,
    hash_calc: false,
  });
  const [activeTab, setActiveTab] = useState<AnalysisTab>("filesystem");
  const [results, setResults] = useState<SleuthKitAnalysisResult | null>(null);

  const mutation = useMutation<SleuthKitAnalysisResult, Error>({
    mutationFn: () => api.sleuthkit.fullAnalysis(imagePath, options),
    onSuccess: (data: SleuthKitAnalysisResult) => {
      setResults(data);
      setActiveTab("filesystem");
      addToast("success", "Análisis SleuthKit completado");
    },
    onError: (err: Error) => {
      addToast("error", err.message);
    },
  });

  const handleExport = (format: string) => {
    addToast("info", `Exportando resultados en formato ${format}...`);
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center gap-4">
        <div className="w-12 h-12 rounded-xl bg-info-muted flex items-center justify-center">
          <Search className="w-6 h-6 text-info" aria-hidden="true" />
        </div>
        <div>
          <h1 className="text-heading font-bold">Análisis SleuthKit</h1>
          <p className="text-body text-text-secondary">
            Análisis forense de sistemas de archivos con The Sleuth Kit
          </p>
        </div>
      </div>

      <div className="grid grid-cols-3 gap-6">
        <div className="card space-y-4">
          <div className="flex items-center gap-2">
            <Search className="w-4 h-4 text-text-muted" aria-hidden="true" />
            <h2 className="text-small-heading font-semibold">Configuración</h2>
          </div>

          <div>
            <label htmlFor="sk-image" className="block text-caption font-medium text-text-secondary mb-1">
              Imagen forense
            </label>
            <input
              id="sk-image"
              type="text"
              className="input-field w-full font-mono text-caption"
              value={imagePath}
              onChange={(e) => setImagePath(e.target.value)}
              disabled={mutation.isPending}
            />
          </div>

          <div>
            <label className="block text-caption font-medium text-text-secondary mb-2">Opciones de análisis</label>
            <div className="space-y-2">
              {([
                { key: "fs_detect" as const, label: "Detección de filesystem" },
                { key: "file_listing" as const, label: "Listado de archivos" },
                { key: "timeline" as const, label: "Generación de timeline" },
                { key: "deleted_recovery" as const, label: "Recuperación de eliminados" },
                { key: "hash_calc" as const, label: "Cálculo de hashes" },
              ]).map((opt) => (
                <div key={opt.key} className="flex items-center gap-3">
                  <input
                    id={`sk-${opt.key}`}
                    type="checkbox"
                    checked={options[opt.key]}
                    onChange={(e) => setOptions({ ...options, [opt.key]: e.target.checked })}
                    disabled={mutation.isPending}
                    className="w-4 h-4 rounded border-border accent-primary"
                  />
                  <label htmlFor={`sk-${opt.key}`} className="text-caption text-text-secondary cursor-pointer">
                    {opt.label}
                  </label>
                </div>
              ))}
            </div>
          </div>

          <button
            onClick={() => mutation.mutate()}
            disabled={mutation.isPending || !imagePath}
            className="btn-primary w-full flex items-center justify-center gap-2 disabled:opacity-50"
          >
            {mutation.isPending ? (
              <Loader2 className="w-4 h-4 animate-spin" aria-hidden="true" />
            ) : (
              <Play className="w-4 h-4" aria-hidden="true" />
            )}
            {mutation.isPending ? "Analizando..." : "Iniciar Análisis"}
          </button>

          {results && (
            <div className="space-y-2">
              <label className="block text-caption font-medium text-text-secondary mb-1">Exportar resultados</label>
              <div className="flex gap-2">
                {["JSON", "CSV", "PDF"].map((fmt) => (
                  <button
                    key={fmt}
                    onClick={() => handleExport(fmt.toLowerCase())}
                    className="btn-secondary flex-1 flex items-center justify-center gap-1.5 text-caption"
                  >
                    <Download className="w-3 h-3" aria-hidden="true" />
                    {fmt}
                  </button>
                ))}
              </div>
            </div>
          )}
        </div>

        <div className="col-span-2 space-y-4">
          {mutation.isPending ? (
            <div className="card flex flex-col items-center justify-center py-16">
              <Loader2 className="w-10 h-10 text-info animate-spin mb-4" aria-hidden="true" />
              <p className="text-body font-medium text-text-primary">Analizando imagen forense...</p>
              <p className="text-caption text-text-secondary mt-1">SleuthKit está procesando el sistema de archivos</p>
            </div>
          ) : results ? (
            <>
              <div className="card">
                <div className="flex items-center gap-4 mb-4">
                  <div className="flex items-center gap-2 text-success">
                    <CheckCircle className="w-5 h-5" aria-hidden="true" />
                    <span className="text-body font-medium">Análisis completado</span>
                  </div>
                  <div className="flex items-center gap-3 ml-auto text-caption">
                    <span className="text-text-muted">{results.total_files.toLocaleString()} archivos</span>
                    <span className="text-text-muted">{formatBytes(results.total_size_bytes)}</span>
                    {results.total_deleted > 0 && (
                      <span className="text-warning flex items-center gap-1">
                        <Trash2 className="w-3 h-3" aria-hidden="true" />
                        {results.total_deleted} eliminados
                      </span>
                    )}
                  </div>
                </div>

                <div className="flex border-b border-border">
                  {tabConfig.map((tab) => (
                    <button
                      key={tab.id}
                      onClick={() => setActiveTab(tab.id)}
                      className={cn(
                        "flex items-center gap-2 px-4 py-2.5 text-caption font-medium border-b-2 transition-colors -mb-px",
                        activeTab === tab.id
                          ? "border-primary text-primary"
                          : "border-transparent text-text-muted hover:text-text-secondary"
                      )}
                    >
                      <tab.icon className="w-3.5 h-3.5" aria-hidden="true" />
                      {tab.label}
                    </button>
                  ))}
                </div>
              </div>

              {activeTab === "filesystem" && results.filesystem_info && (
                <div className="card">
                  <h3 className="text-small-heading font-semibold mb-4">Información del Sistema de Archivos</h3>
                  <div className="grid grid-cols-2 gap-4">
                    <div className="bg-base rounded-lg p-4 space-y-3">
                      <h4 className="text-caption font-medium text-text-muted uppercase tracking-wider">General</h4>
                      <div className="space-y-2 text-caption">
                        <div className="flex justify-between">
                          <span className="text-text-muted">Tipo</span>
                          <span className="text-text-primary font-medium">{results.filesystem_info.fs_type}</span>
                        </div>
                        <div className="flex justify-between">
                          <span className="text-text-muted">Tamaño bloque</span>
                          <span className="text-text-secondary">{results.filesystem_info.block_size} bytes</span>
                        </div>
                        <div className="flex justify-between">
                          <span className="text-text-muted">Nº bloques</span>
                          <span className="text-text-secondary">{results.filesystem_info.block_count.toLocaleString()}</span>
                        </div>
                        <div className="flex justify-between">
                          <span className="text-text-muted">Volumen</span>
                          <span className="text-text-secondary">{results.filesystem_info.volume_name}</span>
                        </div>
                        <div className="flex justify-between">
                          <span className="text-text-muted">Serial</span>
                          <code className="font-mono text-text-secondary">{results.filesystem_info.volume_serial}</code>
                        </div>
                      </div>
                    </div>
                    <div className="bg-base rounded-lg p-4 space-y-3">
                      <h4 className="text-caption font-medium text-text-muted uppercase tracking-wider">Inodos</h4>
                      <div className="space-y-2 text-caption">
                        <div className="flex justify-between">
                          <span className="text-text-muted">Total inodos</span>
                          <span className="text-text-secondary">{results.filesystem_info.inode_count.toLocaleString()}</span>
                        </div>
                        <div className="flex justify-between">
                          <span className="text-text-muted">Primer inodo</span>
                          <span className="text-text-secondary">{results.filesystem_info.first_inode}</span>
                        </div>
                        <div className="flex justify-between">
                          <span className="text-text-muted">Último inodo</span>
                          <span className="text-text-secondary">{results.filesystem_info.last_inode.toLocaleString()}</span>
                        </div>
                        <div className="flex justify-between">
                          <span className="text-text-muted">Root inodo</span>
                          <span className="text-text-secondary">{results.filesystem_info.root_inode}</span>
                        </div>
                        {results.filesystem_info.journal_inode !== null && (
                          <div className="flex justify-between">
                            <span className="text-text-muted">Journal inodo</span>
                            <span className="text-text-secondary">{results.filesystem_info.journal_inode}</span>
                          </div>
                        )}
                      </div>
                    </div>
                  </div>
                </div>
              )}

              {activeTab === "filetree" && (
                <div className="card">
                  <h3 className="text-small-heading font-semibold mb-4">Árbol de Archivos</h3>
                  <div className="bg-base rounded-lg p-3 max-h-96 overflow-y-auto">
                    {results.file_tree.map((entry) => (
                      <FileTreeNode key={entry.inode} entry={entry} depth={0} />
                    ))}
                  </div>
                </div>
              )}

              {activeTab === "timeline" && (
                <div className="card">
                  <h3 className="text-small-heading font-semibold mb-4">Timeline de Eventos</h3>
                  <div className="space-y-1 max-h-96 overflow-y-auto">
                    {results.timeline.map((event, i) => (
                      <TimelineRow key={i} event={event} />
                    ))}
                  </div>
                </div>
              )}

              {activeTab === "deleted" && (
                <div className="card">
                  <h3 className="text-small-heading font-semibold mb-4">
                    Archivos Eliminados ({results.deleted_files.length})
                  </h3>
                  <div className="space-y-2 max-h-96 overflow-y-auto">
                    {results.deleted_files.map((file) => (
                      <div key={file.inode} className="bg-base rounded-lg p-3 flex items-start gap-3">
                        <div className="w-8 h-8 rounded-lg bg-error-muted flex items-center justify-center shrink-0 mt-0.5">
                          <Trash2 className="w-4 h-4 text-error" aria-hidden="true" />
                        </div>
                        <div className="flex-1 min-w-0">
                          <p className="text-body font-medium text-text-primary">{file.name}</p>
                          <p className="text-caption text-text-muted font-mono truncate">{file.full_path}</p>
                          <div className="flex items-center gap-4 mt-1 text-caption text-text-muted">
                            <span>{formatBytes(file.size_bytes)}</span>
                            {file.mtime && <span>Mod: {formatDate(file.mtime)}</span>}
                            {file.sha256 && (
                              <span className="flex items-center gap-1">
                                <Hash className="w-3 h-3" aria-hidden="true" />
                                SHA-256: {file.sha256.slice(0, 16)}...
                              </span>
                            )}
                          </div>
                        </div>
                      </div>
                    ))}
                  </div>
                </div>
              )}
            </>
          ) : (
            <div className="card flex flex-col items-center justify-center py-16 text-center">
              <div className="w-16 h-16 rounded-2xl bg-elevated flex items-center justify-center mb-4">
                <Search className="w-8 h-8 text-text-muted" strokeWidth={1.5} aria-hidden="true" />
              </div>
              <h3 className="text-small-heading font-semibold text-text-primary mb-1">
                Listo para análisis
              </h3>
              <p className="text-body text-text-secondary max-w-sm">
                Configure los parámetros y ejecute el análisis SleuthKit de la imagen forense
              </p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

function FileTreeNode({ entry, depth }: { entry: SleuthKitFileEntry; depth: number }) {
  const [expanded, setExpanded] = useState(depth < 1);
  const hasChildren = entry.children && entry.children.length > 0;
  const isDir = entry.type === "directory";

  return (
    <div>
      <div
        className={cn(
          "flex items-center gap-2 py-1.5 px-2 rounded hover:bg-elevated cursor-pointer transition-colors",
          entry.is_deleted && "opacity-60"
        )}
        style={{ paddingLeft: `${depth * 16 + 8}px` }}
        onClick={() => hasChildren && setExpanded(!expanded)}
        role="treeitem"
        aria-expanded={hasChildren ? expanded : undefined}
      >
        {hasChildren ? (
          expanded ? <ChevronDown className="w-3.5 h-3.5 text-text-muted shrink-0" aria-hidden="true" /> : <ChevronRight className="w-3.5 h-3.5 text-text-muted shrink-0" aria-hidden="true" />
        ) : (
          <span className="w-3.5 shrink-0" />
        )}
        {isDir ? (
          <Folder className="w-4 h-4 text-info shrink-0" aria-hidden="true" />
        ) : (
          <File className="w-4 h-4 text-text-muted shrink-0" aria-hidden="true" />
        )}
        <span className={cn("text-caption font-mono flex-1 truncate", entry.is_deleted && "text-error line-through")}>
          {entry.name}
        </span>
        <span className="text-caption text-text-muted shrink-0">{formatBytes(entry.size_bytes)}</span>
        {entry.is_deleted && (
          <AlertTriangle className="w-3 h-3 text-warning shrink-0" aria-hidden="true" />
        )}
      </div>
      {expanded && hasChildren && (
        <div role="group">
          {entry.children!.map((child) => (
            <FileTreeNode key={child.inode} entry={child} depth={depth + 1} />
          ))}
        </div>
      )}
    </div>
  );
}

function TimelineRow({ event }: { event: SleuthKitTimelineEvent }) {
  const typeColors: Record<string, string> = {
    M: "bg-info",
    A: "bg-success",
    C: "bg-warning",
    B: "bg-primary",
    MACB: "bg-error",
  };

  return (
    <div className={cn(
      "flex items-start gap-3 p-2.5 rounded-lg hover:bg-elevated transition-colors",
      event.is_deleted && "bg-error-muted/30"
    )}>
      <div className="flex flex-col items-center shrink-0 pt-0.5">
        <span className={cn("w-2 h-2 rounded-full", typeColors[event.type] ?? "bg-text-muted")} />
        <div className="w-px h-full bg-border mt-1" />
      </div>
      <div className="flex-1 min-w-0">
        <div className="flex items-center gap-2 mb-0.5">
          <span className="text-caption font-mono text-text-secondary">
            {new Date(event.timestamp).toLocaleString("es-ES")}
          </span>
          <span className={cn("badge text-caption px-1.5 py-0", typeColors[event.type] ? `${typeColors[event.type]} text-base` : "bg-elevated text-text-muted")}>
            {event.type}
          </span>
          {event.is_deleted && (
            <span className="badge-error text-caption">Eliminado</span>
          )}
        </div>
        <p className="text-caption font-mono text-text-primary truncate">{event.file_path}</p>
        <p className="text-caption text-text-muted">{event.metadata}</p>
      </div>
      <span className="text-caption text-text-muted shrink-0">{formatBytes(event.file_size)}</span>
    </div>
  );
}
