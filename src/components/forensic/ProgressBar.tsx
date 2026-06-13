import { cn } from "@/lib/utils";

interface ProgressBarProps {
  percentage: number;
  label?: string;
  showPercentage?: boolean;
  size?: "sm" | "md" | "lg";
  variant?: "default" | "success" | "warning" | "error";
  animated?: boolean;
  className?: string;
}

const variantColors: Record<string, string> = {
  default: "bg-primary",
  success: "bg-success",
  warning: "bg-warning",
  error: "bg-error",
};

const sizeHeights: Record<string, string> = {
  sm: "h-1.5",
  md: "h-2",
  lg: "h-3",
};

export function ProgressBar({
  percentage,
  label,
  showPercentage = true,
  size = "md",
  variant = "default",
  animated = true,
  className,
}: ProgressBarProps) {
  const clamped = Math.max(0, Math.min(100, percentage));

  return (
    <div className={cn("w-full", className)} role="progressbar" aria-valuenow={clamped} aria-valuemin={0} aria-valuemax={100} aria-label={label ?? "Progreso"}>
      {(label || showPercentage) && (
        <div className="flex items-center justify-between mb-1.5">
          {label && <span className="text-caption text-text-secondary">{label}</span>}
          {showPercentage && (
            <span className="text-caption font-medium text-text-primary tabular-nums">{clamped}%</span>
          )}
        </div>
      )}
      <div className={cn("w-full rounded-full bg-elevated overflow-hidden", sizeHeights[size])}>
        <div
          className={cn(
            "h-full rounded-full transition-all duration-300 ease-out",
            variantColors[variant],
            animated && clamped > 0 && clamped < 100 && "animate-pulse-slow"
          )}
          style={{ width: `${clamped}%` }}
        />
      </div>
    </div>
  );
}

interface ProgressBarDetailedProps {
  percentage: number;
  bytesProcessed: number;
  totalBytes: number;
  speedMbps: number;
  etaSeconds: number;
  phase?: string;
}

function formatBytes(bytes: number): string {
  if (bytes === 0) return "0 B";
  const k = 1024;
  const sizes = ["B", "KB", "MB", "GB", "TB"];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + " " + sizes[i];
}

function formatEta(seconds: number): string {
  if (seconds <= 0) return "--";
  if (seconds < 60) return `${seconds} seg`;
  const min = Math.floor(seconds / 60);
  const sec = seconds % 60;
  if (min < 60) return `${min} min ${sec} seg`;
  const hrs = Math.floor(min / 60);
  const remMin = min % 60;
  return `${hrs}h ${remMin} min`;
}

export function ProgressBarDetailed({
  percentage,
  bytesProcessed,
  totalBytes,
  speedMbps,
  etaSeconds,
  phase,
}: ProgressBarDetailedProps) {
  return (
    <div className="space-y-3">
      <ProgressBar percentage={percentage} label={phase} />
      <div className="flex items-center justify-between text-caption">
        <span className="text-text-secondary font-mono tabular-nums">
          {formatBytes(bytesProcessed)} / {formatBytes(totalBytes)}
        </span>
        <div className="flex items-center gap-4">
          <span className="text-text-muted">
            <span className="text-text-secondary font-mono tabular-nums">{speedMbps.toFixed(1)}</span> MB/s
          </span>
          <span className="text-text-muted">
            ETA: <span className="text-text-secondary font-mono tabular-nums">{formatEta(etaSeconds)}</span>
          </span>
        </div>
      </div>
    </div>
  );
}
