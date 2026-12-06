import { useState, useEffect } from "react";
import { useMutation } from "@tanstack/react-query";
import { api } from "@/lib/api";
import type { DiskImagingFormat, DiskImagingProgress, AnalysisResult } from "@/lib/types";
import { cn, formatBytes } from "@/lib/utils";
import {
  HardDrive,
  Play,
  Square,
  ShieldAlert,
  Settings2,
  Hash,
  Info,
} from "lucide-react";
import { useToast } from "@/components/ui/Toast";

const formats: { value: DiskImagingFormat; label: string; note: string }[] = [
  { value: "raw", label: "RAW (stream + verificación independiente)", note: "Copia bit a bit con SHA-256/SHA-512/MD5." },
  { value: "e01", label: "E01 (libewf)", note: "Requiere ewfacquire y ewfverify instalados." },
  { value: "aff4", label: "AFF4 (aff4imager)", note: "Verificación UNVERIFIED si no hay aff4verify." },
];

export default function DiskImaging() {
  const { addToast } = useToast();
  const [evidenceId, setEvidenceId] = useState("");
  const [destPath, setDestPath] = useState("");
  const [format, setFormat] = useState<DiskImagingFormat>("raw");
  const [analysisId, setAnalysisId] = useState<string | null>(null);
  const [progress, setProgress] = useState<DiskImagingProgress | null>(null);

  const mutation = useMutation<AnalysisResult, Error, void>({
    mutationFn: () => api.disk.startImaging(evidenceId.trim(), destPath.trim(), format),
    onSuccess: (data) => {
      setAnalysisId(data.analysis_id);
      setProgress({
        state: "imaging",
        percent: 0,
        bytes_processed: 0,
        total_bytes: null,
        message: data.message,
        error: null,
      });
      addToast("info", "Adquisición iniciada. El progreso es real, no simulado.");
    },
    onError: (error) => addToast("error", error.message),
  });

  useEffect(() => {
    if (!analysisId) return;
    const interval = setInterval(async () => {
      try {
        const current = await api.disk.getProgress(analysisId);
        setProgress(current);
        if (current.state === "completed") {
          clearInterval(interval);
          addToast("success", "Adquisición completada; consulte el manifiesto y su estado de verificación.");
        } else if (current.state === "failed") {
          clearInterval(interval);
          addToast("error", current.error ?? "La adquisición falló");
        }
      } catch (error) {
        clearInterval(interval);
        addToast("error", String(error));
      }
    }, 1500);
    return () => clearInterval(interval);
  }, [analysisId, addToast]);

  const isActive = progress?.state === "imaging";
  const canStart = evidenceId.trim() !== "" && destPath.trim() !== "" && !isActive && !mutation.isPending;

  const handleCancel = async () => {
    if (!analysisId) return;
    try {
      await api.disk.cancel(analysisId);
      addToast("warning", "Cancelación solicitada; se elimina el artefacto parcial.");
    } catch (error) {
      addToast("error", String(error));
    }
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center gap-4">
        <div className="w-12 h-12 rounded-xl bg-info-muted flex items-center justify-center">
          <HardDrive className="w-6 h-6 text-info" aria-hidden="true" />
        </div>
        <div>
          <h1 className="text-heading font-bold">Adquisición de imagen</h1>
          <p className="text-body text-text-secondary">
            El formato elegido se ejecuta con su herramienta real; no se etiqueta una copia RAW como E01.
          </p>
        </div>
      </div>

      <div className="grid grid-cols-3 gap-6">
        <div className="card col-span-2 space-y-4">
          <div className="flex items-center gap-2">
            <Settings2 className="w-4 h-4 text-text-muted" aria-hidden="true" />
            <h2 className="text-small-heading font-semibold">Parámetros</h2>
          </div>

          <div>
            <label htmlFor="disk-evidence" className="block text-caption font-medium text-text-secondary mb-1">
              ID de evidencia registrada
            </label>
            <input
              id="disk-evidence"
              className="input-field w-full font-mono text-caption"
              value={evidenceId}
              onChange={(event) => setEvidenceId(event.target.value)}
              placeholder="UUID de la evidencia"
              disabled={isActive}
            />
          </div>

          <div>
            <label htmlFor="disk-dest" className="block text-caption font-medium text-text-secondary mb-1">
              Ruta absoluta de destino (en un directorio autorizado)
            </label>
            <input
              id="disk-dest"
              className="input-field w-full font-mono text-caption"
              value={destPath}
              onChange={(event) => setDestPath(event.target.value)}
              placeholder="/ruta/autorizada/evidencia.raw"
              disabled={isActive}
            />
          </div>

          <div>
            <label htmlFor="disk-format" className="block text-caption font-medium text-text-secondary mb-1">
              Formato de contenedor
            </label>
            <select
              id="disk-format"
              className="input-field w-full"
              value={format}
              onChange={(event) => setFormat(event.target.value as DiskImagingFormat)}
              disabled={isActive}
            >
              {formats.map((option) => (
                <option key={option.value} value={option.value}>
                  {option.label}
                </option>
              ))}
            </select>
            <p className="text-caption text-text-muted mt-1">
              {formats.find((option) => option.value === format)?.note}
            </p>
          </div>

          <div className="flex gap-3">
            <button
              className="btn-primary flex items-center gap-2"
              onClick={() => mutation.mutate()}
              disabled={!canStart}
            >
              <Play className="w-4 h-4" aria-hidden="true" />
              Iniciar adquisición
            </button>
            <button
              className="btn-secondary flex items-center gap-2"
              onClick={handleCancel}
              disabled={!isActive}
            >
              <Square className="w-4 h-4" aria-hidden="true" />
              Cancelar
            </button>
          </div>
        </div>

        <div className="card space-y-3">
          <div className="flex items-center gap-2">
            <Hash className="w-4 h-4 text-text-muted" aria-hidden="true" />
            <h2 className="text-small-heading font-semibold">Estado real</h2>
          </div>

          {!progress ? (
            <p className="text-caption text-text-muted">
              Sin adquisición en curso. No se muestran porcentajes ni hashes simulados.
            </p>
          ) : (
            <div className="space-y-3" aria-live="polite">
              <div className="flex items-center justify-between text-caption">
                <span className="text-text-secondary">{progress.message}</span>
                <span
                  className={cn(
                    "font-semibold",
                    progress.state === "completed" && "text-success",
                    progress.state === "failed" && "text-error",
                    progress.state === "imaging" && "text-info"
                  )}
                >
                  {progress.state}
                </span>
              </div>
              <div className="h-2 rounded-full bg-elevated overflow-hidden">
                <div
                  className="h-full bg-primary transition-all"
                  style={{ width: `${Math.min(100, Math.max(0, progress.percent))}%` }}
                />
              </div>
              <p className="text-caption text-text-muted">
                {formatBytes(progress.bytes_processed)}
                {progress.total_bytes ? ` / ${formatBytes(progress.total_bytes)}` : " (total desconocido)"}
              </p>
              {progress.error && (
                <p className="text-caption text-error bg-error-muted rounded-lg p-2" role="alert">
                  {progress.error}
                </p>
              )}
            </div>
          )}

          <div className="border-t border-border pt-3 flex gap-2 text-caption text-warning">
            <ShieldAlert className="w-4 h-4 shrink-0" aria-hidden="true" />
            <span>
              El destino debe estar dentro de FORENSATOR_WRITE_ROOTS o del directorio de datos de la app.
              El disco del sistema se detecta dinámicamente y se rechaza.
            </span>
          </div>
          <div className="flex gap-2 text-caption text-text-muted">
            <Info className="w-4 h-4 shrink-0" aria-hidden="true" />
            <span>
              Los manifiestos firmados requieren FORENSATOR_SIGNING_KEY. Sin clave se generan sin firma y
              se informa como tal.
            </span>
          </div>
        </div>
      </div>
    </div>
  );
}
