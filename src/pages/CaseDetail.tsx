import { useParams, Link } from "react-router-dom";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "@/lib/api";
import type { Case, Evidence, CustodyRecord } from "@/lib/types";
import { useEffect, useState } from "react";
import { useCaseStore } from "@/stores/caseStore";
import { cn, getStatusColor, getPriorityColor, formatDate, formatBytes } from "@/lib/utils";
import { Skeleton, SkeletonTableRows } from "@/components/ui/Skeleton";
import { EmptyState } from "@/components/ui/EmptyState";
import { useCopyToClipboard } from "@/hooks/useCopyToClipboard";
import { useToast } from "@/components/ui/Toast";
import {
  ArrowLeft,
  HardDrive,
  Smartphone,
  Cpu,
  Network,
  FileText,
  CircuitBoard,
  Copy,
  Check,
  Shield,
  Clock,
  CheckCircle,
  Plus,
} from "lucide-react";

const typeIcons: Record<string, typeof HardDrive> = {
  disk: HardDrive,
  mobile: Smartphone,
  memory: Cpu,
  network: Network,
  firmware: CircuitBoard,
};

export default function CaseDetail() {
  const { id } = useParams<{ id: string }>();
  const setActiveCase = useCaseStore((s) => s.setActiveCase);
  const queryClient = useQueryClient();
  const { addToast } = useToast();
  const [showEvidenceForm, setShowEvidenceForm] = useState(false);
  const [sourcePath, setSourcePath] = useState("");
  const [sourceType, setSourceType] = useState("disk");
  const [itemNumber, setItemNumber] = useState("");
  const [description, setDescription] = useState("");

  const addEvidence = useMutation({
    mutationFn: () =>
      api.evidence.add(id!, sourcePath.trim(), sourceType, description.trim(), itemNumber.trim() || undefined),
    onSuccess: async (evidence) => {
      addToast("success", `Evidencia ${evidence.item_number} registrada con SHA-256.`);
      setShowEvidenceForm(false);
      setSourcePath("");
      setItemNumber("");
      setDescription("");
      await queryClient.invalidateQueries({ queryKey: ["evidences", id] });
    },
    onError: (error) => addToast("error", String(error)),
  });

  const { data: caseData, isLoading: caseLoading } = useQuery<Case>({
    queryKey: ["case", id],
    queryFn: () => api.cases.get(id!),
    enabled: !!id,
  });

  const { data: evidences, isLoading: evidencesLoading } = useQuery<Evidence[]>({
    queryKey: ["evidences", id],
    queryFn: () => api.evidence.list(id!),
    enabled: !!id,
  });

  useEffect(() => {
    if (caseData) setActiveCase(caseData);
    return () => setActiveCase(null);
  }, [caseData, setActiveCase]);

  if (caseLoading || !caseData) {
    return (
      <div className="space-y-6" aria-busy="true" aria-label="Cargando detalle del caso">
        <div className="flex items-center gap-4">
          <Skeleton className="w-5 h-5 rounded" />
          <div className="space-y-2">
            <Skeleton className="h-6 w-64" />
            <Skeleton className="h-4 w-48" />
          </div>
        </div>
        <div className="card space-y-4">
          <Skeleton className="h-5 w-32" />
          <Skeleton className="h-4 w-full" />
          <div className="grid grid-cols-3 gap-4 pt-4 border-t border-border">
            <Skeleton className="h-10 w-full" />
            <Skeleton className="h-10 w-full" />
            <Skeleton className="h-10 w-full" />
          </div>
        </div>
        <Skeleton className="h-5 w-28" />
        <SkeletonTableRows count={3} />
      </div>
    );
  }

  return (
    <div className="space-y-6">
      <nav aria-label="Migas de pan" className="flex items-center gap-2 text-caption">
        <Link to="/cases" className="text-text-secondary hover:text-text-primary transition-colors">
          Casos
        </Link>
        <span className="text-text-muted" aria-hidden="true">/</span>
        <span className="text-text-primary font-medium" aria-current="page">{caseData.case_number}</span>
      </nav>

      <div className="flex items-center gap-4">
        <Link to="/cases" className="text-text-muted hover:text-text-primary" aria-label="Volver a casos">
          <ArrowLeft className="w-5 h-5" />
        </Link>
        <div className="flex-1">
          <div className="flex items-center gap-2">
            <h1 className="text-heading font-bold">{caseData.case_number}</h1>
            <span className={getStatusColor(caseData.status)}>{caseData.status.replace("_", " ")}</span>
            <span className={cn("text-caption font-medium", getPriorityColor(caseData.priority))}>
              {(caseData.priority ?? "medium").toUpperCase()}
            </span>
          </div>
          <p className="text-body text-text-secondary">{caseData.title}</p>
        </div>
      </div>

      <div className="card">
        <h2 className="text-small-heading font-semibold mb-2">Descripcion</h2>
        <p className="text-body text-text-secondary">{caseData.description}</p>
        <div className="grid grid-cols-3 gap-4 mt-4 pt-4 border-t border-border">
          <div>
            <p className="text-caption text-text-muted">Creado</p>
            <p className="text-body font-medium">{formatDate(caseData.created_at)}</p>
          </div>
          <div>
            <p className="text-caption text-text-muted">Actualizado</p>
            <p className="text-body font-medium">{formatDate(caseData.updated_at)}</p>
          </div>
          <div>
            <p className="text-caption text-text-muted">Evidencias</p>
            <p className="text-body font-medium">{evidences?.length || 0}</p>
          </div>
        </div>
      </div>

      <div>
        <div className="flex items-center justify-between mb-3">
          <h2 className="text-small-heading font-semibold">Evidencias</h2>
          <button
            className="btn-secondary flex items-center gap-2 text-caption"
            onClick={() => setShowEvidenceForm((value) => !value)}
          >
            <Plus className="w-4 h-4" aria-hidden="true" />
            Registrar evidencia
          </button>
        </div>
        {showEvidenceForm && (
          <form
            className="card mb-3 space-y-3"
            onSubmit={(event) => {
              event.preventDefault();
              addEvidence.mutate();
            }}
          >
            <h3 className="text-small-heading font-semibold">Registrar evidencia existente</h3>
            <p className="text-caption text-text-muted">
              Se calcula SHA-256/SHA-512/MD5 de la ruta indicada. La ruta debe ser absoluta y accesible.
            </p>
            <div>
              <label htmlFor="evidence-path" className="block text-caption font-medium text-text-secondary mb-1">Ruta absoluta de origen</label>
              <input id="evidence-path" className="input-field w-full font-mono text-caption" value={sourcePath} onChange={(event) => setSourcePath(event.target.value)} required />
            </div>
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label htmlFor="evidence-type" className="block text-caption font-medium text-text-secondary mb-1">Tipo</label>
                <select id="evidence-type" className="input-field w-full" value={sourceType} onChange={(event) => setSourceType(event.target.value)}>
                  <option value="disk">Disco / imagen</option>
                  <option value="mobile">Móvil</option>
                  <option value="memory">Memoria</option>
                  <option value="network">Red</option>
                  <option value="firmware">Firmware</option>
                  <option value="file">Archivo</option>
                  <option value="other">Otro</option>
                </select>
              </div>
              <div>
                <label htmlFor="evidence-item" className="block text-caption font-medium text-text-secondary mb-1">Número de item (opcional)</label>
                <input id="evidence-item" className="input-field w-full" value={itemNumber} onChange={(event) => setItemNumber(event.target.value)} placeholder="auto" />
              </div>
            </div>
            <div>
              <label htmlFor="evidence-description" className="block text-caption font-medium text-text-secondary mb-1">Descripción</label>
              <input id="evidence-description" className="input-field w-full" value={description} onChange={(event) => setDescription(event.target.value)} />
            </div>
            <div className="flex gap-2">
              <button type="submit" className="btn-primary" disabled={addEvidence.isPending || sourcePath.trim() === ""}>
                {addEvidence.isPending ? "Calculando hashes..." : "Registrar"}
              </button>
              <button type="button" className="btn-secondary" onClick={() => setShowEvidenceForm(false)}>Cancelar</button>
            </div>
          </form>
        )}
        {evidencesLoading ? (
          <SkeletonTableRows count={3} />
        ) : !evidences || evidences.length === 0 ? (
          <EmptyState
            icon={Shield}
            title="No hay evidencias registradas"
            description="Adquiera una nueva evidencia para comenzar el analisis forense"
            action={{ label: "Registrar evidencia", onClick: () => setShowEvidenceForm(true) }}
          />
        ) : (
          <div className="space-y-3" role="list" aria-label="Lista de evidencias">
            {evidences.map((ev: Evidence) => (
              <EvidenceCard key={ev.id} evidence={ev} />
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

function EvidenceCard({ evidence }: { evidence: Evidence }) {
  const Icon = typeIcons[evidence.source_type] || FileText;
  const { data: custody } = useQuery<CustodyRecord[]>({
    queryKey: ["custody", evidence.id],
    queryFn: () => api.reports.getCustodyChain(evidence.id),
  });

  return <HashCopyCard evidence={evidence} Icon={Icon} custody={custody} />;
}

function HashCopyCard({
  evidence,
  Icon,
  custody,
}: {
  evidence: Evidence;
  Icon: typeof HardDrive;
  custody: CustodyRecord[] | undefined;
}) {
  const { copiedKey, copy } = useCopyToClipboard();

  return (
    <div className="card" role="listitem">
      <div className="flex items-start justify-between">
        <div className="flex items-center gap-3">
          <div className="w-10 h-10 rounded-lg bg-elevated flex items-center justify-center">
            <Icon className="w-5 h-5 text-primary" aria-hidden="true" />
          </div>
          <div>
            <div className="flex items-center gap-2">
              <span className="text-body font-mono font-medium">{evidence.item_number}</span>
              <span className="badge-info">{evidence.source_type}</span>
            </div>
            <p className="text-body text-text-secondary mt-0.5">{evidence.description}</p>
          </div>
        </div>
        <div className="text-right">
          <p className="text-caption text-text-muted">{formatBytes(evidence.size_bytes)}</p>
          <p className="text-caption text-text-muted">{formatDate(evidence.acquired_at)}</p>
        </div>
      </div>

      <div className="grid grid-cols-2 gap-3 mt-4 pt-4 border-t border-border">
        <div>
          <p className="text-caption text-text-muted mb-1">SHA-256</p>
          <div className="flex items-center gap-2">
            <code className="text-caption font-mono text-text-secondary bg-elevated px-2 py-1 rounded flex-1 truncate tracking-wide">
              {evidence.sha256_hash}
            </code>
            <button
              onClick={() => copy(evidence.sha256_hash, "SHA-256")}
              className="text-text-muted hover:text-primary transition-colors shrink-0"
              aria-label={copiedKey === "SHA-256" ? "Hash SHA-256 copiado" : "Copiar hash SHA-256"}
            >
              {copiedKey === "SHA-256" ? (
                <Check className="w-4 h-4 text-success" />
              ) : (
                <Copy className="w-4 h-4" />
              )}
            </button>
          </div>
        </div>
        <div>
          <p className="text-caption text-text-muted mb-1">MD5</p>
          <div className="flex items-center gap-2">
            <code className="text-caption font-mono text-text-secondary bg-elevated px-2 py-1 rounded flex-1 truncate tracking-wide">
              {evidence.md5_hash}
            </code>
            <button
              onClick={() => copy(evidence.md5_hash, "MD5")}
              className="text-text-muted hover:text-primary transition-colors shrink-0"
              aria-label={copiedKey === "MD5" ? "Hash MD5 copiado" : "Copiar hash MD5"}
            >
              {copiedKey === "MD5" ? (
                <Check className="w-4 h-4 text-success" />
              ) : (
                <Copy className="w-4 h-4" />
              )}
            </button>
          </div>
        </div>
      </div>

      {custody && custody.length > 0 && (
        <div className="mt-4 pt-4 border-t border-border">
          <div className="flex items-center gap-2 mb-2">
            <Clock className="w-4 h-4 text-text-muted" aria-hidden="true" />
            <p className="text-caption font-medium text-text-secondary">Cadena de Custodia</p>
            <CheckCircle className="w-3.5 h-3.5 text-success" aria-hidden="true" />
          </div>
          <div className="space-y-2 pl-4 border-l-2 border-border" role="list" aria-label="Registros de custodia">
            {custody.map((record: CustodyRecord) => (
              <div key={record.id} className="relative" role="listitem">
                <div className="absolute -left-[21px] top-1 w-3 h-3 rounded-full bg-primary border-2 border-surface" aria-hidden="true" />
                <div className="pl-3">
                  <div className="flex items-center gap-2">
                    <span className="text-caption font-medium">{record.action}</span>
                    <span className="text-caption text-text-muted">
                      {formatDate(record.timestamp)}
                    </span>
                  </div>
                  {record.notes && (
                    <p className="text-caption text-text-secondary">{record.notes}</p>
                  )}
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
