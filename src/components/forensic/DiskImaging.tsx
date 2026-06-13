import { useState, useEffect, useRef } from "react";
import { useMutation } from "@tanstack/react-query";
import { api } from "@/lib/api";
import type { DiskImagingConfig, DiskImagingProgress, DiskImagingState, DiskImagingFormat, DiskImagingCompression, AnalysisResult } from "@/lib/types";
import { cn, formatBytes } from "@/lib/utils";
import {
  HardDrive,
  Play,
  Square,
  CheckCircle,
  XCircle,
  Shield,
  Settings2,
  FileOutput,
  Gauge,
  Clock,
  ArrowRight,
  Hash,
} from "lucide-react";
import { useToast } from "@/components/ui/Toast";

const formatOptions: { value: DiskImagingFormat; label: string; desc: string }[] = [
  { value: "raw", label: "Raw (dd)", desc: "Imagen bit-a-bit sin comprimir" },
  { value: "e01", label: "E01 (Expert Witness)", desc: "Formato EnCase con metadatos" },
  { value: "aff4", label: "AFF4", desc: "Advanced Forensic Format" },
  { value: "raw_split", label: "Raw Split", desc: "Dividido en partes de 2GB" },
];

const compressionOptions: { value: DiskImagingCompression; label: string }[] = [
  { value: "none", label: "Sin compresión" },
  { value: "gzip", label: "gzip" },
  { value: "bzip2", label: "bzip2" },
  { value: "lz4", label: "LZ4 (rápido)" },
  { value: "zstd", label: "Zstandard" },
];

const stateLabels: Record<DiskImagingState, string> = {
  idle: "Inactivo",
  configuring: "Configurando",
  imaging: "Adquiriendo imagen",
  verifying: "Verificando hashes",
  completed: "Completado",
  failed: "Error",
};

const stateColors: Record<DiskImagingState, string> = {
  idle: "text-text-muted",
  configuring: "text-info",
  imaging: "text-primary",
  verifying: "text-warning",
  completed: "text-success",
  failed: "text-error",
};

export default function DiskImaging() {
  const { addToast } = useToast();
  const logRef = useRef<HTMLDivElement>(null);

  const [config, setConfig] = useState<DiskImagingConfig>({
    source_device: "/dev/sdc1",
    dest_path: "/forensics/images/evidence.raw",
    format: "raw",
    compression: "none",
    verify_hashes: true,
    block_size: 4096,
  });

  const [progress, setProgress] = useState<DiskImagingProgress | null>(null);
  const [jobId, setJobId] = useState<string | null>(null);

  const mutation = useMutation<AnalysisResult, Error, DiskImagingConfig>({
    mutationFn: (cfg: DiskImagingConfig) => api.diskImaging.start(cfg),
    onSuccess: (data: AnalysisResult) => {
      setJobId(data.analysis_id);
      addToast("success", "Adquisición iniciada correctamente");
    },
    onError: (err: Error) => {
      addToast("error", err.message);
    },
  });

  useEffect(() => {
    if (!jobId) return;
    const interval = setInterval(async () => {
      try {
        const p = await api.diskImaging.getProgress(jobId);
        setProgress(p);
        if (p.state === "completed" || p.state === "failed") {
          clearInterval(interval);
          if (p.state === "completed") {
            addToast("success", "Adquisición completada correctamente");
          } else {
            addToast("error", p.error_message ?? "Error en la adquisición");
          }
        }
      } catch {
        // silent
      }
    }, 1000);
    return () => clearInterval(interval);
  }, [jobId, addToast]);

  useEffect(() => {
    if (logRef.current) {
      logRef.current.scrollTop = logRef.current.scrollHeight;
    }
  }, [progress?.log_entries]);

  const currentState: DiskImagingState = progress?.state ?? (mutation.isPending ? "configuring" : "idle");
  const isActive = currentState === "imaging" || currentState === "verifying" || currentState === "configuring";

  const handleCancel = async () => {
    if (jobId) {
      try {
        await api.diskImaging.cancel(jobId);
        addToast("warning", "Adquisición cancelada");
      } catch {
        addToast("error", "Error al cancelar");
      }
    }
  };

  const formatETA = (seconds: number): string => {
    if (seconds <= 0) return "—";
    const h = Math.floor(seconds / 3600);
    const m = Math.floor((seconds % 3600) / 60);
    const s = Math.floor(seconds % 60);
    if (h > 0) return `${h}h ${m}m ${s}s`;
    if (m > 0) return `${m}m ${s}s`;
    return `${s}s`;
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center gap-4">
        <div className="w-12 h-12 rounded-xl bg-info-muted flex items-center justify-center">
          <HardDrive className="w-6 h-6 text-info" aria-hidden="true" />
        </div>
        <div>
          <h1 className="text-heading font-bold">Disk Imaging</h1>
          <p className="text-body text-text-secondary">
            Adquisición forense bit-a-bit con verificación de integridad
          </p>
        </div>
        <div className="ml-auto">
          <span className={cn("badge text-caption font-medium", stateColors[currentState])}>
            {stateLabels[currentState]}
          </span>
        </div>
      </div>

      <div className="grid grid-cols-2 gap-6">
        <div className="card space-y-4">
          <div className="flex items-center gap-2">
            <Settings2 className="w-4 h-4 text-text-muted" aria-hidden="true" />
            <h2 className="text-small-heading font-semibold">Configuración</h2>
          </div>

          <div>
            <label htmlFor="di-source" className="block text-caption font-medium text-text-secondary mb-1">
              Dispositivo origen
            </label>
            <input
              id="di-source"
              type="text"
              className="input-field w-full font-mono text-caption"
              value={config.source_device}
              onChange={(e) => setConfig({ ...config, source_device: e.target.value })}
              disabled={isActive}
              placeholder="/dev/sdX"
            />
          </div>

          <div>
            <label htmlFor="di-dest" className="block text-caption font-medium text-text-secondary mb-1">
              Archivo destino
            </label>
            <input
              id="di-dest"
              type="text"
              className="input-field w-full font-mono text-caption"
              value={config.dest_path}
              onChange={(e) => setConfig({ ...config, dest_path: e.target.value })}
              disabled={isActive}
            />
          </div>

          <div>
            <label className="block text-caption font-medium text-text-secondary mb-2">Formato de imagen</label>
            <div className="grid grid-cols-2 gap-2">
              {formatOptions.map((f) => (
                <button
                  key={f.value}
                  onClick={() => !isActive && setConfig({ ...config, format: f.value })}
                  disabled={isActive}
                  className={cn(
                    "p-2.5 rounded-lg border text-left transition-colors",
                    config.format === f.value
                      ? "border-primary bg-primary-muted"
                      : "border-border bg-elevated hover:border-text-muted"
                  )}
                >
                  <p className="text-caption font-medium text-text-primary">{f.label}</p>
                  <p className="text-caption text-text-muted mt-0.5" style={{ fontSize: "11px" }}>{f.desc}</p>
                </button>
              ))}
            </div>
          </div>

          <div>
            <label htmlFor="di-compression" className="block text-caption font-medium text-text-secondary mb-1">
              Compresión
            </label>
            <select
              id="di-compression"
              className="input-field w-full"
              value={config.compression}
              onChange={(e) => setConfig({ ...config, compression: e.target.value as DiskImagingCompression })}
              disabled={isActive}
            >
              {compressionOptions.map((c) => (
                <option key={c.value} value={c.value}>{c.label}</option>
              ))}
            </select>
          </div>

          <div className="flex items-center gap-3">
            <input
              id="di-verify"
              type="checkbox"
              checked={config.verify_hashes}
              onChange={(e) => setConfig({ ...config, verify_hashes: e.target.checked })}
              disabled={isActive}
              className="w-4 h-4 rounded border-border accent-primary"
            />
            <label htmlFor="di-verify" className="text-caption text-text-secondary">
              Verificar integridad post-imagen (SHA-256 + MD5)
            </label>
          </div>

          <div className="flex gap-3">
            {!isActive ? (
              <button
                onClick={() => mutation.mutate(config)}
                disabled={!config.source_device || !config.dest_path}
                className="btn-primary flex-1 flex items-center justify-center gap-2 disabled:opacity-50"
              >
                <Play className="w-4 h-4" aria-hidden="true" />
                Iniciar Adquisición
              </button>
            ) : (
              <button
                onClick={handleCancel}
                className="btn-danger flex-1 flex items-center justify-center gap-2"
              >
                <Square className="w-4 h-4" aria-hidden="true" />
                Cancelar
              </button>
            )}
          </div>
        </div>

        <div className="space-y-4">
          {(currentState === "imaging" || currentState === "verifying") && progress && (
            <div className="card space-y-4">
              <div className="flex items-center justify-between">
                <h2 className="text-small-heading font-semibold flex items-center gap-2">
                  <Gauge className="w-4 h-4 text-primary" aria-hidden="true" />
                  Progreso
                </h2>
                <span className="text-title font-bold text-primary">
                  {progress.percentage.toFixed(1)}%
                </span>
              </div>

              <div className="space-y-2">
                <div className="w-full bg-elevated rounded-full h-3 overflow-hidden">
                  <div
                    className={cn(
                      "h-full rounded-full transition-all duration-500",
                      currentState === "verifying" ? "bg-warning" : "bg-primary"
                    )}
                    style={{ width: `${progress.percentage}%` }}
                    role="progressbar"
                    aria-valuenow={progress.percentage}
                    aria-valuemin={0}
                    aria-valuemax={100}
                    aria-label={`Progreso: ${progress.percentage.toFixed(1)}%`}
                  />
                </div>
                <div className="flex justify-between text-caption text-text-muted">
                  <span>{formatBytes(progress.bytes_processed)}</span>
                  <span>{formatBytes(progress.total_bytes)}</span>
                </div>
              </div>

              <div className="grid grid-cols-3 gap-3">
                <div className="bg-base rounded-lg p-3 text-center">
                  <Gauge className="w-4 h-4 text-info mx-auto mb-1" aria-hidden="true" />
                  <p className="text-caption font-bold text-text-primary">{progress.speed_mbps.toFixed(1)} MB/s</p>
                  <p className="text-caption text-text-muted">Velocidad</p>
                </div>
                <div className="bg-base rounded-lg p-3 text-center">
                  <Clock className="w-4 h-4 text-warning mx-auto mb-1" aria-hidden="true" />
                  <p className="text-caption font-bold text-text-primary">{formatETA(progress.eta_seconds)}</p>
                  <p className="text-caption text-text-muted">Tiempo restante</p>
                </div>
                <div className="bg-base rounded-lg p-3 text-center">
                  <FileOutput className="w-4 h-4 text-success mx-auto mb-1" aria-hidden="true" />
                  <p className="text-caption font-bold text-text-primary">{formatBytes(progress.bytes_processed)}</p>
                  <p className="text-caption text-text-muted">Procesados</p>
                </div>
              </div>
            </div>
          )}

          {currentState === "completed" && progress && (
            <div className="card space-y-4">
              <div className="flex items-center gap-2 text-success">
                <CheckCircle className="w-5 h-5" aria-hidden="true" />
                <h2 className="text-small-heading font-semibold">Adquisición Completada</h2>
              </div>

              {progress.hashes_match !== null && (
                <div className={cn(
                  "flex items-center gap-3 p-3 rounded-lg",
                  progress.hashes_match ? "bg-success-muted" : "bg-error-muted"
                )}>
                  <Shield className={cn("w-5 h-5", progress.hashes_match ? "text-success" : "text-error")} aria-hidden="true" />
                  <div>
                    <p className={cn("text-caption font-medium", progress.hashes_match ? "text-success" : "text-error")}>
                      {progress.hashes_match ? "Integridad verificada — Hashes coinciden" : "INTEGRIDAD COMPROMETIDA — Hashes NO coinciden"}
                    </p>
                  </div>
                </div>
              )}

              <div className="bg-base rounded-lg p-3 space-y-2 text-caption">
                {progress.source_hash_sha256 && (
                  <>
                    <div className="flex items-center gap-2 mb-1">
                      <Hash className="w-3 h-3 text-text-muted" aria-hidden="true" />
                      <span className="text-text-muted font-medium">SHA-256 (origen)</span>
                    </div>
                    <code className="block font-mono text-text-secondary break-all text-caption" style={{ fontSize: "11px" }}>
                      {progress.source_hash_sha256}
                    </code>
                  </>
                )}
                {progress.source_hash_md5 && (
                  <>
                    <div className="flex items-center gap-2 mb-1 mt-2">
                      <Hash className="w-3 h-3 text-text-muted" aria-hidden="true" />
                      <span className="text-text-muted font-medium">MD5 (origen)</span>
                    </div>
                    <code className="block font-mono text-text-secondary break-all text-caption" style={{ fontSize: "11px" }}>
                      {progress.source_hash_md5}
                    </code>
                  </>
                )}
                {progress.dest_hash_sha256 && (
                  <>
                    <div className="flex items-center gap-2 mb-1 mt-2">
                      <Hash className="w-3 h-3 text-text-muted" aria-hidden="true" />
                      <span className="text-text-muted font-medium">SHA-256 (destino)</span>
                    </div>
                    <code className="block font-mono text-text-secondary break-all text-caption" style={{ fontSize: "11px" }}>
                      {progress.dest_hash_sha256}
                    </code>
                  </>
                )}
              </div>
            </div>
          )}

          {currentState === "failed" && progress && (
            <div className="card space-y-3">
              <div className="flex items-center gap-2 text-error">
                <XCircle className="w-5 h-5" aria-hidden="true" />
                <h2 className="text-small-heading font-semibold">Error en la Adquisición</h2>
              </div>
              <div className="bg-base rounded-lg p-3">
                <p className="text-caption text-error">{progress.error_message}</p>
              </div>
            </div>
          )}

          {currentState === "idle" && (
            <div className="card flex flex-col items-center justify-center py-12 text-center">
              <div className="w-16 h-16 rounded-2xl bg-elevated flex items-center justify-center mb-4">
                <HardDrive className="w-8 h-8 text-text-muted" strokeWidth={1.5} aria-hidden="true" />
              </div>
              <h3 className="text-small-heading font-semibold text-text-primary mb-1">
                Listo para adquisición
              </h3>
              <p className="text-body text-text-secondary max-w-sm">
                Configure los parámetros y ejecute la adquisición forense del dispositivo
              </p>
            </div>
          )}

          <div className="card">
            <h2 className="text-small-heading font-semibold mb-3 flex items-center gap-2">
              <ArrowRight className="w-4 h-4 text-text-muted" aria-hidden="true" />
              Log de Operación
            </h2>
            <div
              ref={logRef}
              className="bg-base rounded-lg p-3 h-48 overflow-y-auto font-mono text-caption"
              role="log"
              aria-label="Log de operación de disk imaging"
            >
              {progress && progress.log_entries.length > 0 ? (
                progress.log_entries.map((entry, i) => (
                  <p key={i} className="text-text-secondary py-0.5">{entry}</p>
                ))
              ) : (
                <p className="text-text-muted">Sin registros de operación</p>
              )}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
