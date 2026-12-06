import { useState } from "react";
import { useMutation } from "@tanstack/react-query";
import { api } from "@/lib/api";
import type { ExtractionCategory, AnalysisResult } from "@/lib/types";
import { cn } from "@/lib/utils";
import {
  Wrench,
  HardDrive,
  Globe,
  Lock,
  ShieldAlert,
  Play,
  Loader2,
  Info,
} from "lucide-react";
import { useToast } from "@/components/ui/Toast";

interface Technique {
  id: string;
  name: string;
  category: ExtractionCategory;
  description: string;
  needsOutput: boolean;
  needsOffset: boolean;
}

const techniques: Technique[] = [
  { id: "file_carving", name: "File carving (PhotoRec)", category: "disk_filesystem", description: "Recuperación de archivos con PhotoRec sobre la imagen indicada.", needsOutput: true, needsOffset: false },
  { id: "signature_carving", name: "Signature carving", category: "disk_filesystem", description: "Extracción por firmas de archivo conocidas, con límites explícitos.", needsOutput: true, needsOffset: false },
  { id: "browser_chrome", name: "Chrome/Chromium artifacts", category: "browser_cloud", description: "Historial, descargas y metadatos de un perfil Chrome.", needsOutput: false, needsOffset: false },
  { id: "browser_firefox", name: "Firefox artifacts", category: "browser_cloud", description: "Historial y metadatos de un perfil Firefox.", needsOutput: false, needsOffset: false },
  { id: "encryption_detection", name: "Detección de cifrado", category: "encryption", description: "Identifica contenedores cifrados conocidos; un indicador no demuestra intención.", needsOutput: false, needsOffset: false },
  { id: "veracrypt_detection", name: "Detección VeraCrypt", category: "encryption", description: "Comprueba cabeceras VeraCrypt compatibles.", needsOutput: false, needsOffset: false },
  { id: "timestomping_detection", name: "Timestomping", category: "anti_forensics", description: "Analiza incoherencias temporales en metadatos del sistema de archivos.", needsOutput: false, needsOffset: true },
  { id: "ads_detection", name: "Alternate Data Streams", category: "anti_forensics", description: "Busca ADS en imágenes NTFS.", needsOutput: false, needsOffset: true },
  { id: "file_slack_analysis", name: "File slack", category: "anti_forensics", description: "Examina espacio slack recuperable.", needsOutput: false, needsOffset: true },
  { id: "unallocated_analysis", name: "Espacio no asignado", category: "anti_forensics", description: "Analiza bloques no asignados del sistema de archivos.", needsOutput: false, needsOffset: true },
  { id: "steganography_detection", name: "Indicadores de esteganografía", category: "anti_forensics", description: "Heurísticas sobre archivos; requiere revisión del examinador.", needsOutput: false, needsOffset: false },
  { id: "data_wiping_detection", name: "Indicadores de borrado seguro", category: "anti_forensics", description: "Detecta patrones compatibles con wiped; no prueba por sí solo una acción maliciosa.", needsOutput: false, needsOffset: true },
];

const categoryLabel: Record<ExtractionCategory, string> = {
  disk_filesystem: "Disco y filesystem",
  memory: "Memoria",
  mobile: "Móvil",
  network: "Red",
  firmware_iot: "Firmware/IoT",
  os_artifacts: "Artefactos de SO",
  browser_cloud: "Navegador",
  email: "Correo",
  encryption: "Cifrado",
  anti_forensics: "Antiforense",
};

const categoryIcon: Record<ExtractionCategory, typeof Wrench> = {
  disk_filesystem: HardDrive,
  memory: Wrench,
  mobile: Wrench,
  network: Wrench,
  firmware_iot: Wrench,
  os_artifacts: Wrench,
  browser_cloud: Globe,
  email: Wrench,
  encryption: Lock,
  anti_forensics: ShieldAlert,
};

export default function ExtractionTechniques() {
  const { addToast } = useToast();
  const [selected, setSelected] = useState<Technique>(techniques[0]);
  const [evidenceId, setEvidenceId] = useState("");
  const [sourcePath, setSourcePath] = useState("");
  const [outputDir, setOutputDir] = useState("");
  const [offset, setOffset] = useState("0");
  const [result, setResult] = useState<AnalysisResult | null>(null);

  const mutation = useMutation<AnalysisResult, Error, void>({
    mutationFn: () =>
      api.extraction.run(
        evidenceId.trim(),
        selected.id,
        sourcePath.trim(),
        selected.needsOutput ? outputDir.trim() : undefined,
        selected.needsOffset ? Number(offset) || 0 : undefined
      ),
    onSuccess: (data) => {
      setResult(data);
      addToast("success", data.message);
    },
    onError: (error) => addToast("error", error.message),
  });

  const canRun =
    evidenceId.trim() !== "" &&
    sourcePath.trim() !== "" &&
    (!selected.needsOutput || outputDir.trim() !== "") &&
    !mutation.isPending;

  return (
    <div className="space-y-6">
      <div className="flex items-center gap-4">
        <div className="w-12 h-12 rounded-xl bg-warning-muted flex items-center justify-center">
          <Wrench className="w-6 h-6 text-warning" aria-hidden="true" />
        </div>
        <div>
          <h1 className="text-heading font-bold">Técnicas implementadas</h1>
          <p className="text-body text-text-secondary">
            Solo se listan técnicas conectadas a código real. Las técnicas no implementadas no aparecen.
          </p>
        </div>
      </div>

      <div className="grid grid-cols-3 gap-6">
        <div className="card col-span-2 space-y-3">
          <h2 className="text-small-heading font-semibold">Catálogo verificado ({techniques.length})</h2>
          <div className="grid grid-cols-2 gap-2">
            {techniques.map((technique) => {
              const Icon = categoryIcon[technique.category];
              return (
                <button
                  key={technique.id}
                  onClick={() => { setSelected(technique); setResult(null); }}
                  className={cn(
                    "text-left rounded-lg border p-3 transition-colors",
                    selected.id === technique.id
                      ? "border-primary bg-primary-muted"
                      : "border-border bg-elevated hover:bg-border/50"
                  )}
                >
                  <div className="flex items-center gap-2 mb-1">
                    <Icon className="w-4 h-4 text-text-secondary" aria-hidden="true" />
                    <span className="text-caption font-semibold">{technique.name}</span>
                  </div>
                  <p className="text-caption text-text-muted">{categoryLabel[technique.category]}</p>
                </button>
              );
            })}
          </div>
        </div>

        <div className="card space-y-3">
          <h2 className="text-small-heading font-semibold">Ejecutar: {selected.name}</h2>
          <p className="text-caption text-text-secondary">{selected.description}</p>

          <div>
            <label htmlFor="tech-evidence" className="block text-caption font-medium text-text-secondary mb-1">ID de evidencia</label>
            <input id="tech-evidence" className="input-field w-full font-mono text-caption" value={evidenceId} onChange={(event) => setEvidenceId(event.target.value)} placeholder="UUID" />
          </div>
          <div>
            <label htmlFor="tech-source" className="block text-caption font-medium text-text-secondary mb-1">Ruta absoluta de origen</label>
            <input id="tech-source" className="input-field w-full font-mono text-caption" value={sourcePath} onChange={(event) => setSourcePath(event.target.value)} />
          </div>
          {selected.needsOutput && (
            <div>
              <label htmlFor="tech-output" className="block text-caption font-medium text-text-secondary mb-1">Directorio de salida autorizado</label>
              <input id="tech-output" className="input-field w-full font-mono text-caption" value={outputDir} onChange={(event) => setOutputDir(event.target.value)} />
            </div>
          )}
          {selected.needsOffset && (
            <div>
              <label htmlFor="tech-offset" className="block text-caption font-medium text-text-secondary mb-1">Offset en bytes</label>
              <input id="tech-offset" type="number" min="0" className="input-field w-full" value={offset} onChange={(event) => setOffset(event.target.value)} />
            </div>
          )}

          <button className="btn-primary w-full flex items-center justify-center gap-2" onClick={() => mutation.mutate()} disabled={!canRun}>
            {mutation.isPending ? <Loader2 className="w-4 h-4 animate-spin" aria-hidden="true" /> : <Play className="w-4 h-4" aria-hidden="true" />}
            {mutation.isPending ? "Ejecutando..." : "Ejecutar técnica"}
          </button>

          {result && (
            <div className="bg-elevated rounded-lg p-3 text-caption text-text-secondary space-y-1" aria-live="polite">
              <p className="font-semibold text-success">Resultado registrado</p>
              <p>{result.message}</p>
              <p className="font-mono text-text-muted">analysis_id: {result.analysis_id}</p>
            </div>
          )}

          <div className="flex gap-2 text-caption text-text-muted border-t border-border pt-3">
            <Info className="w-4 h-4 shrink-0" aria-hidden="true" />
            <span>Los resultados son salida de herramientas. Un conteo o coincidencia no es una conclusión forense confirmada.</span>
          </div>
        </div>
      </div>
    </div>
  );
}
