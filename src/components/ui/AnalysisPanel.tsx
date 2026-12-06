import type { LucideIcon } from "lucide-react";
import { Loader2, CheckCircle, XCircle } from "lucide-react";
import type { AnalysisResult } from "@/lib/types";
import { cn } from "@/lib/utils";
import { EmptyState } from "./EmptyState";
import type { AnalysisState } from "@/hooks/useAnalysis";

interface AnalysisPanelProps {
  estado: AnalysisState;
  data: AnalysisResult | undefined;
  error: Error | null;
  icon: LucideIcon;
  iconColor: string;
  title: string;
  idleDescription: string;
  runningDescription: string;
  extraInfo?: { label: string; value: string }[];
}

export function AnalysisPanel({
  estado,
  data,
  error,
  icon: Icon,
  iconColor,
  title,
  idleDescription,
  runningDescription,
  extraInfo,
}: AnalysisPanelProps) {
  return (
    <div className="card space-y-4">
      <h2 className="text-small-heading font-semibold">{title}</h2>
      {estado === "idle" && (
        <EmptyState icon={Icon} title="Listo" description={idleDescription} />
      )}
      {estado === "running" && (
        <div className="flex items-center gap-3 py-12 justify-center">
          <Loader2 className={`w-8 h-8 ${iconColor} animate-spin`} aria-hidden="true" />
          <div>
            <p className="text-body font-medium text-text-primary">Operacion en progreso</p>
            <p className="text-caption text-text-secondary">{runningDescription}</p>
          </div>
        </div>
      )}
      {estado === "done" && data && (
        <div className="space-y-3">
          <div className={cn("flex items-center gap-2", data.status === "running" ? "text-info" : "text-success")}>
            {data.status === "running" ? (
              <Loader2 className="w-5 h-5 animate-spin" aria-hidden="true" />
            ) : (
              <CheckCircle className="w-5 h-5" aria-hidden="true" />
            )}
            <span className="text-body font-medium">
              {data.status === "running" ? "Operacion iniciada" : "Operacion completada"}
            </span>
          </div>
          <div className="bg-base rounded-lg p-3 space-y-2 text-caption">
            <div className="flex justify-between">
              <span className="text-text-muted">ID Analisis</span>
              <code className="font-mono text-text-secondary tracking-wide">{data.analysis_id}</code>
            </div>
            <div className="flex justify-between">
              <span className="text-text-muted">Modulo</span>
              <span className="text-text-secondary">{data.module}</span>
            </div>
            <div className="flex justify-between">
              <span className="text-text-muted">Estado</span>
              <span className="text-success font-medium">{data.status.toUpperCase()}</span>
            </div>
            {extraInfo?.map((info) => (
              <div key={info.label} className="flex justify-between">
                <span className="text-text-muted">{info.label}</span>
                <span className="text-text-secondary">{info.value}</span>
              </div>
            ))}
          </div>
          <div className="bg-base rounded-lg p-3">
            <p className="text-caption text-text-secondary">{data.message}</p>
          </div>
        </div>
      )}
      {estado === "failed" && (
        <div className="space-y-3">
          <div className="flex items-center gap-2 text-error">
            <XCircle className="w-5 h-5" aria-hidden="true" />
            <span className="text-body font-medium">Error en la operacion</span>
          </div>
          <div className="bg-base rounded-lg p-3">
            <p className="text-caption text-error">{error?.message ?? String(error)}</p>
          </div>
        </div>
      )}
    </div>
  );
}
