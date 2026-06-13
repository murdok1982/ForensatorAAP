export interface User {
  id: string;
  username: string;
  full_name: string;
  badge_number: string;
  agency: string;
}

export interface LoginResponse {
  user: User;
  token: string;
}

export interface Case {
  id: string;
  case_number: string;
  title: string;
  description: string;
  examiner_id: string;
  status: "open" | "in_progress" | "closed";
  priority: "low" | "medium" | "high" | "critical";
  created_at: string;
  updated_at: string;
  closed_at: string | null;
  evidence_count?: number;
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
  description: string;
  source_type: "disk" | "mobile" | "memory" | "network" | "firmware";
  source_path: string;
  acquisition_method: string;
  sha256_hash: string;
  md5_hash: string;
  size_bytes: number;
  acquired_at: string;
  acquired_by: string;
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
}

export interface AnalysisResult {
  analysis_id: string;
  evidence_id: string;
  module: string;
  status: string;
  message: string;
}

export interface MobileDevice {
  name: string;
  type: "android" | "ios";
  serial: string;
  state: string;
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

export type USBDeviceType = "mass_storage" | "mobile" | "sim_reader" | "card_reader" | "webcam" | "keyboard" | "unknown";

export interface USBDevice {
  id: string;
  name: string;
  type: USBDeviceType;
  vendor_id: string;
  product_id: string;
  serial_number: string;
  capacity_bytes: number;
  mount_point: string | null;
  is_writable: boolean;
  connected_at: string;
}

export type DiskImagingFormat = "raw" | "e01" | "aff4" | "raw_split";
export type DiskImagingCompression = "none" | "gzip" | "bzip2" | "lz4" | "zstd";
export type DiskImagingState = "idle" | "configuring" | "imaging" | "verifying" | "completed" | "failed";

export interface DiskImagingConfig {
  source_device: string;
  dest_path: string;
  format: DiskImagingFormat;
  compression: DiskImagingCompression;
  verify_hashes: boolean;
  block_size: number;
}

export interface DiskImagingProgress {
  state: DiskImagingState;
  bytes_processed: number;
  total_bytes: number;
  percentage: number;
  speed_mbps: number;
  eta_seconds: number;
  current_phase: "imaging" | "verifying" | "idle";
  source_hash_sha256: string | null;
  source_hash_md5: string | null;
  dest_hash_sha256: string | null;
  dest_hash_md5: string | null;
  hashes_match: boolean | null;
  log_entries: string[];
  error_message: string | null;
}

export interface SleuthKitFilesystemInfo {
  fs_type: string;
  block_size: number;
  block_count: number;
  root_inode: number;
  first_inode: number;
  last_inode: number;
  inode_count: number;
  journal_inode: number | null;
  volume_name: string;
  volume_serial: string;
}

export interface SleuthKitFileEntry {
  inode: number;
  name: string;
  full_path: string;
  type: "file" | "directory" | "link" | "special";
  size_bytes: number;
  mtime: string | null;
  atime: string | null;
  ctime: string | null;
  crtime: string | null;
  is_allocated: boolean;
  is_deleted: boolean;
  sha256: string | null;
  md5: string | null;
  permissions: string;
  uid: number;
  gid: number;
  children?: SleuthKitFileEntry[];
}

export interface SleuthKitTimelineEvent {
  timestamp: string;
  type: "MACB" | "M" | "A" | "C" | "B";
  inode: number;
  file_path: string;
  file_size: number;
  is_deleted: boolean;
  metadata: string;
}

export interface SleuthKitAnalysisResult {
  filesystem_info: SleuthKitFilesystemInfo | null;
  file_tree: SleuthKitFileEntry[];
  timeline: SleuthKitTimelineEvent[];
  deleted_files: SleuthKitFileEntry[];
  total_files: number;
  total_deleted: number;
  total_size_bytes: number;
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
  parameters: ExtractionParameter[];
  is_available: boolean;
}

export interface ExtractionParameter {
  name: string;
  label: string;
  type: "text" | "number" | "select" | "checkbox" | "filepath";
  default_value: string | number | boolean;
  options?: string[];
  required: boolean;
}

export interface ExtractionJob {
  id: string;
  technique_id: string;
  technique_name: string;
  category: ExtractionCategory;
  status: "pending" | "running" | "completed" | "failed" | "cancelled";
  progress_percentage: number;
  started_at: string | null;
  completed_at: string | null;
  log_entries: string[];
  results: ExtractionResult | null;
  error_message: string | null;
  evidence_id: string;
}

export interface ExtractionResult {
  summary: string;
  findings_count: number;
  output_files: string[];
  artifacts_found: number;
  export_formats: string[];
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

export interface ActivityDataPoint {
  name: string;
  casos: number;
  analisis: number;
  extracciones: number;
}

export interface EvidenceTypeDistribution {
  type: string;
  count: number;
  color: string;
}

export interface TechniqueUsage {
  name: string;
  count: number;
  category: ExtractionCategory;
}
