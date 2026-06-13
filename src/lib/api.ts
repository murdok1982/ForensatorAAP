import type {
  Case,
  NewCase,
  Evidence,
  AnalysisResult,
  MobileDevice,
  Report,
  CustodyRecord,
  DashboardStats,
  USBDevice,
  DiskImagingConfig,
  DiskImagingProgress,
  SleuthKitAnalysisResult,
  SleuthKitFileEntry,
  SleuthKitTimelineEvent,
  ExtractionTechnique,
  ExtractionJob,
  ForensicAlert,
  DashboardMetrics,
  User,
  LoginResponse,
} from "./types";
import { getToken } from "./tokenManager";
import { mockData } from "./mockData";

const isTauri = typeof window !== "undefined" && "__TAURI__" in window;

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (isTauri) {
    const { invoke: tauriInvoke } = await import("@tauri-apps/api/core");
    return tauriInvoke<T>(cmd, args);
  }
  return mockInvoke<T>(cmd, args);
}

function authInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const token = getToken() || "";
  return invoke<T>(cmd, { ...args, token });
}

function mockInvoke<T>(cmd: string, _args?: Record<string, unknown>): Promise<T> {
  return Promise.resolve(mockData[cmd] as T);
}

export const api = {
  auth: {
    login: (username: string, password: string) =>
      invoke<LoginResponse>("login", { username, password }),
    logout: (token: string) => invoke<void>("logout", { token }),
    getCurrentUser: (token: string) => invoke<User>("get_current_user", { token }),
  },
  cases: {
    list: () => authInvoke<Case[]>("list_cases"),
    get: (id: string) => authInvoke<Case>("get_case", { caseId: id }),
    create: (data: NewCase) => authInvoke<Case>("create_case", { data }),
    updateStatus: (id: string, status: string) =>
      authInvoke<Case>("update_case_status", { caseId: id, status }),
    delete: (id: string) => authInvoke<void>("delete_case", { caseId: id }),
  },
  evidence: {
    list: (caseId: string) => authInvoke<Evidence[]>("list_evidences", { caseId }),
    get: (id: string) => authInvoke<Evidence>("get_evidence", { evidenceId: id }),
    add: (caseId: string, sourcePath: string, sourceType: string, description: string) =>
      authInvoke<Evidence>("add_evidence", { data: { case_id: caseId, source_path: sourcePath, source_type: sourceType, description, item_number: "" } }),
    delete: (id: string) => authInvoke<void>("delete_evidence", { evidenceId: id }),
  },
  disk: {
    startImaging: (evidenceId: string, destPath: string, format: string, userId: string) =>
      authInvoke<AnalysisResult>("start_disk_imaging", { evidenceId, destPath, imagingFormat: format, userId }),
  },
  memory: {
    startAnalysis: (evidenceId: string, userId: string) =>
      authInvoke<AnalysisResult>("start_memory_analysis", { evidenceId, userId }),
  },
  mobile: {
    detectDevices: (deviceType: string) =>
      authInvoke<MobileDevice[]>("detect_mobile_devices", { deviceType }),
    startExtraction: (
      evidenceId: string,
      deviceType: string,
      deviceId: string,
      outputDir: string,
      userId: string
    ) =>
      authInvoke<AnalysisResult>("start_mobile_extraction", {
        evidenceId,
        deviceType,
        deviceId,
        outputDir,
        userId,
      }),
  },
  network: {
    startAnalysis: (evidenceId: string, pcapPath: string, userId: string) =>
      authInvoke<AnalysisResult>("start_network_analysis", { evidenceId, pcapPath, userId }),
  },
  logs: {
    startAnalysis: (evidenceId: string, osType: string, sourcePath: string, userId: string) =>
      authInvoke<AnalysisResult>("start_log_analysis", { evidenceId, osType, sourcePath, userId }),
  },
  firmware: {
    startAnalysis: (
      evidenceId: string,
      firmwarePath: string,
      outputDir: string,
      userId: string
    ) =>
      authInvoke<AnalysisResult>("start_firmware_analysis", {
        evidenceId,
        firmwarePath,
        outputDir,
        userId,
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
  },
  dashboard: {
    getStats: async (): Promise<DashboardStats> => {
      try {
        const cases = await authInvoke<Case[]>("list_cases");
        const active = cases.filter((c) => c.status === "in_progress").length;
        return {
          total_cases: cases.length,
          active_cases: active,
          pending_evidences: 0,
          analyses_in_progress: active,
          completed_today: cases.filter((c) => {
            const today = new Date().toDateString();
            return c.updated_at && new Date(c.updated_at).toDateString() === today;
          }).length,
        };
      } catch {
        return {
          total_cases: 0,
          active_cases: 0,
          pending_evidences: 0,
          analyses_in_progress: 0,
          completed_today: 0,
        };
      }
    },
    getMetrics: async (): Promise<DashboardMetrics> => {
      try {
        const cases = await authInvoke<Case[]>("list_cases");
        const active = cases.filter((c) => c.status === "in_progress").length;
        const devices = await invoke<USBDevice[]>("usb_list_devices");
        return {
          total_cases: cases.length,
          active_cases: active,
          connected_devices: devices.length,
          analyses_in_progress: active,
          completed_today: cases.filter((c) => {
            const today = new Date().toDateString();
            return c.updated_at && new Date(c.updated_at).toDateString() === today;
          }).length,
          evidences_processed: 0,
          pending_evidences: 0,
          critical_alerts: 0,
        };
      } catch {
        return {
          total_cases: 0,
          active_cases: 0,
          connected_devices: 0,
          analyses_in_progress: 0,
          completed_today: 0,
          evidences_processed: 0,
          pending_evidences: 0,
          critical_alerts: 0,
        };
      }
    },
  },
  usb: {
    listDevices: () => invoke<USBDevice[]>("usb_list_devices"),
    getDeviceDetails: (deviceId: string) =>
      invoke<USBDevice>("usb_get_device_details", { deviceId }),
    startAnalysis: (deviceId: string, caseId: string) =>
      authInvoke<AnalysisResult>("usb_start_analysis", { deviceId, caseId }),
    startAcquisition: (deviceId: string, destPath: string, format: string) =>
      authInvoke<AnalysisResult>("usb_start_acquisition", { deviceId, destPath, format }),
  },
  diskImaging: {
    start: (config: DiskImagingConfig) =>
      authInvoke<AnalysisResult>("disk_imaging_start", { config }),
    getProgress: (jobId: string) =>
      invoke<DiskImagingProgress>("disk_imaging_get_progress", { jobId }),
    cancel: (jobId: string) =>
      authInvoke<void>("disk_imaging_cancel", { jobId }),
  },
  sleuthkit: {
    detectFilesystem: (imagePath: string) =>
      authInvoke<SleuthKitAnalysisResult>("sleuthkit_detect_fs", { imagePath }),
    listFiles: (imagePath: string, inode?: number) =>
      authInvoke<SleuthKitFileEntry[]>("sleuthkit_list_files", { imagePath, inode }),
    getFilesystemInfo: (imagePath: string) =>
      authInvoke<SleuthKitAnalysisResult>("sleuthkit_fsstat", { imagePath }),
    getTimeline: (imagePath: string) =>
      authInvoke<SleuthKitTimelineEvent[]>("sleuthkit_timeline", { imagePath }),
    recoverDeletedFiles: (imagePath: string) =>
      authInvoke<SleuthKitFileEntry[]>("sleuthkit_recover_deleted", { imagePath }),
    fullAnalysis: (imagePath: string, options: Record<string, boolean>) =>
      authInvoke<SleuthKitAnalysisResult>("sleuthkit_full_analysis", { imagePath, options }),
    exportResults: (analysisId: string, format: string, outputPath: string) =>
      authInvoke<string>("sleuthkit_export", { analysisId, format, outputPath }),
  },
  extraction: {
    listTechniques: () =>
      invoke<ExtractionTechnique[]>("extraction_list_techniques"),
    getTechnique: (techniqueId: string) =>
      invoke<ExtractionTechnique>("extraction_get_technique", { techniqueId }),
    startJob: (techniqueId: string, evidenceId: string, params: Record<string, unknown>) =>
      authInvoke<ExtractionJob>("extraction_start_job", { techniqueId, evidenceId, params }),
    getJobStatus: (jobId: string) =>
      invoke<ExtractionJob>("extraction_get_job_status", { jobId }),
    cancelJob: (jobId: string) =>
      authInvoke<void>("extraction_cancel_job", { jobId }),
    exportResults: (jobId: string, format: string, outputPath: string) =>
      authInvoke<string>("extraction_export_results", { jobId, format, outputPath }),
    listJobs: (evidenceId?: string) =>
      invoke<ExtractionJob[]>("extraction_list_jobs", { evidenceId }),
  },
  alerts: {
    list: () => invoke<ForensicAlert[]>("alerts_list"),
    markRead: (alertId: string) => invoke<void>("alerts_mark_read", { alertId }),
    markAllRead: () => invoke<void>("alerts_mark_all_read"),
    clear: () => invoke<void>("alerts_clear"),
  },
};
