import { useQuery } from "@tanstack/react-query";
import { api } from "@/lib/api";
import type { Case, DashboardMetrics, USBDevice, ForensicAlert } from "@/lib/types";
import {
  FolderOpen,
  AlertTriangle,
  HardDrive,
  Activity,
  CheckCircle,
  ArrowRight,
  Usb,
  Bell,
  Shield,
  Cpu,
  Smartphone,
  Network,
  Wrench,
} from "lucide-react";
import { Link } from "react-router-dom";
import { cn, getPriorityColor, getStatusColor, formatDate } from "@/lib/utils";
import {
  AreaChart,
  Area,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  ResponsiveContainer,
} from "recharts";

const quickModules = [
  { to: "/usb", label: "Detección USB", icon: Usb, color: "text-primary", desc: "Dispositivos conectados" },
  { to: "/module/disk", label: "Disk Imaging", icon: HardDrive, color: "text-info", desc: "Adquisición forense" },
  { to: "/module/memory", label: "Memory", icon: Cpu, color: "text-warning", desc: "Volatility 3" },
  { to: "/module/mobile", label: "Mobile", icon: Smartphone, color: "text-success", desc: "Android/iOS" },
  { to: "/module/network", label: "Network", icon: Network, color: "text-primary", desc: "tshark/PCAP" },
  { to: "/extraction-techniques", label: "Extracción", icon: Wrench, color: "text-warning", desc: "Todas las técnicas" },
];


export default function Dashboard() {
  const { data: metrics, isLoading: metricsLoading } = useQuery<DashboardMetrics>({
    queryKey: ["dashboard-metrics"],
    queryFn: () => api.dashboard.getMetrics(),
  });

  const { data: cases } = useQuery<Case[]>({
    queryKey: ["cases"],
    queryFn: () => api.cases.list(),
  });

  const { data: usbDevices } = useQuery<USBDevice[]>({
    queryKey: ["usb-devices"],
    queryFn: () => api.usb.listDevices(),
    refetchInterval: 5000,
  });

  const { data: alerts } = useQuery<ForensicAlert[]>({
    queryKey: ["forensic-alerts"],
    queryFn: () => api.alerts.list(),
  });

  const displayMetrics = metrics;

  const statCards = [
    {
      label: "Casos Activos",
      value: displayMetrics?.active_cases ?? "—",
      icon: FolderOpen,
      color: "text-primary",
      bg: "bg-primary-muted",
    },
    {
      label: "Dispositivos USB",
      value: displayMetrics?.connected_devices ?? "—",
      icon: Usb,
      color: "text-info",
      bg: "bg-info-muted",
    },
    {
      label: "Análisis en Progreso",
      value: displayMetrics?.analyses_in_progress ?? "—",
      icon: Activity,
      color: "text-warning",
      bg: "bg-warning-muted",
    },
    {
      label: "Completados Hoy",
      value: displayMetrics?.completed_today ?? "—",
      icon: CheckCircle,
      color: "text-success",
      bg: "bg-success-muted",
    },
  ];

  const actividadSemanal = (cases ?? []).reduce<{ name: string; casos: number; analisis: number; extracciones: number }[]>(
    (acc: { name: string; casos: number; analisis: number; extracciones: number }[], c: Case) => {
      const fecha = new Date(c.updated_at);
      const dia = fecha.toLocaleDateString("es-ES", { weekday: "short" });
      const existente = acc.find((a: { name: string }) => a.name === dia);
      if (existente) {
        existente.casos += 1;
        if (c.status === "in_progress") existente.analisis += 1;
      } else {
        acc.push({
          name: dia,
          casos: 1,
          analisis: c.status === "in_progress" ? 1 : 0,
          extracciones: 0,
        });
      }
      return acc;
    },
    []
  );

  const implementedTechniques = [
    "RAW con verificación independiente",
    "E01 mediante ewfacquire/ewfverify",
    "AFF4 mediante aff4imager",
    "The Sleuth Kit (filesystem, timeline)",
    "Volatility 3 (plugins de memoria)",
    "PhotoRec (file carving)",
    "Firmware (binwalk/strings)",
    "PCAP (tshark)",
    "Artefactos Windows/Linux/macOS",
    "Navegadores Chrome/Firefox",
    "Detección de cifrado",
    "Indicadores antiforenses",
  ];

  const unreadAlerts = (alerts ?? []).filter((a: ForensicAlert) => !a.read);

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-heading font-bold">Dashboard</h1>
          <p className="text-body text-text-secondary">
            Resumen de actividad forense en tiempo real
          </p>
        </div>
        <Link
          to="/usb"
          className={cn(
            "flex items-center gap-2 px-3 py-1.5 rounded-lg text-caption font-medium transition-colors",
            (usbDevices?.length ?? 0) > 0 ? "bg-success-muted text-success" : "bg-elevated text-text-muted"
          )}
        >
          <Usb className="w-3.5 h-3.5" aria-hidden="true" />
          {usbDevices?.length ?? 0} USB conectado(s)
        </Link>
      </div>

      <div className="grid grid-cols-4 gap-4">
        {statCards.map((card) => (
          <div key={card.label} className="card flex items-center gap-4">
            <div className={cn("w-12 h-12 rounded-xl flex items-center justify-center", card.bg)}>
              <card.icon className={cn("w-6 h-6", card.color)} />
            </div>
            <div>
              <p className="text-title font-bold">
                {metricsLoading ? "—" : card.value}
              </p>
              <p className="text-caption text-text-secondary">{card.label}</p>
            </div>
          </div>
        ))}
      </div>

      <div className="grid grid-cols-3 gap-4">
        <div className="card col-span-2">
          <h2 className="text-small-heading font-semibold mb-4">Actividad Semanal</h2>
          {actividadSemanal.length > 0 ? (
            <ResponsiveContainer width="100%" height={240}>
              <AreaChart data={actividadSemanal}>
                <defs>
                  <linearGradient id="colorCasos" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="5%" stopColor="#06a7ef" stopOpacity={0.3} />
                    <stop offset="95%" stopColor="#06a7ef" stopOpacity={0} />
                  </linearGradient>
                  <linearGradient id="colorAnalisis" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="5%" stopColor="#12b76a" stopOpacity={0.3} />
                    <stop offset="95%" stopColor="#12b76a" stopOpacity={0} />
                  </linearGradient>
                </defs>
                <CartesianGrid strokeDasharray="3 3" stroke="#2a3148" />
                <XAxis dataKey="name" stroke="#667085" fontSize={12} />
                <YAxis stroke="#667085" fontSize={12} />
                <Tooltip
                  contentStyle={{
                    backgroundColor: "#131825",
                    border: "1px solid #2a3148",
                    borderRadius: "8px",
                    color: "#e4e7ec",
                  }}
                />
                <Area
                  type="monotone"
                  dataKey="casos"
                  stroke="#06a7ef"
                  fillOpacity={1}
                  fill="url(#colorCasos)"
                  name="Casos"
                />
                <Area
                  type="monotone"
                  dataKey="analisis"
                  stroke="#12b76a"
                  fillOpacity={1}
                  fill="url(#colorAnalisis)"
                  name="Análisis"
                />
              </AreaChart>
            </ResponsiveContainer>
          ) : (
            <div className="flex items-center justify-center h-60 text-text-muted">
              <p className="text-body">Sin datos de actividad</p>
            </div>
          )}
        </div>

        <div className="card">
          <h2 className="text-small-heading font-semibold mb-4">Acceso Rápido</h2>
          <div className="space-y-2">
            {quickModules.map((mod) => (
              <Link
                key={mod.to}
                to={mod.to}
                className="flex items-center justify-between p-3 rounded-lg bg-elevated hover:bg-border transition-colors duration-150 group"
              >
                <div className="flex items-center gap-3">
                  <mod.icon className={cn("w-5 h-5", mod.color)} />
                  <div>
                    <span className="text-body font-medium block">{mod.label}</span>
                    <span className="text-caption text-text-muted">{mod.desc}</span>
                  </div>
                </div>
                <ArrowRight className="w-4 h-4 text-text-muted group-hover:text-primary transition-colors" />
              </Link>
            ))}
          </div>
        </div>
      </div>

      <div className="grid grid-cols-3 gap-4">
        <div className="card">
          <h2 className="text-small-heading font-semibold mb-4">Tipos de Evidencia</h2>
          <div className="flex flex-col items-center justify-center h-48 text-center">
            <HardDrive className="w-8 h-8 text-text-muted mb-2" aria-hidden="true" />
            <p className="text-caption text-text-muted max-w-xs">
              Este panel no tiene una consulta agregada de evidencias. No se muestran porcentajes simulados.
            </p>
            <Link to="/cases" className="text-caption text-primary hover:underline mt-2">
              Abrir un caso para ver su evidencia real
            </Link>
          </div>
        </div>

        <div className="card">
          <h2 className="text-small-heading font-semibold mb-4">Capacidades implementadas</h2>
          <p className="text-caption text-text-muted mb-3">
            Catálogo de adaptadores reales. No es un contador de uso.
          </p>
          <ul className="space-y-1 max-h-60 overflow-y-auto">
            {implementedTechniques.map((technique) => (
              <li key={technique} className="flex items-center gap-2 text-caption text-text-secondary">
                <CheckCircle className="w-3.5 h-3.5 text-success shrink-0" aria-hidden="true" />
                {technique}
              </li>
            ))}
          </ul>
        </div>

        <div className="card">
          <div className="flex items-center justify-between mb-4">
            <h2 className="text-small-heading font-semibold flex items-center gap-2">
              <Bell className="w-4 h-4 text-warning" aria-hidden="true" />
              Alertas
              {unreadAlerts.length > 0 && (
                <span className="bg-error text-base text-caption px-1.5 py-0.5 rounded-full font-bold">
                  {unreadAlerts.length}
                </span>
              )}
            </h2>
          </div>
          <div className="space-y-2 max-h-60 overflow-y-auto">
            {(alerts ?? []).length > 0 ? (
              (alerts ?? []).map((alert: ForensicAlert) => (
                <div
                  key={alert.id}
                  className={cn(
                    "p-2.5 rounded-lg text-caption transition-colors",
                    !alert.read ? "bg-elevated" : "bg-base"
                  )}
                >
                  <div className="flex items-center gap-2 mb-1">
                    {alert.type === "success" && <CheckCircle className="w-3.5 h-3.5 text-success shrink-0" aria-hidden="true" />}
                    {alert.type === "info" && <Shield className="w-3.5 h-3.5 text-info shrink-0" aria-hidden="true" />}
                    {alert.type === "warning" && <AlertTriangle className="w-3.5 h-3.5 text-warning shrink-0" aria-hidden="true" />}
                    {alert.type === "error" && <AlertTriangle className="w-3.5 h-3.5 text-error shrink-0" aria-hidden="true" />}
                    <span className="font-medium text-text-primary">{alert.title}</span>
                    {!alert.read && <div className="w-1.5 h-1.5 rounded-full bg-primary ml-auto shrink-0" />}
                  </div>
                  <p className="text-text-secondary pl-5.5">{alert.message}</p>
                  <p className="text-text-muted pl-5.5 mt-1">{formatDate(alert.timestamp)}</p>
                </div>
              ))
            ) : (
              <div className="flex flex-col items-center justify-center py-8 text-center">
                <Bell className="w-6 h-6 text-text-muted mb-2" strokeWidth={1.5} aria-hidden="true" />
                <p className="text-caption text-text-muted">Sin alertas</p>
              </div>
            )}
          </div>
        </div>
      </div>

      <div className="card">
        <div className="flex items-center justify-between mb-4">
          <h2 className="text-small-heading font-semibold">Casos Recientes</h2>
          <Link to="/cases" className="text-caption text-primary hover:underline flex items-center gap-1">
            Ver todos <ArrowRight className="w-3 h-3" />
          </Link>
        </div>
        <div className="space-y-2">
          {(cases || []).slice(0, 5).map((c: Case) => (
            <Link
              key={c.id}
              to={`/cases/${c.id}`}
              className="flex items-center justify-between p-3 rounded-lg hover:bg-elevated transition-colors duration-150"
            >
              <div className="flex items-center gap-3">
                <div className={cn("w-2 h-2 rounded-full", c.priority === "critical" ? "bg-error" : c.priority === "high" ? "bg-warning" : "bg-info")} />
                <div>
                  <p className="text-body font-medium">{c.case_number}</p>
                  <p className="text-caption text-text-secondary truncate max-w-md">{c.title}</p>
                </div>
              </div>
              <div className="flex items-center gap-3">
                <span className={cn(getStatusColor(c.status))}>{c.status.replace("_", " ")}</span>
                <span className={cn("text-caption font-medium", getPriorityColor(c.priority))}>
                  {c.priority}
                </span>
                <span className="text-caption text-text-muted">{formatDate(c.updated_at)}</span>
              </div>
            </Link>
          ))}
          {(!cases || cases.length === 0) && (
            <div className="flex items-center justify-center py-8 text-text-muted">
              <p className="text-body">No hay casos registrados</p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
