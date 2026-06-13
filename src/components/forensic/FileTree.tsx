import { useState, useCallback } from "react";
import { cn } from "@/lib/utils";
import {
  ChevronRight,
  ChevronDown,
  Folder,
  File,
  FileText,
  Image,
  Film,
  Music,
  Archive,
  Code,
  Database,
  Trash2,
  FileSearch,
  Hash,
  Copy,
  Download,
} from "lucide-react";
import type { SleuthKitFileEntry } from "@/lib/types";
import { formatBytes } from "@/lib/utils";

interface FileTreeProps {
  entries: SleuthKitFileEntry[];
  onFileSelect?: (entry: SleuthKitFileEntry) => void;
  onContextMenu?: (entry: SleuthKitFileEntry, position: { x: number; y: number }) => void;
  selectedPath?: string;
  className?: string;
}

function getFileIcon(entry: SleuthKitFileEntry) {
  if (entry.type === "directory") return Folder;
  if (entry.is_deleted) return Trash2;
  const ext = entry.name.split(".").pop()?.toLowerCase() ?? "";
  if (["jpg", "jpeg", "png", "gif", "bmp", "webp", "svg"].includes(ext)) return Image;
  if (["mp4", "avi", "mkv", "mov", "wmv"].includes(ext)) return Film;
  if (["mp3", "wav", "flac", "ogg", "aac"].includes(ext)) return Music;
  if (["zip", "rar", "7z", "tar", "gz"].includes(ext)) return Archive;
  if (["js", "ts", "py", "c", "cpp", "h", "java", "rs", "go"].includes(ext)) return Code;
  if (["db", "sqlite", "sql"].includes(ext)) return Database;
  if (["txt", "log", "md", "doc", "docx", "pdf"].includes(ext)) return FileText;
  return File;
}

function FileTreeNode({
  entry,
  depth,
  onFileSelect,
  onContextMenu,
  selectedPath,
}: {
  entry: SleuthKitFileEntry;
  depth: number;
  onFileSelect?: (entry: SleuthKitFileEntry) => void;
  onContextMenu?: (entry: SleuthKitFileEntry, position: { x: number; y: number }) => void;
  selectedPath?: string;
}) {
  const [expanded, setExpanded] = useState(false);
  const hasChildren = entry.type === "directory" && entry.children && entry.children.length > 0;
  const isSelected = selectedPath === entry.full_path;
  const Icon = getFileIcon(entry);

  const handleClick = useCallback(() => {
    if (entry.type === "directory") {
      setExpanded((prev) => !prev);
    }
    onFileSelect?.(entry);
  }, [entry, onFileSelect]);

  const handleContextMenu = useCallback(
    (e: React.MouseEvent) => {
      e.preventDefault();
      onContextMenu?.(entry, { x: e.clientX, y: e.clientY });
    },
    [entry, onContextMenu]
  );

  return (
    <div role="treeitem" aria-expanded={entry.type === "directory" ? expanded : undefined} aria-selected={isSelected}>
      <div
        className={cn(
          "flex items-center gap-1.5 py-1 px-2 cursor-pointer transition-colors text-caption group",
          isSelected ? "bg-primary-muted text-primary" : "hover:bg-elevated text-text-secondary hover:text-text-primary",
          entry.is_deleted && "opacity-60"
        )}
        style={{ paddingLeft: `${depth * 16 + 8}px` }}
        onClick={handleClick}
        onContextMenu={handleContextMenu}
        tabIndex={0}
        onKeyDown={(e) => {
          if (e.key === "Enter" || e.key === " ") {
            e.preventDefault();
            handleClick();
          }
          if (e.key === "ArrowRight" && entry.type === "directory" && !expanded) setExpanded(true);
          if (e.key === "ArrowLeft" && entry.type === "directory" && expanded) setExpanded(false);
        }}
      >
        {entry.type === "directory" ? (
          expanded ? (
            <ChevronDown className="w-3.5 h-3.5 shrink-0 text-text-muted" aria-hidden="true" />
          ) : (
            <ChevronRight className="w-3.5 h-3.5 shrink-0 text-text-muted" aria-hidden="true" />
          )
        ) : (
          <span className="w-3.5 shrink-0" />
        )}
        <Icon
          className={cn(
            "w-4 h-4 shrink-0",
            entry.type === "directory" ? "text-primary" : entry.is_deleted ? "text-error" : "text-text-muted"
          )}
          aria-hidden="true"
        />
        <span className="truncate flex-1">{entry.name}</span>
        {entry.type === "file" && (
          <span className="text-text-muted tabular-nums ml-auto shrink-0 font-mono">
            {formatBytes(entry.size_bytes)}
          </span>
        )}
        {entry.is_deleted && (
          <span className="badge-error text-[10px] px-1.5 py-0 shrink-0">Eliminado</span>
        )}
      </div>
      {expanded && hasChildren && (
        <div role="group">
          {entry.children!.map((child) => (
            <FileTreeNode
              key={`${child.inode}-${child.name}`}
              entry={child}
              depth={depth + 1}
              onFileSelect={onFileSelect}
              onContextMenu={onContextMenu}
              selectedPath={selectedPath}
            />
          ))}
        </div>
      )}
    </div>
  );
}

export function FileTree({ entries, onFileSelect, onContextMenu, selectedPath, className }: FileTreeProps) {
  return (
    <div className={cn("rounded-lg border border-border bg-surface overflow-hidden", className)} role="tree" aria-label="Arbol de archivos">
      <div className="max-h-96 overflow-y-auto">
        {entries.length === 0 ? (
          <p className="text-caption text-text-muted text-center py-8">Sin archivos</p>
        ) : (
          entries.map((entry) => (
            <FileTreeNode
              key={`${entry.inode}-${entry.name}`}
              entry={entry}
              depth={0}
              onFileSelect={onFileSelect}
              onContextMenu={onContextMenu}
              selectedPath={selectedPath}
            />
          ))
        )}
      </div>
    </div>
  );
}

interface FileContextMenuProps {
  entry: SleuthKitFileEntry;
  position: { x: number; y: number };
  onClose: () => void;
  onViewMetadata?: (entry: SleuthKitFileEntry) => void;
  onExtract?: (entry: SleuthKitFileEntry) => void;
  onCalculateHash?: (entry: SleuthKitFileEntry) => void;
  onExport?: (entry: SleuthKitFileEntry) => void;
}

export function FileContextMenu({
  entry,
  position,
  onClose,
  onViewMetadata,
  onExtract,
  onCalculateHash,
  onExport,
}: FileContextMenuProps) {
  const menuItems = [
    { icon: FileSearch, label: "Ver metadata", action: () => onViewMetadata?.(entry) },
    { icon: Download, label: "Extraer archivo", action: () => onExtract?.(entry) },
    { icon: Hash, label: "Calcular hash", action: () => onCalculateHash?.(entry) },
    { icon: Copy, label: "Copiar ruta", action: () => { navigator.clipboard.writeText(entry.full_path); onClose(); } },
    { icon: Download, label: "Exportar", action: () => onExport?.(entry) },
  ];

  return (
    <>
      <div className="fixed inset-0 z-50" onClick={onClose} aria-hidden="true" />
      <div
        className="fixed z-50 bg-elevated border border-border rounded-lg shadow-xl py-1 min-w-48 animate-fade-in"
        style={{ left: position.x, top: position.y }}
        role="menu"
        aria-label="Menu de archivo"
      >
        <div className="px-3 py-1.5 border-b border-border mb-1">
          <p className="text-caption font-medium text-text-primary truncate">{entry.name}</p>
          <p className="text-[10px] text-text-muted font-mono truncate">{entry.full_path}</p>
        </div>
        {menuItems.map((item) => (
          <button
            key={item.label}
            onClick={() => { item.action(); onClose(); }}
            className="w-full flex items-center gap-2 px-3 py-1.5 text-caption text-text-secondary hover:bg-border hover:text-text-primary transition-colors"
            role="menuitem"
          >
            <item.icon className="w-3.5 h-3.5" aria-hidden="true" />
            {item.label}
          </button>
        ))}
      </div>
    </>
  );
}
