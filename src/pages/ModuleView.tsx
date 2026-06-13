import { useParams } from "react-router-dom";
import { useState } from "react";
import {
  HardDrive,
  Cpu,
  Smartphone,
  Network,
  FileText,
  CircuitBoard,
  Play,
  Settings2,
  CheckCircle,
  Loader2,
} from "lucide-react";
import { cn } from "@/lib/utils";
import { api } from "@/lib/api";
import type { MobileDevice } from "@/lib/types";
import { useQuery } from "@tanstack/react-query";
import { EmptyState } from "@/components/ui/EmptyState";
import { AnalysisPanel } from "@/components/ui/AnalysisPanel";
import { useForensicAnalysis } from "@/hooks/useAnalysis";

const modules: Record<string, { label: string; icon: typeof HardDrive; color: string; desc: string }> = {
  disk: { label: "Disk Imaging & Recovery", icon: HardDrive, color: "text-info", desc: "Adquisicion bit-a-bit, recuperacion de datos y analisis de particiones" },
  memory: { label: "Memory Forensics", icon: Cpu, color: "text-warning", desc: "Analisis de memoria volatil con Volatility 3" },
  mobile: { label: "Mobile Forensics", icon: Smartphone, color: "text-success", desc: "Extraccion de datos de dispositivos Android/iOS" },
  network: { label: "Network Forensics", icon: Network, color: "text-primary", desc: "Analisis de trafico de red y archivos PCAP" },
  logs: { label: "Log & Artifact Analysis", icon: FileText, color: "text-info", desc: "Analisis de logs del sistema y artefactos del SO" },
  firmware: { label: "Firmware / IoT Forensics", icon: CircuitBoard, color: "text-warning", desc: "Extraccion y analisis de firmware de dispositivos embebidos" },
};

export default function ModuleView() {
  const { module } = useParams<{ module: string }>();
  const mod = modules[module || ""];

  if (!mod) {
    return (
      <EmptyState
        icon={CircuitBoard}
        title="Modulo no encontrado"
        description="El modulo forense solicitado no existe o no esta disponible"
      />
    );
  }

  return (
    <div className="space-y-6">
      <div className="flex items-center gap-4">
        <div className={cn("w-12 h-12 rounded-xl bg-elevated flex items-center justify-center")}>
          <mod.icon className={cn("w-6 h-6", mod.color)} aria-hidden="true" />
        </div>
        <div>
          <h1 className="text-heading font-bold">{mod.label}</h1>
          <p className="text-body text-text-secondary">{mod.desc}</p>
        </div>
      </div>

      {module === "disk" && <DiskModule />}
      {module === "memory" && <MemoryModule />}
      {module === "mobile" && <MobileModule />}
      {module === "network" && <NetworkModule />}
      {module === "logs" && <LogsModule />}
      {module === "firmware" && <FirmwareModule />}
    </div>
  );
}

function DiskModule() {
  const [destPath, setDestPath] = useState("/forensics/images/case42_evidence1.raw");
  const [format, setFormat] = useState("raw");
  const { user, evidenceId, setEvidenceId, mutation, estado } = useForensicAnalysis(() =>
    api.disk.startImaging(evidenceId, destPath, format, user?.id ?? "")
  );

  return (
    <div className="grid grid-cols-2 gap-6">
      <div className="card space-y-4">
        <div className="flex items-center gap-2">
          <Settings2 className="w-4 h-4 text-text-muted" aria-hidden="true" />
          <h2 className="text-small-heading font-semibold">Configuracion</h2>
        </div>
        <div>
          <label htmlFor="disk-evidence" className="block text-caption font-medium text-text-secondary mb-1">ID de evidencia</label>
          <input id="disk-evidence" type="text" className="input-field w-full font-mono text-caption" value={evidenceId} onChange={(e) => setEvidenceId(e.target.value)} placeholder="ej: e1" />
        </div>
        <div>
          <label htmlFor="disk-format" className="block text-caption font-medium text-text-secondary mb-1">Formato de imagen</label>
          <select id="disk-format" className="input-field w-full" value={format} onChange={(e) => setFormat(e.target.value)}>
            <option value="raw">Raw (dd)</option>
            <option value="e01">E01 (Expert Witness)</option>
            <option value="aff4">AFF4</option>
          </select>
        </div>
        <div>
          <label htmlFor="disk-dest" className="block text-caption font-medium text-text-secondary mb-1">Destino</label>
          <input id="disk-dest" type="text" className="input-field w-full font-mono text-caption" value={destPath} onChange={(e) => setDestPath(e.target.value)} />
        </div>
        <button onClick={() => mutation.mutate()} disabled={estado === "running" || !evidenceId} className="btn-primary w-full flex items-center justify-center gap-2 disabled:opacity-50">
          {estado === "running" ? <Loader2 className="w-4 h-4 animate-spin" aria-hidden="true" /> : <Play className="w-4 h-4" aria-hidden="true" />}
          {estado === "running" ? "Adquiriendo..." : "Iniciar Adquisicion"}
        </button>
      </div>
      <AnalysisPanel estado={estado} data={mutation.data} error={mutation.error} icon={HardDrive} iconColor="text-primary" title="Progreso" idleDescription="Configure los parametros y ejecute la adquisicion de disco" runningDescription="El backend esta ejecutando la imagen del disco..." />
    </div>
  );
}

function MemoryModule() {
  const { user, evidenceId, setEvidenceId, mutation, estado } = useForensicAnalysis(() =>
    api.memory.startAnalysis(evidenceId, user?.id ?? "")
  );

  return (
    <div className="grid grid-cols-2 gap-6">
      <div className="card space-y-4">
        <div className="flex items-center gap-2">
          <Settings2 className="w-4 h-4 text-text-muted" aria-hidden="true" />
          <h2 className="text-small-heading font-semibold">Configuracion</h2>
        </div>
        <div>
          <label htmlFor="mem-evidence" className="block text-caption font-medium text-text-secondary mb-1">ID de evidencia (volcado de memoria)</label>
          <input id="mem-evidence" type="text" className="input-field w-full font-mono text-caption" value={evidenceId} onChange={(e) => setEvidenceId(e.target.value)} placeholder="ej: e1" />
        </div>
        <div>
          <label className="block text-caption font-medium text-text-secondary mb-2">Plugins Volatility 3 (automaticos)</label>
          <div className="grid grid-cols-2 gap-2">
            {["pslist", "netscan", "dlllist", "ssdt", "hooks", "filescan"].map((p) => (
              <div key={p} className="flex items-center gap-2 bg-elevated rounded px-2 py-1">
                <CheckCircle className="w-3 h-3 text-success" aria-hidden="true" />
                <span className="text-caption font-mono text-text-secondary">{p}</span>
              </div>
            ))}
          </div>
        </div>
        <button onClick={() => mutation.mutate()} disabled={estado === "running" || !evidenceId} className="btn-primary w-full flex items-center justify-center gap-2 disabled:opacity-50">
          {estado === "running" ? <Loader2 className="w-4 h-4 animate-spin" aria-hidden="true" /> : <Play className="w-4 h-4" aria-hidden="true" />}
          {estado === "running" ? "Analizando..." : "Iniciar Analisis"}
        </button>
      </div>
      <AnalysisPanel estado={estado} data={mutation.data} error={mutation.error} icon={Cpu} iconColor="text-warning" title="Resultados" idleDescription="Introduzca el ID de evidencia y ejecute el analisis de memoria" runningDescription="Volatility 3 ejecutando plugins..." />
    </div>
  );
}

function MobileModule() {
  const [selectedDevice, setSelectedDevice] = useState<MobileDevice | null>(null);
  const [outputDir, setOutputDir] = useState("/forensics/extractions/mobile");

  const { user, evidenceId, setEvidenceId, mutation, estado } = useForensicAnalysis(() =>
    api.mobile.startExtraction(
      evidenceId,
      selectedDevice?.type ?? "android",
      selectedDevice?.serial ?? "",
      outputDir,
      user?.id ?? ""
    )
  );

  const { data: androidDevices, refetch: refetchAndroid } = useQuery<MobileDevice[]>({
    queryKey: ["mobile-devices-android"],
    queryFn: () => api.mobile.detectDevices("android"),
  });
  const { data: iosDevices, refetch: refetchIos } = useQuery<MobileDevice[]>({
    queryKey: ["mobile-devices-ios"],
    queryFn: () => api.mobile.detectDevices("ios"),
  });
  const todosLosDispositivos = [...(androidDevices ?? []), ...(iosDevices ?? [])];

  return (
    <div className="grid grid-cols-2 gap-6">
      <div className="card space-y-4">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <Settings2 className="w-4 h-4 text-text-muted" aria-hidden="true" />
            <h2 className="text-small-heading font-semibold">Dispositivos Detectados</h2>
          </div>
          <button onClick={() => { refetchAndroid(); refetchIos(); }} className="btn-secondary px-2 py-1 text-caption">
            Refrescar
          </button>
        </div>
        <div className="space-y-2">
          {todosLosDispositivos.map((d: MobileDevice) => (
            <div key={d.serial} onClick={() => setSelectedDevice(d)} className={cn("bg-elevated rounded-lg p-3 flex items-center justify-between cursor-pointer transition-colors", selectedDevice?.serial === d.serial ? "ring-1 ring-primary" : "hover:bg-border")}>
              <div className="flex items-center gap-3">
                <Smartphone className="w-5 h-5 text-success" aria-hidden="true" />
                <div>
                  <p className="text-body font-medium">{d.name}</p>
                  <p className="text-caption text-text-muted font-mono">S/N: {d.serial}</p>
                </div>
              </div>
              <span className="badge-success">{d.state}</span>
            </div>
          ))}
          {todosLosDispositivos.length === 0 && (
            <p className="text-caption text-text-muted text-center py-4">No se detectaron dispositivos. Conecte un dispositivo y pulse Refrescar.</p>
          )}
        </div>
        <div>
          <label htmlFor="mobile-evidence" className="block text-caption font-medium text-text-secondary mb-1">ID de evidencia</label>
          <input id="mobile-evidence" type="text" className="input-field w-full font-mono text-caption" value={evidenceId} onChange={(e) => setEvidenceId(e.target.value)} placeholder="ej: e1" />
        </div>
        <div>
          <label htmlFor="mobile-output" className="block text-caption font-medium text-text-secondary mb-1">Directorio de extraccion</label>
          <input id="mobile-output" type="text" className="input-field w-full font-mono text-caption" value={outputDir} onChange={(e) => setOutputDir(e.target.value)} />
        </div>
        <button onClick={() => mutation.mutate()} disabled={estado === "running" || !evidenceId || !selectedDevice} className="btn-primary w-full flex items-center justify-center gap-2 disabled:opacity-50">
          {estado === "running" ? <Loader2 className="w-4 h-4 animate-spin" aria-hidden="true" /> : <Play className="w-4 h-4" aria-hidden="true" />}
          {estado === "running" ? "Extrayendo..." : "Iniciar Extraccion"}
        </button>
      </div>
      <AnalysisPanel
        estado={estado}
        data={mutation.data}
        error={mutation.error}
        icon={Smartphone}
        iconColor="text-success"
        title="Extraccion"
        idleDescription="Seleccione dispositivo y ejecute la extraccion de datos"
        runningDescription={`Extrayendo datos de ${selectedDevice?.name ?? "dispositivo"}...`}
        extraInfo={selectedDevice ? [{ label: "Dispositivo", value: selectedDevice.name }, { label: "Tipo", value: selectedDevice.type }] : undefined}
      />
    </div>
  );
}

function NetworkModule() {
  const [pcapPath, setPcapPath] = useState("/forensics/pcaps/capture_2026-06-09.pcap");
  const { user, evidenceId, setEvidenceId, mutation, estado } = useForensicAnalysis(() =>
    api.network.startAnalysis(evidenceId, pcapPath, user?.id ?? "")
  );

  return (
    <div className="grid grid-cols-2 gap-6">
      <div className="card space-y-4">
        <div className="flex items-center gap-2">
          <Settings2 className="w-4 h-4 text-text-muted" aria-hidden="true" />
          <h2 className="text-small-heading font-semibold">Configuracion</h2>
        </div>
        <div>
          <label htmlFor="net-evidence" className="block text-caption font-medium text-text-secondary mb-1">ID de evidencia</label>
          <input id="net-evidence" type="text" className="input-field w-full font-mono text-caption" value={evidenceId} onChange={(e) => setEvidenceId(e.target.value)} placeholder="ej: e1" />
        </div>
        <div>
          <label htmlFor="net-pcap" className="block text-caption font-medium text-text-secondary mb-1">Archivo PCAP</label>
          <input id="net-pcap" type="text" className="input-field w-full font-mono text-caption" value={pcapPath} onChange={(e) => setPcapPath(e.target.value)} />
        </div>
        <div>
          <label className="block text-caption font-medium text-text-secondary mb-1">Protocolos</label>
          <div className="flex flex-wrap gap-2">
            {["HTTP", "HTTPS/TLS", "DNS", "FTP", "SSH", "SMTP", "ICMP"].map((p) => (
              <span key={p} className="bg-elevated px-2 py-1 rounded text-caption font-mono text-text-secondary">{p}</span>
            ))}
          </div>
        </div>
        <button onClick={() => mutation.mutate()} disabled={estado === "running" || !evidenceId} className="btn-primary w-full flex items-center justify-center gap-2 disabled:opacity-50">
          {estado === "running" ? <Loader2 className="w-4 h-4 animate-spin" aria-hidden="true" /> : <Play className="w-4 h-4" aria-hidden="true" />}
          {estado === "running" ? "Analizando..." : "Iniciar Analisis"}
        </button>
      </div>
      <AnalysisPanel estado={estado} data={mutation.data} error={mutation.error} icon={Network} iconColor="text-primary" title="Resultados de Red" idleDescription="Cargue un PCAP y ejecute el analisis de trafico" runningDescription="tshark analizando el PCAP..." />
    </div>
  );
}

function LogsModule() {
  const [osType, setOsType] = useState("windows");
  const [sourcePath, setSourcePath] = useState("C:\\Windows\\System32\\winevt\\Logs");
  const { user, evidenceId, setEvidenceId, mutation, estado } = useForensicAnalysis(() =>
    api.logs.startAnalysis(evidenceId, osType, sourcePath, user?.id ?? "")
  );

  return (
    <div className="grid grid-cols-2 gap-6">
      <div className="card space-y-4">
        <div className="flex items-center gap-2">
          <Settings2 className="w-4 h-4 text-text-muted" aria-hidden="true" />
          <h2 className="text-small-heading font-semibold">Configuracion</h2>
        </div>
        <div>
          <label htmlFor="logs-evidence" className="block text-caption font-medium text-text-secondary mb-1">ID de evidencia</label>
          <input id="logs-evidence" type="text" className="input-field w-full font-mono text-caption" value={evidenceId} onChange={(e) => setEvidenceId(e.target.value)} placeholder="ej: e1" />
        </div>
        <div>
          <label htmlFor="logs-os" className="block text-caption font-medium text-text-secondary mb-1">Sistema Operativo origen</label>
          <select id="logs-os" className="input-field w-full" value={osType} onChange={(e) => setOsType(e.target.value)}>
            <option value="windows">Windows</option>
            <option value="linux">Linux</option>
            <option value="macos">macOS</option>
          </select>
        </div>
        <div>
          <label htmlFor="logs-source" className="block text-caption font-medium text-text-secondary mb-1">Ruta de origen (logs/artefactos)</label>
          <input id="logs-source" type="text" className="input-field w-full font-mono text-caption" value={sourcePath} onChange={(e) => setSourcePath(e.target.value)} />
        </div>
        <button onClick={() => mutation.mutate()} disabled={estado === "running" || !evidenceId} className="btn-primary w-full flex items-center justify-center gap-2 disabled:opacity-50">
          {estado === "running" ? <Loader2 className="w-4 h-4 animate-spin" aria-hidden="true" /> : <Play className="w-4 h-4" aria-hidden="true" />}
          {estado === "running" ? "Analizando..." : "Iniciar Analisis"}
        </button>
      </div>
      <AnalysisPanel estado={estado} data={mutation.data} error={mutation.error} icon={FileText} iconColor="text-info" title="Timeline de Eventos" idleDescription="Configure y ejecute el analisis de logs del sistema" runningDescription="Analizando artefactos del sistema..." extraInfo={[{ label: "SO", value: osType }]} />
    </div>
  );
}

function FirmwareModule() {
  const [firmwarePath, setFirmwarePath] = useState("/forensics/firmware/smartwatch_fw.bin");
  const [outputDir, setOutputDir] = useState("/forensics/firmware/output");
  const { user, evidenceId, setEvidenceId, mutation, estado } = useForensicAnalysis(() =>
    api.firmware.startAnalysis(evidenceId, firmwarePath, outputDir, user?.id ?? "")
  );

  return (
    <div className="grid grid-cols-2 gap-6">
      <div className="card space-y-4">
        <div className="flex items-center gap-2">
          <Settings2 className="w-4 h-4 text-text-muted" aria-hidden="true" />
          <h2 className="text-small-heading font-semibold">Configuracion</h2>
        </div>
        <div>
          <label htmlFor="fw-evidence" className="block text-caption font-medium text-text-secondary mb-1">ID de evidencia</label>
          <input id="fw-evidence" type="text" className="input-field w-full font-mono text-caption" value={evidenceId} onChange={(e) => setEvidenceId(e.target.value)} placeholder="ej: e1" />
        </div>
        <div>
          <label htmlFor="fw-file" className="block text-caption font-medium text-text-secondary mb-1">Archivo de firmware</label>
          <input id="fw-file" type="text" className="input-field w-full font-mono text-caption" value={firmwarePath} onChange={(e) => setFirmwarePath(e.target.value)} />
        </div>
        <div>
          <label htmlFor="fw-output" className="block text-caption font-medium text-text-secondary mb-1">Directorio de salida</label>
          <input id="fw-output" type="text" className="input-field w-full font-mono text-caption" value={outputDir} onChange={(e) => setOutputDir(e.target.value)} />
        </div>
        <div>
          <label className="block text-caption font-medium text-text-secondary mb-2">Analisis (binwalk)</label>
          <div className="space-y-2">
            {["Extraccion de sistema de archivos", "Busqueda de strings y credenciales", "Analisis de binarios", "Deteccion de backdoors", "Verificacion de integridad"].map((opt) => (
              <div key={opt} className="flex items-center gap-2">
                <CheckCircle className="w-3 h-3 text-success" aria-hidden="true" />
                <span className="text-caption text-text-secondary">{opt}</span>
              </div>
            ))}
          </div>
        </div>
        <button onClick={() => mutation.mutate()} disabled={estado === "running" || !evidenceId} className="btn-primary w-full flex items-center justify-center gap-2 disabled:opacity-50">
          {estado === "running" ? <Loader2 className="w-4 h-4 animate-spin" aria-hidden="true" /> : <Play className="w-4 h-4" aria-hidden="true" />}
          {estado === "running" ? "Analizando..." : "Iniciar Analisis"}
        </button>
      </div>
      <AnalysisPanel estado={estado} data={mutation.data} error={mutation.error} icon={CircuitBoard} iconColor="text-warning" title="Resultados Firmware" idleDescription="Cargue firmware y ejecute el analisis de seguridad" runningDescription="binwalk extrayendo y analizando..." />
    </div>
  );
}
