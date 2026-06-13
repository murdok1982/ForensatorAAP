import type { LucideIcon } from "lucide-react";
import { cn } from "@/lib/utils";

interface EmptyStateProps {
  icon: LucideIcon;
  title: string;
  description: string;
  action?: {
    label: string;
    onClick: () => void;
  };
  secondaryAction?: {
    label: string;
    onClick: () => void;
  };
  className?: string;
}

export function EmptyState({ icon: Icon, title, description, action, secondaryAction, className }: EmptyStateProps) {
  return (
    <div
      className={cn("flex flex-col items-center justify-center py-16 text-center", className)}
      role="status"
      aria-label={title}
    >
      <div className="w-16 h-16 rounded-2xl bg-elevated flex items-center justify-center mb-4">
        <Icon className="w-8 h-8 text-text-muted" strokeWidth={1.5} />
      </div>
      <h3 className="text-small-heading font-semibold text-text-primary mb-1">{title}</h3>
      <p className="text-body text-text-secondary max-w-sm mb-6">{description}</p>
      <div className="flex items-center gap-3">
        {action && (
          <button onClick={action.onClick} className="btn-primary flex items-center gap-2">
            {action.label}
          </button>
        )}
        {secondaryAction && (
          <button onClick={secondaryAction.onClick} className="btn-secondary flex items-center gap-2">
            {secondaryAction.label}
          </button>
        )}
      </div>
    </div>
  );
}
