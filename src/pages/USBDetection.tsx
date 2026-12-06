import { useQuery } from "@tanstack/react-query";
import { api } from "@/lib/api";
import type { USBDevice, USBDeviceType } from "@/lib/types";
import { cn, formatBytes } from "@/lib/utils";
import {
  Usb,
  HardDrive,
  Smartphone,
  CreditCard,
  Layers,
  Camera,
  Keyboard,
  HelpCircle,
  Search,
  Play,
  Download,
  RefreshCw,
  Loader2,
  Wifi,
  WifiOff,
} from "lucide-react";
import { useState } from "react";
import { useToast } from "@/components/ui/Toast";

const deviceTypeConfig: Record<USBDeviceType, { icon: typeof HardDrive; label: string; color: string; bg: string }> = {
  mass_storage: { icon: HardDrive, label: "Almacenamiento", color: "text-info", bg: "bg-info-muted" },
  mobile: { icon: Smartphone, label: "Dispositivo Móvil", color: "text-success", bg: "bg-success-muted" },
  sim_reader: { icon: CreditCard, label: "Lector SIM", color: "text-warning", bg: "bg-warning-muted" },
  card_reader: { icon: Layers, label: "Lector Tarjetas", color: "text-primary", bg: "bg-primary-muted" },
  webcam: { icon: Camera, label: "Cámara Web", color: "text-text-secondary", bg: "bg-elevated" },
  keyboard: { icon: Keyboard, label: "Teclado", color: "text-text-secondary", bg: "bg-elevated" },
  unknown: { icon: HelpCircle, label: "Desconocido", color: "text-text-muted", bg: "bg-elevated" },
};

export default function USBDetection() {
  const [selectedDevice, setSelectedDevice] = useState<USBDevice | null>(null);
  const { addToast } = useToast();

  const { data: devices, isLoading, refetch, isRefetching } = useQuery<USBDevice[]>({
    queryKey: ["usb-devices"],
    queryFn: () => api.usb.listDevices(),
    refetchInterval: 2000,
    refetchIntervalInBackground: false,
  });

  const handleAnalyze = (_device: USBDevice) => {
    addToast(
      "warning",
      "El analisis USB directo no esta implementado. Registre la evidencia y use el flujo de adquisicion sobre su ruta."
    );
  };

  const handleAcquire = (_device: USBDevice) => {
    addToast(
      "warning",
      "La adquisicion USB directa no esta implementada. Registre la evidencia del dispositivo y ejecute la adquisicion desde su caso."
    );
  };

  const deviceList = devices ?? [];

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-4">
          <div className="w-12 h-12 rounded-xl bg-primary-muted flex items-center justify-center">
            <Usb className="w-6 h-6 text-primary" aria-hidden="true" />
          </div>
          <div>
            <h1 className="text-heading font-bold">Detección USB</h1>
            <p className="text-body text-text-secondary">
              Detección automática de dispositivos conectados
            </p>
          </div>
        </div>
        <div className="flex items-center gap-3">
          <div className={cn(
            "flex items-center gap-2 px-3 py-1.5 rounded-lg text-caption font-medium",
            isRefetching ? "bg-info-muted text-info" : deviceList.length > 0 ? "bg-success-muted text-success" : "bg-elevated text-text-muted"
          )}>
            {isRefetching ? (
              <Loader2 className="w-3.5 h-3.5 animate-spin" aria-hidden="true" />
            ) : deviceList.length > 0 ? (
              <Wifi className="w-3.5 h-3.5" aria-hidden="true" />
            ) : (
              <WifiOff className="w-3.5 h-3.5" aria-hidden="true" />
            )}
            {isRefetching ? "Escaneando..." : deviceList.length > 0 ? `${deviceList.length} dispositivo(s)` : "Sin dispositivos"}
          </div>
          <button
            onClick={() => refetch()}
            disabled={isRefetching}
            className="btn-secondary flex items-center gap-2 disabled:opacity-50"
            aria-label="Refrescar lista de dispositivos"
          >
            <RefreshCw className={cn("w-4 h-4", isRefetching && "animate-spin")} aria-hidden="true" />
            Refrescar
          </button>
        </div>
      </div>

      {isLoading ? (
        <div className="card flex items-center justify-center py-16">
          <Loader2 className="w-8 h-8 text-primary animate-spin" aria-hidden="true" />
          <span className="ml-3 text-body text-text-secondary">Escaneando dispositivos USB...</span>
        </div>
      ) : deviceList.length === 0 ? (
        <div className="card flex flex-col items-center justify-center py-16 text-center">
          <div className="w-16 h-16 rounded-2xl bg-elevated flex items-center justify-center mb-4">
            <Usb className="w-8 h-8 text-text-muted" strokeWidth={1.5} />
          </div>
          <h3 className="text-small-heading font-semibold text-text-primary mb-1">
            No se detectaron dispositivos
          </h3>
          <p className="text-body text-text-secondary max-w-sm">
            Conecte un dispositivo USB y pulse Refrescar para comenzar el análisis forense
          </p>
        </div>
      ) : (
        <div className="grid grid-cols-3 gap-6">
          <div className="col-span-2 space-y-3">
            {deviceList.map((device: USBDevice) => {
              const config = deviceTypeConfig[device.type as USBDeviceType];
              const Icon = config.icon;
              const isSelected = selectedDevice?.id === device.id;

              return (
                <div
                  key={device.id}
                  onClick={() => setSelectedDevice(device)}
                  className={cn(
                    "card cursor-pointer transition-all duration-150 hover:border-primary/50",
                    isSelected && "ring-1 ring-primary border-primary"
                  )}
                  role="button"
                  tabIndex={0}
                  aria-selected={isSelected}
                  onKeyDown={(e) => {
                    if (e.key === "Enter" || e.key === " ") {
                      e.preventDefault();
                      setSelectedDevice(device);
                    }
                  }}
                >
                  <div className="flex items-center gap-4">
                    <div className={cn("w-12 h-12 rounded-xl flex items-center justify-center shrink-0", config.bg)}>
                      <Icon className={cn("w-6 h-6", config.color)} aria-hidden="true" />
                    </div>
                    <div className="flex-1 min-w-0">
                      <div className="flex items-center gap-2 mb-1">
                        <h3 className="text-body font-semibold text-text-primary truncate">
                          {device.name}
                        </h3>
                        <span className={cn("badge text-caption", config.bg, config.color)}>
                          {config.label}
                        </span>
                      </div>
                      <div className="flex items-center gap-4 text-caption text-text-muted">
                        <span className="font-mono">VID: {device.vendor_id}</span>
                        <span className="font-mono">PID: {device.product_id}</span>
                        <span className="font-mono">S/N: {device.serial_number}</span>
                        {device.capacity_bytes > 0 && (
                          <span>{formatBytes(device.capacity_bytes)}</span>
                        )}
                      </div>
                      {device.mount_point && (
                        <p className="text-caption text-text-muted mt-1 font-mono">
                          Montado en: {device.mount_point}
                        </p>
                      )}
                    </div>
                    <div className="flex items-center gap-2 shrink-0">
                      <button
                        onClick={(e) => { e.stopPropagation(); handleAnalyze(device); }}
                        className="btn-secondary px-3 py-1.5 text-caption flex items-center gap-1.5"
                        aria-label={`Analizar ${device.name}`}
                      >
                        <Search className="w-3.5 h-3.5" aria-hidden="true" />
                        Analizar
                      </button>
                      <button
                        onClick={(e) => { e.stopPropagation(); handleAcquire(device); }}
                        className="btn-primary px-3 py-1.5 text-caption flex items-center gap-1.5"
                        aria-label={`Adquirir imagen forense de ${device.name}`}
                      >
                        <Download className="w-3.5 h-3.5" aria-hidden="true" />
                        Adquirir
                      </button>
                    </div>
                  </div>
                </div>
              );
            })}
          </div>

          <div className="card space-y-4">
            <h2 className="text-small-heading font-semibold">Detalles del Dispositivo</h2>
            {selectedDevice ? (
              <div className="space-y-3">
                <div className="flex items-center gap-3">
                  {(() => {
                    const config = deviceTypeConfig[selectedDevice.type];
                    const Icon = config.icon;
                    return (
                      <div className={cn("w-10 h-10 rounded-lg flex items-center justify-center", config.bg)}>
                        <Icon className={cn("w-5 h-5", config.color)} aria-hidden="true" />
                      </div>
                    );
                  })()}
                  <div>
                    <p className="text-body font-medium">{selectedDevice.name}</p>
                    <p className="text-caption text-text-muted">{deviceTypeConfig[selectedDevice.type].label}</p>
                  </div>
                </div>

                <div className="bg-base rounded-lg p-3 space-y-2 text-caption">
                  <div className="flex justify-between">
                    <span className="text-text-muted">ID</span>
                    <code className="font-mono text-text-secondary">{selectedDevice.id}</code>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-text-muted">Vendor ID</span>
                    <code className="font-mono text-text-secondary">{selectedDevice.vendor_id}</code>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-text-muted">Product ID</span>
                    <code className="font-mono text-text-secondary">{selectedDevice.product_id}</code>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-text-muted">Nº Serie</span>
                    <code className="font-mono text-text-secondary">{selectedDevice.serial_number}</code>
                  </div>
                  {selectedDevice.capacity_bytes > 0 && (
                    <div className="flex justify-between">
                      <span className="text-text-muted">Capacidad</span>
                      <span className="text-text-secondary">{formatBytes(selectedDevice.capacity_bytes)}</span>
                    </div>
                  )}
                  {selectedDevice.mount_point && (
                    <div className="flex justify-between">
                      <span className="text-text-muted">Punto de montaje</span>
                      <code className="font-mono text-text-secondary">{selectedDevice.mount_point}</code>
                    </div>
                  )}
                  <div className="flex justify-between">
                    <span className="text-text-muted">Escritura</span>
                    <span className="text-warning">
                      No verificado por el backend
                    </span>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-text-muted">Conectado</span>
                    <span className="text-text-secondary">
                      {selectedDevice.connected_at
                        ? new Date(selectedDevice.connected_at).toLocaleTimeString("es-ES")
                        : "no reportado"}
                    </span>
                  </div>
                </div>

                <div className="space-y-2">
                  <button
                    onClick={() => handleAnalyze(selectedDevice)}
                    className="btn-secondary w-full flex items-center justify-center gap-2"
                  >
                    <Search className="w-4 h-4" aria-hidden="true" />
                    Analizar Dispositivo
                  </button>
                  <button
                    onClick={() => handleAcquire(selectedDevice)}
                    className="btn-primary w-full flex items-center justify-center gap-2"
                  >
                    <Play className="w-4 h-4" aria-hidden="true" />
                    Adquisición Forense
                  </button>
                </div>
              </div>
            ) : (
              <div className="flex flex-col items-center justify-center py-8 text-center">
                <Usb className="w-8 h-8 text-text-muted mb-2" strokeWidth={1.5} aria-hidden="true" />
                <p className="text-caption text-text-muted">
                  Seleccione un dispositivo para ver sus detalles
                </p>
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
