import { useState } from "react";
import { useQuery, useMutation } from "@tanstack/react-query";
import { api } from "@/lib/api";
import type { ExtractionTechnique, ExtractionCategory, ExtractionJob } from "@/lib/types";
import { cn } from "@/lib/utils";
import {
  Wrench,
  HardDrive,
  Cpu,
  Smartphone,
  Network,
  CircuitBoard,
  Monitor,
  Globe,
  Mail,
  Lock,
  ShieldAlert,
  Play,
  Loader2,
  CheckCircle,
  XCircle,
  Settings2,
  Download,
  ChevronRight,
  Search,
  Square,
} from "lucide-react";
import { useToast } from "@/components/ui/Toast";

const categoryConfig: Record<ExtractionCategory, { label: string; icon: typeof HardDrive; color: string; bg: string }> = {
  disk_filesystem: { label: "Disk & File System", icon: HardDrive, color: "text-info", bg: "bg-info-muted" },
  memory: { label: "Memory Forensics", icon: Cpu, color: "text-warning", bg: "bg-warning-muted" },
  mobile: { label: "Mobile", icon: Smartphone, color: "text-success", bg: "bg-success-muted" },
  network: { label: "Network", icon: Network, color: "text-primary", bg: "bg-primary-muted" },
  firmware_iot: { label: "Firmware/IoT", icon: CircuitBoard, color: "text-warning", bg: "bg-warning-muted" },
  os_artifacts: { label: "OS Artifacts", icon: Monitor, color: "text-info", bg: "bg-info-muted" },
  browser_cloud: { label: "Browser & Cloud", icon: Globe, color: "text-primary", bg: "bg-primary-muted" },
  email: { label: "Email", icon: Mail, color: "text-text-secondary", bg: "bg-elevated" },
  encryption: { label: "Encryption", icon: Lock, color: "text-error", bg: "bg-error-muted" },
  anti_forensics: { label: "Anti-Forensics", icon: ShieldAlert, color: "text-error", bg: "bg-error-muted" },
};

const categories: ExtractionCategory[] = [
  "disk_filesystem",
  "memory",
  "mobile",
  "network",
  "firmware_iot",
  "os_artifacts",
  "browser_cloud",
  "email",
  "encryption",
  "anti_forensics",
];

export default function ExtractionTechniques() {
  const { addToast } = useToast();
  const [activeCategory, setActiveCategory] = useState<ExtractionCategory>("disk_filesystem");
  const [selectedTechnique, setSelectedTechnique] = useState<ExtractionTechnique | null>(null);
  const [params, setParams] = useState<Record<string, string | number | boolean>>({});
  const [evidenceId, setEvidenceId] = useState("");
  const [activeJobs, setActiveJobs] = useState<ExtractionJob[]>([]);
  const [searchQuery, setSearchQuery] = useState("");

  const { data: techniques } = useQuery<ExtractionTechnique[]>({
    queryKey: ["extraction-techniques"],
    queryFn: () => api.extraction.listTechniques(),
  });

  const startMutation = useMutation<ExtractionJob, Error>({
    mutationFn: () =>
      api.extraction.startJob(selectedTechnique!.id, evidenceId, params),
    onSuccess: (job: ExtractionJob) => {
      setActiveJobs((prev) => [...prev, job]);
      addToast("success", `Técnica ${selectedTechnique!.name} iniciada`);
    },
    onError: (err: Error) => {
      addToast("error", err.message);
    },
  });

  const allTechniques = techniques ?? [];
  const filteredTechniques = allTechniques.filter((t: ExtractionTechnique) => {
    const matchesCategory = t.category === activeCategory;
    const matchesSearch = searchQuery === "" ||
      t.name.toLowerCase().includes(searchQuery.toLowerCase()) ||
      t.description.toLowerCase().includes(searchQuery.toLowerCase()) ||
      t.tool_name.toLowerCase().includes(searchQuery.toLowerCase());
    return matchesCategory && matchesSearch;
  });

  const handleSelectTechnique = (tech: ExtractionTechnique) => {
    setSelectedTechnique(tech);
    const defaultParams: Record<string, string | number | boolean> = {};
    tech.parameters.forEach((p) => {
      defaultParams[p.name] = p.default_value;
    });
    setParams(defaultParams);
  };

  const handleRun = () => {
    if (!selectedTechnique || !evidenceId) return;
    startMutation.mutate();
  };

  const handleCancelJob = async (jobId: string) => {
    try {
      await api.extraction.cancelJob(jobId);
      setActiveJobs((prev) => prev.map((j) => j.id === jobId ? { ...j, status: "cancelled" as const } : j));
      addToast("warning", "Técnica cancelada");
    } catch {
      addToast("error", "Error al cancelar");
    }
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center gap-4">
        <div className="w-12 h-12 rounded-xl bg-warning-muted flex items-center justify-center">
          <Wrench className="w-6 h-6 text-warning" aria-hidden="true" />
        </div>
        <div>
          <h1 className="text-heading font-bold">Técnicas de Extracción</h1>
          <p className="text-body text-text-secondary">
            Motor forense completo con todas las técnicas de extracción avanzadas
          </p>
        </div>
      </div>

      <div className="flex flex-wrap gap-2">
        {categories.map((cat) => {
          const cfg = categoryConfig[cat];
          const Icon = cfg.icon;
          const count = allTechniques.filter((t: ExtractionTechnique) => t.category === cat).length;
          return (
            <button
              key={cat}
              onClick={() => { setActiveCategory(cat); setSelectedTechnique(null); }}
              className={cn(
                "flex items-center gap-2 px-3 py-2 rounded-lg text-caption font-medium transition-colors border",
                activeCategory === cat
                  ? "border-primary bg-primary-muted text-primary"
                  : "border-border bg-elevated text-text-secondary hover:border-text-muted"
              )}
            >
              <Icon className={cn("w-3.5 h-3.5", activeCategory === cat ? cfg.color : "text-text-muted")} aria-hidden="true" />
              {cfg.label}
              {count > 0 && (
                <span className={cn(
                  "ml-1 px-1.5 py-0.5 rounded-full text-caption",
                  activeCategory === cat ? "bg-primary/20" : "bg-base"
                )}>
                  {count}
                </span>
              )}
            </button>
          );
        })}
      </div>

      <div className="grid grid-cols-3 gap-6">
        <div className="space-y-4">
          <div className="relative">
            <Search className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-text-muted" aria-hidden="true" />
            <input
              type="text"
              placeholder="Buscar técnica..."
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              className="input-field w-full pl-9"
              aria-label="Buscar técnica de extracción"
            />
          </div>

          <div className="space-y-2 max-h-[calc(100vh-380px)] overflow-y-auto">
            {filteredTechniques.length > 0 ? (
              filteredTechniques.map((tech: ExtractionTechnique) => {
                const isSelected = selectedTechnique?.id === tech.id;
                return (
                  <button
                    key={tech.id}
                    onClick={() => handleSelectTechnique(tech)}
                    className={cn(
                      "w-full text-left p-3 rounded-lg border transition-colors",
                      isSelected
                        ? "border-primary bg-primary-muted"
                        : "border-border bg-surface hover:border-text-muted"
                    )}
                  >
                    <div className="flex items-center justify-between mb-1">
                      <span className="text-body font-medium text-text-primary">{tech.name}</span>
                      <ChevronRight className={cn("w-4 h-4", isSelected ? "text-primary" : "text-text-muted")} aria-hidden="true" />
                    </div>
                    <p className="text-caption text-text-secondary">{tech.description}</p>
                    <div className="flex items-center gap-2 mt-1.5">
                      <code className="text-caption font-mono text-text-muted bg-base px-1.5 py-0.5 rounded">{tech.tool_name}</code>
                      {!tech.is_available && (
                        <span className="badge-error text-caption">No disponible</span>
                      )}
                    </div>
                  </button>
                );
              })
            ) : (
              <div className="card flex flex-col items-center justify-center py-8 text-center">
                <Wrench className="w-8 h-8 text-text-muted mb-2" strokeWidth={1.5} aria-hidden="true" />
                <p className="text-caption text-text-muted">No se encontraron técnicas</p>
              </div>
            )}
          </div>
        </div>

        <div className="col-span-2 space-y-4">
          {selectedTechnique ? (
            <>
              <div className="card space-y-4">
                <div className="flex items-center gap-3">
                  {(() => {
                    const cfg = categoryConfig[selectedTechnique.category];
                    const Icon = cfg.icon;
                    return (
                      <div className={cn("w-10 h-10 rounded-lg flex items-center justify-center", cfg.bg)}>
                        <Icon className={cn("w-5 h-5", cfg.color)} aria-hidden="true" />
                      </div>
                    );
                  })()}
                  <div>
                    <h2 className="text-small-heading font-semibold">{selectedTechnique.name}</h2>
                    <p className="text-caption text-text-secondary">{selectedTechnique.description}</p>
                  </div>
                </div>

                <div>
                  <label htmlFor="et-evidence" className="block text-caption font-medium text-text-secondary mb-1">
                    ID de evidencia
                  </label>
                  <input
                    id="et-evidence"
                    type="text"
                    className="input-field w-full font-mono text-caption"
                    value={evidenceId}
                    onChange={(e) => setEvidenceId(e.target.value)}
                    placeholder="ej: e1"
                  />
                </div>

                <div className="space-y-3">
                  <h3 className="text-caption font-medium text-text-muted uppercase tracking-wider">Parámetros</h3>
                  {selectedTechnique.parameters.map((param) => (
                    <div key={param.name}>
                      <label htmlFor={`et-param-${param.name}`} className="block text-caption font-medium text-text-secondary mb-1">
                        {param.label}
                        {param.required && <span className="text-error ml-1">*</span>}
                      </label>
                      {param.type === "select" && param.options ? (
                        <select
                          id={`et-param-${param.name}`}
                          className="input-field w-full"
                          value={String(params[param.name] ?? param.default_value)}
                          onChange={(e) => setParams({ ...params, [param.name]: e.target.value })}
                        >
                          {param.options.map((opt) => (
                            <option key={opt} value={opt}>{opt}</option>
                          ))}
                        </select>
                      ) : param.type === "checkbox" ? (
                        <div className="flex items-center gap-2">
                          <input
                            id={`et-param-${param.name}`}
                            type="checkbox"
                            checked={Boolean(params[param.name] ?? param.default_value)}
                            onChange={(e) => setParams({ ...params, [param.name]: e.target.checked })}
                            className="w-4 h-4 rounded border-border accent-primary"
                          />
                          <span className="text-caption text-text-secondary">Activar</span>
                        </div>
                      ) : (
                        <input
                          id={`et-param-${param.name}`}
                          type={param.type === "number" ? "number" : "text"}
                          className="input-field w-full font-mono text-caption"
                          value={String(params[param.name] ?? param.default_value)}
                          onChange={(e) => setParams({ ...params, [param.name]: param.type === "number" ? Number(e.target.value) : e.target.value })}
                          placeholder={param.type === "filepath" ? "/ruta/al/archivo" : ""}
                        />
                      )}
                    </div>
                  ))}
                </div>

                <button
                  onClick={handleRun}
                  disabled={startMutation.isPending || !evidenceId || !selectedTechnique.is_available}
                  className="btn-primary w-full flex items-center justify-center gap-2 disabled:opacity-50"
                >
                  {startMutation.isPending ? (
                    <Loader2 className="w-4 h-4 animate-spin" aria-hidden="true" />
                  ) : (
                    <Play className="w-4 h-4" aria-hidden="true" />
                  )}
                  {startMutation.isPending ? "Ejecutando..." : "Ejecutar Técnica"}
                </button>
              </div>

              {activeJobs.length > 0 && (
                <div className="card space-y-3">
                  <h3 className="text-small-heading font-semibold flex items-center gap-2">
                    <Settings2 className="w-4 h-4 text-text-muted" aria-hidden="true" />
                    Trabajos Activos
                  </h3>
                  <div className="space-y-2 max-h-64 overflow-y-auto">
                    {activeJobs.map((job) => (
                      <div key={job.id} className="bg-base rounded-lg p-3">
                        <div className="flex items-center justify-between mb-2">
                          <div className="flex items-center gap-2">
                            {job.status === "running" && <Loader2 className="w-4 h-4 text-primary animate-spin" aria-hidden="true" />}
                            {job.status === "completed" && <CheckCircle className="w-4 h-4 text-success" aria-hidden="true" />}
                            {job.status === "failed" && <XCircle className="w-4 h-4 text-error" aria-hidden="true" />}
                            {job.status === "cancelled" && <Square className="w-4 h-4 text-warning" aria-hidden="true" />}
                            {job.status === "pending" && <Loader2 className="w-4 h-4 text-text-muted" aria-hidden="true" />}
                            <span className="text-body font-medium">{job.technique_name}</span>
                          </div>
                          <div className="flex items-center gap-2">
                            <span className={cn(
                              "badge text-caption",
                              job.status === "completed" ? "badge-success" :
                              job.status === "failed" ? "badge-error" :
                              job.status === "cancelled" ? "badge-warning" :
                              "badge-info"
                            )}>
                              {job.status}
                            </span>
                            {job.status === "running" && (
                              <button
                                onClick={() => handleCancelJob(job.id)}
                                className="text-error hover:text-red-400 transition-colors"
                                aria-label="Cancelar trabajo"
                              >
                                <Square className="w-3.5 h-3.5" aria-hidden="true" />
                              </button>
                            )}
                          </div>
                        </div>
                        {(job.status === "running" || job.status === "completed") && (
                          <div className="w-full bg-elevated rounded-full h-1.5 mb-2">
                            <div
                              className={cn(
                                "h-full rounded-full transition-all",
                                job.status === "completed" ? "bg-success" : "bg-primary"
                              )}
                              style={{ width: `${job.progress_percentage}%` }}
                            />
                          </div>
                        )}
                        {job.results && (
                          <div className="flex items-center gap-2 text-caption text-text-muted">
                            <span>{job.results.findings_count} hallazgos</span>
                            <span>{job.results.artifacts_found} artefactos</span>
                            <button className="text-primary hover:underline flex items-center gap-1 ml-auto">
                              <Download className="w-3 h-3" aria-hidden="true" />
                              Exportar
                            </button>
                          </div>
                        )}
                        {job.error_message && (
                          <p className="text-caption text-error mt-1">{job.error_message}</p>
                        )}
                      </div>
                    ))}
                  </div>
                </div>
              )}
            </>
          ) : (
            <div className="card flex flex-col items-center justify-center py-16 text-center">
              <div className="w-16 h-16 rounded-2xl bg-elevated flex items-center justify-center mb-4">
                <Wrench className="w-8 h-8 text-text-muted" strokeWidth={1.5} aria-hidden="true" />
              </div>
              <h3 className="text-small-heading font-semibold text-text-primary mb-1">
                Seleccione una técnica
              </h3>
              <p className="text-body text-text-secondary max-w-sm">
                Elija una técnica de la lista para configurar sus parámetros y ejecutarla
              </p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
