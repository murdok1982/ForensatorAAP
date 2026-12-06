import { useState } from "react";
import { useMutation } from "@tanstack/react-query";
import { api } from "@/lib/api";
import type {
  Analysis,
  AnalysisResult,
  SleuthKitFileEntry,
  SleuthKitTimelineEvent,
} from "@/lib/types";
import {
  Search,
  Play,
  Loader2,
  FileText,
  FolderTree,
  Clock,
  AlertTriangle,
  Database,
  RefreshCw,
} from "lucide-react";
import { useToast } from "@/components/ui/Toast";

interface Partition {
  slot: number;
  start_sector: number;
  end_sector: number;
  length_sectors: number;
  description: string;
}

type Tab = "summary" | "files" | "timeline";

export default function SleuthKitAnalysis() {
  const { addToast } = useToast();
  const [evidenceId, setEvidenceId] = useState("");
  const [imagePath, setImagePath] = useState("");
  const [offset, setOffset] = useState("0");
  const [tab, setTab] = useState<Tab>("summary");
  const [analysis, setAnalysis] = useState<Analysis | null>(null);
  const [files, setFiles] = useState<SleuthKitFileEntry[]>([]);
  const [timeline, setTimeline] = useState<SleuthKitTimelineEvent[]>([]);

  const analyze = useMutation<AnalysisResult, Error, void>({
    mutationFn: () => api.sleuthkit.analyze(evidenceId.trim(), imagePath.trim()),
    onSuccess: async (result) => {
      addToast("success", result.message);
      try {
        setAnalysis(await api.sleuthkit.getAnalysis(result.analysis_id));
      } catch (error) {
        addToast("error", String(error));
      }
    },
    onError: (error) => addToast("error", error.message),
  });

  const loadFiles = useMutation<SleuthKitFileEntry[], Error, void>({
    mutationFn: () => api.sleuthkit.listFiles(imagePath.trim(), Number(offset) || 0, true),
    onSuccess: (items) => {
      setFiles(items);
      setTab("files");
    },
    onError: (error) => addToast("error", error.message),
  });

  const loadTimeline = useMutation<SleuthKitTimelineEvent[], Error, void>({
    mutationFn: () => api.sleuthkit.timeline(imagePath.trim(), Number(offset) || 0),
    onSuccess: (items) => {
      setTimeline(items);
      setTab("timeline");
    },
    onError: (error) => addToast("error", error.message),
  });

  const findings = analysis?.findings_json ? JSON.parse(analysis.findings_json) : null;
  const partitions: Partition[] = findings?.partitions ?? [];
  const canRun = evidenceId.trim() !== "" && imagePath.trim() !== "" && !analyze.isPending;

  return (
    <div className="space-y-6">
      <div className="flex items-center gap-4">
        <div className="w-12 h-12 rounded-xl bg-info-muted flex items-center justify-center">
          <Search className="w-6 h-6 text-info" aria-hidden="true" />
        </div>
        <div>
          <h1 className="text-heading font-bold">Análisis de filesystem</h1>
          <p className="text-body text-text-secondary">
            The Sleuth Kit sobre la imagen indicada. Los conteos son salida del parser, no hallazgos confirmados.
          </p>
        </div>
      </div>

      <div className="grid grid-cols-3 gap-6">
        <div className="card space-y-3">
          <h2 className="text-small-heading font-semibold">Configuración</h2>
          <div>
            <label htmlFor="sk-evidence" className="block text-caption font-medium text-text-secondary mb-1">ID de evidencia</label>
            <input id="sk-evidence" className="input-field w-full font-mono text-caption" value={evidenceId} onChange={(event) => setEvidenceId(event.target.value)} placeholder="UUID" />
          </div>
          <div>
            <label htmlFor="sk-image" className="block text-caption font-medium text-text-secondary mb-1">Ruta absoluta de la imagen</label>
            <input id="sk-image" className="input-field w-full font-mono text-caption" value={imagePath} onChange={(event) => setImagePath(event.target.value)} />
          </div>
          <div>
            <label htmlFor="sk-offset" className="block text-caption font-medium text-text-secondary mb-1">Offset de partición (bytes)</label>
            <input id="sk-offset" type="number" min="0" className="input-field w-full" value={offset} onChange={(event) => setOffset(event.target.value)} />
          </div>
          <button className="btn-primary w-full flex items-center justify-center gap-2" onClick={() => analyze.mutate()} disabled={!canRun}>
            {analyze.isPending ? <Loader2 className="w-4 h-4 animate-spin" aria-hidden="true" /> : <Play className="w-4 h-4" aria-hidden="true" />}
            Analizar imagen
          </button>
          <div className="grid grid-cols-2 gap-2">
            <button className="btn-secondary flex items-center justify-center gap-1 text-caption" onClick={() => loadFiles.mutate()} disabled={!imagePath.trim()}>
              <FolderTree className="w-3.5 h-3.5" aria-hidden="true" /> Archivos
            </button>
            <button className="btn-secondary flex items-center justify-center gap-1 text-caption" onClick={() => loadTimeline.mutate()} disabled={!imagePath.trim()}>
              <Clock className="w-3.5 h-3.5" aria-hidden="true" /> Timeline
            </button>
          </div>
        </div>

        <div className="card col-span-2 space-y-4">
          <div className="flex gap-2 border-b border-border pb-2">
            {([
              { id: "summary" as Tab, label: "Resumen", icon: Database },
              { id: "files" as Tab, label: `Archivos (${files.length})`, icon: FolderTree },
              { id: "timeline" as Tab, label: `Timeline (${timeline.length})`, icon: Clock },
            ]).map((item) => (
              <button key={item.id} onClick={() => setTab(item.id)} className={`flex items-center gap-1 px-3 py-1.5 rounded-lg text-caption ${tab === item.id ? "bg-primary-muted text-primary" : "text-text-secondary hover:bg-elevated"}`}>
                <item.icon className="w-3.5 h-3.5" aria-hidden="true" /> {item.label}
              </button>
            ))}
            <button className="ml-auto text-caption text-text-muted flex items-center gap-1" onClick={() => setAnalysis(null)}>
              <RefreshCw className="w-3.5 h-3.5" aria-hidden="true" /> Limpiar
            </button>
          </div>

          {tab === "summary" && (
            !analysis ? (
              <div className="text-caption text-text-muted py-12 text-center">
                <FileText className="w-8 h-8 mx-auto mb-2 text-text-muted" aria-hidden="true" />
                Ejecute un análisis para ver el estado registrado en la base de datos.
              </div>
            ) : (
              <div className="space-y-3">
                <div className="flex items-center gap-2 text-caption">
                  <span className={`px-2 py-0.5 rounded ${analysis.status === "completed" ? "bg-success-muted text-success" : analysis.status === "failed" ? "bg-error-muted text-error" : "bg-warning-muted text-warning"}`}>
                    {analysis.status}
                  </span>
                  <span className="text-text-muted font-mono">{analysis.id}</span>
                </div>
                {analysis.error_message && (
                  <p className="text-caption text-error bg-error-muted rounded-lg p-2" role="alert">{analysis.error_message}</p>
                )}
                {partitions.length > 0 && (
                  <table className="w-full text-caption">
                    <thead>
                      <tr className="text-text-secondary text-left">
                        <th className="py-1">Slot</th>
                        <th>Inicio (sector)</th>
                        <th>Fin</th>
                        <th>Descripción</th>
                      </tr>
                    </thead>
                    <tbody>
                      {partitions.map((partition) => (
                        <tr key={partition.slot} className="border-t border-border">
                          <td className="py-1">{partition.slot}</td>
                          <td>{partition.start_sector}</td>
                          <td>{partition.end_sector}</td>
                          <td>{partition.description}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                )}
                <pre className="text-caption text-text-muted bg-elevated rounded-lg p-2 overflow-auto max-h-60">{analysis.findings_json ?? "sin hallazgos"}</pre>
              </div>
            )
          )}

          {tab === "files" && (
            <div className="overflow-auto max-h-96">
              {files.length === 0 ? (
                <p className="text-caption text-text-muted py-8 text-center">Sin archivos cargados.</p>
              ) : (
                <table className="w-full text-caption">
                  <thead><tr className="text-text-secondary text-left"><th className="py-1">Inodo</th><th>Ruta</th><th>Tamaño</th><th>mtime</th></tr></thead>
                  <tbody>
                    {files.slice(0, 500).map((file) => (
                      <tr key={`${file.inode}-${file.path}`} className="border-t border-border">
                        <td className="py-1 font-mono">{file.inode}</td>
                        <td className="truncate max-w-xs" title={file.path}>{file.path}</td>
                        <td>{file.size}</td>
                        <td>{file.mtime || "—"}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}
            </div>
          )}

          {tab === "timeline" && (
            <div className="overflow-auto max-h-96">
              {timeline.length === 0 ? (
                <p className="text-caption text-text-muted py-8 text-center">Sin eventos cargados.</p>
              ) : (
                <table className="w-full text-caption">
                  <thead><tr className="text-text-secondary text-left"><th className="py-1">Timestamp</th><th>MACB</th><th>Inodo</th><th>Archivo</th></tr></thead>
                  <tbody>
                    {timeline.slice(0, 500).map((event, index) => (
                      <tr key={`${event.inode}-${index}`} className="border-t border-border">
                        <td className="py-1">{event.timestamp}</td>
                        <td className="font-mono">{`${event.mtime ? "M" : "-"}${event.atime ? "A" : "-"}${event.ctime ? "C" : "-"}${event.crtime ? "B" : "-"}`}</td>
                        <td>{event.inode}</td>
                        <td className="truncate max-w-xs" title={event.file_name}>{event.file_name}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}
            </div>
          )}

          <div className="flex gap-2 text-caption text-warning border-t border-border pt-3">
            <AlertTriangle className="w-4 h-4 shrink-0" aria-hidden="true" />
            <span>La ausencia de resultados no demuestra ausencia de evidencia: depende del sistema de archivos y del parser.</span>
          </div>
        </div>
      </div>
    </div>
  );
}
