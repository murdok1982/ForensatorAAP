import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export function formatBytes(bytes: number | null | undefined): string {
  if (bytes === null || bytes === undefined) return "—";
  if (bytes === 0) return "0 B";
  const k = 1024;
  const sizes = ["B", "KB", "MB", "GB", "TB"];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + " " + sizes[i];
}

export function formatDate(date: string): string {
  return new Date(date).toLocaleDateString("es-ES", {
    year: "numeric",
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function truncateHash(hash: string, len = 16): string {
  if (hash.length <= len) return hash;
  return hash.slice(0, len) + "...";
}

export function getStatusColor(status: string): string {
  switch (status) {
    case "open":
      return "badge-info";
    case "in_progress":
      return "badge-warning";
    case "completed":
      return "badge-success";
    case "closed":
      return "badge-primary";
    case "failed":
      return "badge-error";
    case "pending":
      return "badge-warning";
    case "running":
      return "badge-info";
    default:
      return "badge-info";
  }
}

export function getPriorityColor(priority: string | null | undefined): string {
  switch (priority) {
    case "critical":
      return "text-error";
    case "high":
      return "text-warning";
    case "medium":
      return "text-info";
    case "low":
      return "text-success";
    default:
      return "text-text-secondary";
  }
}
