export interface User {
  id: string;
  username: string;
  full_name: string | null;
  badge_number: string | null;
  agency: string | null;
  created_at: string;
  role: "ADMINISTRATOR" | "SUPERVISOR" | "EXAMINER" | "ANALYST" | "AUDITOR" | "READ_ONLY";
  is_active: boolean;
  must_change_password: boolean;
  password_changed_at: string | null;
}

export interface LoginResponse {
  user: User;
  token: string;
}

export interface BootstrapStatus {
  bootstrap_required: boolean;
  active_administrators: number;
}

export interface BootstrapRequest {
  username: string;
  password: string;
  fullName: string;
  badgeNumber?: string;
  agency?: string;
}

export interface Case {
  id: string;
  case_number: string;
  title: string;
  description: string | null;
  examiner_id: string;
  status: "open" | "in_progress" | "closed" | "archived";
  priority: "low" | "medium" | "high" | "critical" | null;
  created_at: string;
  updated_at: string;
  closed_at: string | null;
  deleted_at: string | null;
  legal_hold: boolean;
  archived_at: string | null;
  created_by: string | null;
}

export interface NewCase {
  case_number: string;
  title: string;
  description: string;
  priority: "low" | "medium" | "high" | "critical";
}

export interface Evidence {
  id: string;
  case_id: string;
  item_number: string;
  description: string | null;
  source_type: "disk" | "mobile" | "memory" | "network" | "firmware" | "file" | "other";
  source_path: string | null;
  acquisition_method: string | null;
  sha256_hash: string | null;
  sha512_hash: string | null;
  md5_hash: string | null;
  size_bytes: number | null;
  acquired_at: string;
  acquired_by: string;
  status: string;
  verification_status: "VERIFIED" | "UNVERIFIED" | "FAILED" | string;
  storage_path: string | null;
  is_working_copy: boolean;
  parent_evidence_id: string | null;
  deleted_at: string | null;
  legal_hold: boolean;
  updated_at: string | null;
  operation_id: string | null;
}

export interface Analysis {
  id: string;
  evidence_id: string;
  module: string;
  status: "pending" | "running" | "completed" | "failed";
  started_at: string | null;
  completed_at: string | null;
  findings_json: string | null;
  report_excerpt: string | null;
  error_message: string | null;
  operation_id: string | null;
}

export interface CustodyRecord {
  id: string;
  evidence_id: string;
  action: string;
  actor_id: string;
  timestamp: string;
  location: string | null;
  notes: string | null;
  previous_hash: string | null;
  current_hash: string;
}

export interface Report {
  id: string;
  case_id: string;
  report_type: "technical" | "executive";
  title: string;
  content_json: string | null;
  pdf_path: string | null;
  html_path: string | null;
  generated_at: string;
  generated_by: string;
  manifest_path: string | null;
  report_hash: string | null;
  manifest_hash: string | null;
  status: "DRAFT" | "FINAL" | string;
  report_version: string;
}

export interface AnalysisResult {
  analysis_id: string;
  evidence_id: string;
  module: string;
  status: string;
  message: string;
}

export interface EvidenceVerification {
  evidence_id: string;
  status: "VERIFIED" | "FAILED" | "UNVERIFIED" | string;
  expected_sha256: string | null;
  actual_sha256: string | null;
  checked_at: string;
  error: string | null;
}

export interface MobileDevice {
  id: string;
  name: string;
  device_type: string;
  os_version: string | null;
  serial: string | null;
}

export interface DashboardStats {
  total_cases: number;
  active_cases: number;
  pending_evidences: number;
  analyses_in_progress: number;
  completed_today: number;
}

export interface AppSettings {
  perfil: {
    nombreCompleto: string;
    numeroPlaca: string;
    agencia: string;
  };
  seguridad: {
    algoritmoHash: string;
    cifradoBD: string;
    autobloqueoMinutos: number;
  };
  herramientas: {
    dd: string;
    volatility: string;
    adb: string;
    binwalk: string;
    tshark: string;
  };
  almacenamiento: {
    directorioCasos: string;
    directorioImagenes: string;
    directorioInformes: string;
    directorioTemporal: string;
  };
}

export type USBDeviceType =
  | "mass_storage"
  | "mobile"
  | "sim_reader"
  | "card_reader"
  | "webcam"
  | "keyboard"
  | "unknown";

export interface USBDevice {
  id: string;
  name: string;
  type: USBDeviceType;
  vendor_id: string;
  product_id: string;
  serial_number: string;
  capacity_bytes: number;
  mount_point: string | null;
  device_path: string;
  is_writable: boolean;
  connected_at: string;
}

export type DiskImagingFormat = "raw" | "e01" | "aff4";

export interface DiskImagingProgress {
  state: "imaging" | "completed" | "failed";
  percent: number;
  bytes_processed: number;
  total_bytes: number | null;
  message: string;
  error: string | null;
}

export interface SleuthKitFileEntry {
  inode: number;
  name: string;
  path: string;
  size: number;
  mtime: string;
  atime: string;
  ctime: string;
  crtime: string;
  is_deleted: boolean;
  sha256: string | null;
}

export interface SleuthKitTimelineEvent {
  timestamp: string;
  mtime: boolean;
  atime: boolean;
  ctime: boolean;
  crtime: boolean;
  file_name: string;
  inode: number;
}

export type ExtractionCategory =
  | "disk_filesystem"
  | "memory"
  | "mobile"
  | "network"
  | "firmware_iot"
  | "os_artifacts"
  | "browser_cloud"
  | "email"
  | "encryption"
  | "anti_forensics";

export interface ExtractionTechnique {
  id: string;
  name: string;
  category: ExtractionCategory;
  description: string;
  tool_name: string;
  required_inputs: string[];
}

export interface ForensicAlert {
  id: string;
  type: "info" | "warning" | "error" | "success";
  title: string;
  message: string;
  timestamp: string;
  read: boolean;
  related_entity_id?: string;
  related_entity_type?: string;
}

export interface DashboardMetrics {
  total_cases: number;
  active_cases: number;
  connected_devices: number;
  analyses_in_progress: number;
  completed_today: number;
  evidences_processed: number;
  pending_evidences: number;
  critical_alerts: number;
}
