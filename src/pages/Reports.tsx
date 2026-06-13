import { useState } from "react";
import { useQuery, useMutation, useQueryClient } from "@tanstack/react-query";
import { api } from "@/lib/api";
import type { Report, Case } from "@/lib/types";
import { formatDate } from "@/lib/utils";
import {
  FileText,
  Download,
  Eye,
  Plus,
  FileWarning,
  FileCheck,
  FileSpreadsheet,
  X,
} from "lucide-react";

export default function Reports() {
  const [selectedCase, setSelectedCase] = useState("1");
  const [reportType, setReportType] = useState<"technical" | "executive">("technical");
  const [previewReport, setPreviewReport] = useState<Report | null>(null);
  const queryClient = useQueryClient();

  const { data: cases } = useQuery<Case[]>({
    queryKey: ["cases"],
    queryFn: () => api.cases.list(),
  });

  const { data: reports } = useQuery<Report[]>({
    queryKey: ["reports", selectedCase],
    queryFn: () => api.reports.list(selectedCase),
  });

  const generateMutation = useMutation({
    mutationFn: () => api.reports.generate(selectedCase, reportType),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ["reports"] }),
  });

  const abrirArchivo = async (ruta: string) => {
    try {
      if ("__TAURI__" in window) {
        const { open } = await import("@tauri-apps/plugin-shell");
        await open(ruta);
      }
    } catch {
      // fallback: no se puede abrir fuera de Tauri
    }
  };

  const handlePreview = (report: Report) => {
    setPreviewReport(report);
  };

  const handlePdf = (report: Report) => {
    if (report.pdf_path) {
      abrirArchivo(report.pdf_path);
    }
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-heading font-bold">Informes Forenses</h1>
          <p className="text-body text-text-secondary">Generación de informes técnicos y ejecutivos</p>
        </div>
      </div>

      <div className="grid grid-cols-3 gap-4">
        <div className="card col-span-1 space-y-4">
          <h2 className="text-small-heading font-semibold">Generar Informe</h2>
          <div>
            <label className="block text-caption font-medium text-text-secondary mb-1">Caso</label>
            <select
              value={selectedCase}
              onChange={(e) => setSelectedCase(e.target.value)}
              className="input-field w-full"
            >
              {(cases || []).map((c: Case) => (
                <option key={c.id} value={c.id}>
                  {c.case_number} - {c.title}
                </option>
              ))}
            </select>
          </div>
          <div>
            <label className="block text-caption font-medium text-text-secondary mb-2">Tipo de informe</label>
            <div className="space-y-2">
              <label
                className={`flex items-start gap-3 p-3 rounded-lg border cursor-pointer transition-colors ${
                  reportType === "technical" ? "border-primary bg-primary-muted" : "border-border bg-elevated"
                }`}
              >
                <input
                  type="radio"
                  name="reportType"
                  value="technical"
                  checked={reportType === "technical"}
                  onChange={() => setReportType("technical")}
                  className="mt-1"
                />
                <div>
                  <div className="flex items-center gap-2">
                    <FileText className="w-4 h-4 text-info" />
                    <span className="text-body font-medium">Técnico</span>
                  </div>
                  <p className="text-caption text-text-secondary mt-0.5">
                    Detalle completo: hashes, cadena de custodia, hallazgos por módulo, evidencias
                  </p>
                </div>
              </label>
              <label
                className={`flex items-start gap-3 p-3 rounded-lg border cursor-pointer transition-colors ${
                  reportType === "executive" ? "border-primary bg-primary-muted" : "border-border bg-elevated"
                }`}
              >
                <input
                  type="radio"
                  name="reportType"
                  value="executive"
                  checked={reportType === "executive"}
                  onChange={() => setReportType("executive")}
                  className="mt-1"
                />
                <div>
                  <div className="flex items-center gap-2">
                    <FileSpreadsheet className="w-4 h-4 text-success" />
                    <span className="text-body font-medium">Ejecutivo</span>
                  </div>
                  <p className="text-caption text-text-secondary mt-0.5">
                    Resumen para tribunales: conclusiones, metodología, evidencia clave
                  </p>
                </div>
              </label>
            </div>
          </div>
          <button
            onClick={() => generateMutation.mutate()}
            disabled={generateMutation.isPending}
            className="btn-primary w-full flex items-center justify-center gap-2"
          >
            <Plus className="w-4 h-4" />
            {generateMutation.isPending ? "Generando..." : "Generar Informe"}
          </button>
        </div>

        <div className="card col-span-2 space-y-4">
          <h2 className="text-small-heading font-semibold">Informes Generados</h2>
          {(!reports || reports.length === 0) ? (
            <div className="flex flex-col items-center justify-center py-12 text-text-muted">
              <FileWarning className="w-12 h-12 mb-2" />
              <p className="text-body">No hay informes generados para este caso</p>
            </div>
          ) : (
            <div className="space-y-2">
              {reports.map((r: Report) => (
                <div key={r.id} className="bg-elevated rounded-lg p-4 flex items-center justify-between">
                  <div className="flex items-center gap-3">
                    {r.report_type === "technical" ? (
                      <FileText className="w-8 h-8 text-info" />
                    ) : (
                      <FileCheck className="w-8 h-8 text-success" />
                    )}
                    <div>
                      <p className="text-body font-medium">{r.title}</p>
                      <p className="text-caption text-text-secondary">
                        {r.report_type === "technical" ? "Técnico" : "Ejecutivo"} — {formatDate(r.generated_at)}
                      </p>
                    </div>
                  </div>
                  <div className="flex items-center gap-2">
                    <button
                      onClick={() => handlePreview(r)}
                      className="btn-secondary px-3 py-1.5 flex items-center gap-1.5 text-caption"
                    >
                      <Eye className="w-3.5 h-3.5" />
                      Preview
                    </button>
                    <button
                      onClick={() => handlePdf(r)}
                      className="btn-primary px-3 py-1.5 flex items-center gap-1.5 text-caption"
                    >
                      <Download className="w-3.5 h-3.5" />
                      PDF
                    </button>
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>

      {previewReport && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70">
          <div className="bg-surface border border-border rounded-xl w-[90vw] h-[85vh] flex flex-col">
            <div className="flex items-center justify-between p-4 border-b border-border">
              <div className="flex items-center gap-2">
                <Eye className="w-5 h-5 text-primary" />
                <h3 className="text-small-heading font-semibold">{previewReport.title}</h3>
              </div>
              <div className="flex items-center gap-2">
                {previewReport.html_path && (
                  <button
                    onClick={() => abrirArchivo(previewReport.html_path!)}
                    className="btn-secondary px-3 py-1.5 flex items-center gap-1.5 text-caption"
                  >
                    <Download className="w-3.5 h-3.5" />
                    Abrir HTML
                  </button>
                )}
                <button
                  onClick={() => setPreviewReport(null)}
                  className="btn-secondary px-2 py-1.5"
                >
                  <X className="w-4 h-4" />
                </button>
              </div>
            </div>
            <div className="flex-1 p-4 overflow-hidden">
              {previewReport.html_path ? (
                <div className="w-full h-full bg-base rounded-lg p-4 overflow-y-auto">
                  <p className="text-body text-text-secondary mb-4">
                    Ruta del informe HTML: <code className="font-mono text-primary">{previewReport.html_path}</code>
                  </p>
                  <p className="text-caption text-text-muted">
                    El informe completo se genera en el backend. Pulse "Abrir HTML" para visualizarlo en el visor del sistema,
                    o utilice el botón PDF para exportar.
                  </p>
                  {previewReport.content_json && (
                    <div className="mt-4 bg-surface rounded-lg p-4">
                      <h4 className="text-caption font-semibold text-text-secondary mb-2">Contenido del informe:</h4>
                      <pre className="text-caption font-mono text-text-muted whitespace-pre-wrap overflow-x-auto">
                        {JSON.stringify(JSON.parse(previewReport.content_json), null, 2)}
                      </pre>
                    </div>
                  )}
                </div>
              ) : (
                <div className="flex items-center justify-center h-full text-text-muted">
                  <p className="text-body">No hay contenido HTML disponible para este informe</p>
                </div>
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
