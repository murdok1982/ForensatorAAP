import type {
  Case,
  NewCase,
  Evidence,
  AnalysisResult,
  MobileDevice,
  Report,
  CustodyRecord,
  DashboardMetrics,
  USBDevice,
  USBDeviceType,
  DiskImagingProgress,
  SleuthKitFileEntry,
  SleuthKitTimelineEvent,
  ForensicAlert,
  User,
  LoginResponse,
  BootstrapStatus,
  BootstrapRequest,
  EvidenceVerification,
  Analysis,
} from "./types";
import { getToken } from "./tokenManager";

/**
 * There is no mock fallback. If the UI is opened outside the Tauri shell, every
 * call fails with an explicit error instead of silently returning fabricated
 * forensic data.
 */
const isTauri = typeof window !== "undefined" && "__TAURI__" in window;

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri) {
    throw new Error(
      `La operacion "${cmd}" requiere la aplicacion de escritorio ForensatorAAP. ` +
        "Ejecute la app con Tauri; no se muestran datos simulados."
    );
  }
  const { invoke: tauriInvoke } = await import("@tauri-apps/api/core");
  return tauriInvoke<T>(cmd, args);
}

function authInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const token = getToken() || "";
  return invoke<T>(cmd, { ...args, token });
}

interface BackendUSBDevice {
  id: string;
  name: string;
  device_type: "MassStorage" | "Mobile" | "SIMReader" | "Other";
  vendor_id: string;
  product_id: string;
  serial_number: string;
  capacity_bytes: number | null;
  mount_point: string | null;
  device_path: string;
}

function mapUsbType(value: BackendUSBDevice["device_type"]): USBDeviceType {
  switch (value) {
    case "MassStorage":
      return "mass_storage";
    case "Mobile":
      return "mobile";
    case "SIMReader":
      return "sim_reader";
    default:
      return "unknown";
  }
}

export const api = {
  auth: {
    bootstrapStatus: () => invoke<BootstrapStatus>("bootstrap_status"),
    bootstrapAdministrator: (data: BootstrapRequest) =>
      invoke<LoginResponse>("bootstrap_administrator", {
        username: data.username,
        password: data.password,
        fullName: data.fullName,
        badgeNumber: data.badgeNumber,
        agency: data.agency,
      }),
    login: (username: string, password: string) =>
      invoke<LoginResponse>("login", { username, password }),
    logout: (token: string) => invoke<void>("logout", { token }),
    getCurrentUser: (token: string) => invoke<User>("get_current_user", { token }),
    changePassword: (currentPassword: string, newPassword: string) =>
      authInvoke<void>("change_password", { currentPassword, newPassword }),
  },
  cases: {
    list: () => authInvoke<Case[]>("list_cases"),
    get: (id: string) => authInvoke<Case>("get_case", { caseId: id }),
    create: (data: NewCase) => authInvoke<Case>("create_case", { data }),
    updateStatus: (id: string, status: string) =>
      authInvoke<Case>("update_case_status", { caseId: id, status }),
    remove: (id: string, reason: string) =>
      authInvoke<void>("delete_case", { caseId: id, reason }),
    setLegalHold: (id: string, enabled: boolean, reason: string) =>
      authInvoke<void>("set_case_legal_hold", { caseId: id, enabled, reason }),
    addMember: (caseId: string, userId: string, caseRole: string) =>
      authInvoke<void>("add_case_member", { caseId, userId, caseRole }),
    members: (caseId: string) =>
      authInvoke<unknown[]>("list_case_members", { caseId }),
    audit: (caseId: string) =>
      authInvoke<{ events: unknown[]; valid: boolean; head_hash: string | null; errors: string[] }>(
        "list_case_audit",
        { caseId }
      ),
  },
  users: {
    list: () => authInvoke<User[]>("list_users"),
    create: (data: {
      username: string;
      password: string;
      fullName: string;
      role: string;
      badgeNumber?: string;
      agency?: string;
    }) =>
      authInvoke<User>("create_user", {
        username: data.username,
        password: data.password,
        fullName: data.fullName,
        role: data.role,
        badgeNumber: data.badgeNumber,
        agency: data.agency,
      }),
  },
  evidence: {
    list: (caseId: string) => authInvoke<Evidence[]>("list_evidences", { caseId }),
    get: (id: string) => authInvoke<Evidence>("get_evidence", { evidenceId: id }),
    add: (
      caseId: string,
      sourcePath: string,
      sourceType: string,
      description: string,
      itemNumber?: string
    ) =>
      authInvoke<Evidence>("add_evidence", {
        data: {
          case_id: caseId,
          source_path: sourcePath,
          source_type: sourceType,
          description,
          item_number: itemNumber ?? null,
          acquisition_method: null,
        },
      }),
    remove: (id: string, reason: string) =>
      authInvoke<void>("delete_evidence", { evidenceId: id, reason }),
    verifyIntegrity: (id: string) =>
      authInvoke<EvidenceVerification>("verify_evidence_integrity", { evidenceId: id }),
    transition: (id: string, newState: string, reason: string) =>
      authInvoke<Evidence>("transition_evidence_state", {
        evidenceId: id,
        newState,
        reason,
      }),
  },
  disk: {
    startImaging: (evidenceId: string, destPath: string, format: string) =>
      authInvoke<AnalysisResult>("start_disk_imaging", {
        evidenceId,
        destPath,
        imagingFormat: format,
      }),
    getProgress: (analysisId: string) =>
      authInvoke<DiskImagingProgress>("get_disk_imaging_progress", { analysisId }),
    cancel: (analysisId: string) =>
      authInvoke<void>("cancel_disk_imaging", { analysisId }),
    verifyManifest: (acquisitionId: string) =>
      authInvoke<Record<string, unknown>>("verify_acquisition_manifest", { acquisitionId }),
  },
  memory: {
    startAnalysis: (evidenceId: string) =>
      authInvoke<AnalysisResult>("start_memory_analysis", { evidenceId }),
  },
  mobile: {
    detectDevices: (deviceType: string) =>
      authInvoke<MobileDevice[]>("detect_mobile_devices", { deviceType }),
    startExtraction: (
      evidenceId: string,
      deviceType: string,
      deviceId: string,
      outputDir: string
    ) =>
      authInvoke<AnalysisResult>("start_mobile_extraction", {
        evidenceId,
        deviceType,
        deviceId,
        outputDir,
      }),
  },
  network: {
    startAnalysis: (evidenceId: string, pcapPath: string) =>
      authInvoke<AnalysisResult>("start_network_analysis", { evidenceId, pcapPath }),
  },
  logs: {
    startAnalysis: (evidenceId: string, osType: string, sourcePath: string) =>
      authInvoke<AnalysisResult>("start_log_analysis", { evidenceId, osType, sourcePath }),
  },
  firmware: {
    startAnalysis: (evidenceId: string, firmwarePath: string, outputDir: string) =>
      authInvoke<AnalysisResult>("start_firmware_analysis", {
        evidenceId,
        firmwarePath,
        outputDir,
      }),
  },
  extraction: {
    run: (
      evidenceId: string,
      technique: string,
      sourcePath: string,
      outputDir?: string,
      offset?: number
    ) =>
      authInvoke<AnalysisResult>("start_extraction_techniques", {
        evidenceId,
        technique,
        sourcePath,
        outputDir: outputDir ?? null,
        offset: offset ?? null,
      }),
  },
  reports: {
    generate: (caseId: string, reportType: string) =>
      authInvoke<Report>("generate_report", { caseId, reportType }),
    list: (caseId: string) => authInvoke<Report[]>("list_reports", { caseId }),
    getCustodyChain: (evidenceId: string) =>
      authInvoke<CustodyRecord[]>("get_custody_chain", { evidenceId }),
    verifyIntegrity: (evidenceId: string) =>
      authInvoke<boolean>("verify_custody_integrity", { evidenceId }),
    verifyReport: (reportId: string) =>
      authInvoke<Record<string, unknown>>("verify_report_integrity", { reportId }),
  },
  dashboard: {
    getMetrics: () => authInvoke<DashboardMetrics>("dashboard_metrics"),
  },
  usb: {
    listDevices: async (): Promise<USBDevice[]> => {
      const devices = await authInvoke<BackendUSBDevice[]>("detect_usb_devices");
      return devices.map((device) => ({
        id: device.id,
        name: device.name,
        type: mapUsbType(device.device_type),
        vendor_id: device.vendor_id,
        product_id: device.product_id,
        serial_number: device.serial_number,
        capacity_bytes: device.capacity_bytes ?? 0,
        mount_point: device.mount_point,
        device_path: device.device_path,
        // The backend does not report write-protection state; reporting `false`
        // means "not verified", never "verified read-only".
        is_writable: false,
        connected_at: "",
      }));
    },
  },
  sleuthkit: {
    analyze: (evidenceId: string, imagePath: string) =>
      authInvoke<AnalysisResult>("analyze_image_filesystem", { evidenceId, imagePath }),
    getAnalysis: (analysisId: string) =>
      authInvoke<Analysis>("get_analysis", { analysisId }),
    listFiles: (imagePath: string, offset: number, recursive = true) =>
      authInvoke<SleuthKitFileEntry[]>("list_image_files", {
        imagePath,
        offset,
        recursive,
      }),
    timeline: (imagePath: string, offset: number) =>
      authInvoke<SleuthKitTimelineEvent[]>("generate_image_timeline", {
        imagePath,
        offset,
      }),
    extract: (imagePath: string, offset: number, inode: number, destPath: string) =>
      authInvoke<string>("extract_file_from_image", {
        imagePath,
        offset,
        inode,
        destPath,
      }),
  },
  alerts: {
    list: () => authInvoke<ForensicAlert[]>("list_alerts"),
    markRead: (alertId: string) => authInvoke<void>("mark_alert_read", { alertId }),
  },
};
