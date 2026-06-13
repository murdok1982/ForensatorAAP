import { cn } from "@/lib/utils";

interface SkeletonProps {
  className?: string;
}

export function Skeleton({ className }: SkeletonProps) {
  return (
    <div
      className={cn("animate-shimmer rounded-lg bg-gradient-to-r from-elevated via-border to-elevated bg-[length:200%_100%]", className)}
      aria-hidden="true"
    />
  );
}

export function SkeletonCard() {
  return (
    <div className="card space-y-4" aria-busy="true" aria-label="Cargando...">
      <div className="flex items-center gap-4">
        <Skeleton className="h-12 w-12 rounded-xl" />
        <div className="flex-1 space-y-2">
          <Skeleton className="h-4 w-24" />
          <Skeleton className="h-3 w-16" />
        </div>
      </div>
    </div>
  );
}

export function SkeletonTableRow() {
  return (
    <div className="card flex items-center justify-between" aria-busy="true">
      <div className="flex items-center gap-4">
        <Skeleton className="h-10 w-10 rounded-lg" />
        <div className="space-y-2">
          <div className="flex items-center gap-2">
            <Skeleton className="h-4 w-28" />
            <Skeleton className="h-5 w-16 rounded-full" />
          </div>
          <Skeleton className="h-4 w-48" />
          <Skeleton className="h-3 w-64" />
        </div>
      </div>
      <div className="flex items-center gap-4">
        <div className="space-y-1">
          <Skeleton className="h-3 w-14 ml-auto" />
          <Skeleton className="h-3 w-20" />
        </div>
        <Skeleton className="h-6 w-12 rounded" />
      </div>
    </div>
  );
}

export function SkeletonStatGrid({ count = 4 }: { count?: number }) {
  return (
    <div className="grid grid-cols-4 gap-4" role="status" aria-label="Cargando estadisticas">
      {Array.from({ length: count }, (_, i) => (
        <SkeletonCard key={i} />
      ))}
    </div>
  );
}

export function SkeletonTableRows({ count = 6 }: { count?: number }) {
  return (
    <div className="space-y-2" role="status" aria-label="Cargando datos">
      {Array.from({ length: count }, (_, i) => (
        <SkeletonTableRow key={i} />
      ))}
    </div>
  );
}
