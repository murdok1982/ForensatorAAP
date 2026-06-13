import {
  LayoutDashboard,
  FolderOpen,
  HardDrive,
  Cpu,
  Smartphone,
  Network,
  FileText,
  CircuitBoard,
  Settings,
  Shield,
  Usb,
  Search,
  Wrench,
  type LucideIcon,
} from "lucide-react";
import { NavLink } from "react-router-dom";
import { cn } from "@/lib/utils";

interface NavItemDef {
  to: string;
  icon: LucideIcon;
  label: string;
  end?: boolean;
}

const navItems: NavItemDef[] = [
  { to: "/", icon: LayoutDashboard, label: "Dashboard", end: true },
  { to: "/cases", icon: FolderOpen, label: "Casos", end: false },
  { to: "/usb", icon: Usb, label: "Detección USB", end: false },
];

const moduleItems: NavItemDef[] = [
  { to: "/module/disk", icon: HardDrive, label: "Disk Imaging" },
  { to: "/module/memory", icon: Cpu, label: "Memory Forensics" },
  { to: "/module/mobile", icon: Smartphone, label: "Mobile Forensics" },
  { to: "/module/network", icon: Network, label: "Network Forensics" },
  { to: "/module/logs", icon: FileText, label: "Log Analysis" },
  { to: "/module/firmware", icon: CircuitBoard, label: "Firmware/IoT" },
  { to: "/disk-imaging", icon: HardDrive, label: "Disk Imaging Pro" },
  { to: "/sleuthkit", icon: Search, label: "SleuthKit Analysis" },
  { to: "/extraction-techniques", icon: Wrench, label: "Extraction Techniques" },
];

const bottomItems: NavItemDef[] = [
  { to: "/reports", icon: FileText, label: "Informes" },
  { to: "/settings", icon: Settings, label: "Configuracion" },
];

function NavItem({ item }: { item: NavItemDef }) {
  return (
    <NavLink
      to={item.to}
      end={item.end}
      className={({ isActive }) =>
        cn(
          "flex items-center gap-3 px-3 py-2 rounded-lg text-body font-medium transition-colors duration-150",
          isActive
            ? "bg-primary-muted text-primary border-l-2 border-primary"
            : "text-text-secondary hover:bg-elevated hover:text-text-primary"
        )
      }
    >
      <item.icon className="w-5 h-5" aria-hidden="true" />
      {item.label}
    </NavLink>
  );
}

function NavSection({ title, items }: { title: string; items: NavItemDef[] }) {
  return (
    <>
      <p className="text-caption text-text-muted font-medium px-3 py-2 uppercase tracking-wider" aria-hidden="true">
        {title}
      </p>
      <div className="space-y-0.5">
        {items.map((item) => (
          <NavItem key={item.to} item={item} />
        ))}
      </div>
    </>
  );
}

export default function Sidebar() {
  return (
    <aside className="w-60 h-screen bg-surface border-r border-border flex flex-col" role="navigation" aria-label="Navegacion principal">
      <div className="p-4 border-b border-border">
        <div className="flex items-center gap-2">
          <Shield className="w-7 h-7 text-primary" aria-hidden="true" />
          <div>
            <h1 className="text-small-heading font-bold text-text-primary">ForensatorAAP</h1>
            <p className="text-caption text-text-muted">Digital Forensics Platform</p>
          </div>
        </div>
      </div>

      <nav className="flex-1 overflow-y-auto p-2 space-y-0.5">
        <NavSection title="Principal" items={navItems} />
        <div className="mt-4">
          <NavSection title="Modulos Forenses" items={moduleItems} />
        </div>
      </nav>

      <div className="border-t border-border p-2">
        <NavSection title="" items={bottomItems} />
      </div>
    </aside>
  );
}
