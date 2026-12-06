pub mod acquisition;
pub mod analysis;
pub mod commands;
pub mod custody;
pub mod db;
pub mod error;
pub mod events;
pub mod forensic;
pub mod reports;
pub mod security;

use tauri::Manager;

pub async fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(acquisition::jobs::AcquisitionJobs::default())
        .setup(|app| {
            // Store the database and default write roots inside the platform
            // application data directory, never in the repository or the
            // current working directory.
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            std::env::set_var("FORENSATOR_DATA_DIR", &data_dir);

            let db_path = data_dir.join("forensator.db");
            let pool = tauri::async_runtime::block_on(db::init_db(&db_path))?;
            app.manage(pool);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::auth::bootstrap_status,
            commands::auth::bootstrap_administrator,
            commands::auth::login,
            commands::auth::logout,
            commands::auth::get_current_user,
            commands::auth::change_password,
            commands::cases::list_cases,
            commands::cases::get_case,
            commands::cases::create_case,
            commands::cases::update_case_status,
            commands::cases::delete_case,
            commands::cases::set_case_legal_hold,
            commands::cases::add_case_member,
            commands::cases::list_case_members,
            commands::cases::list_case_audit,
            commands::cases::list_users,
            commands::cases::create_user,
            commands::dashboard::dashboard_metrics,
            commands::alerts::list_alerts,
            commands::alerts::mark_alert_read,
            commands::evidence::list_evidences,
            commands::evidence::get_evidence,
            commands::evidence::add_evidence,
            commands::evidence::delete_evidence,
            commands::evidence::verify_evidence_integrity,
            commands::evidence::transition_evidence_state,
            commands::evidence::get_analysis,
            commands::disk::start_disk_imaging,
            commands::disk::get_disk_imaging_progress,
            commands::disk::cancel_disk_imaging,
            commands::disk::verify_acquisition_manifest,
            commands::memory::start_memory_analysis,
            commands::mobile::start_mobile_extraction,
            commands::mobile::detect_mobile_devices,
            commands::network::start_network_analysis,
            commands::logs::start_log_analysis,
            commands::firmware::start_firmware_analysis,
            commands::reports::generate_report,
            commands::reports::list_reports,
            commands::reports::get_custody_chain,
            commands::reports::verify_custody_integrity,
            commands::reports::verify_report_integrity,
            commands::usb::detect_usb_devices,
            commands::sleuthkit::analyze_image_filesystem,
            commands::sleuthkit::list_image_files,
            commands::sleuthkit::extract_file_from_image,
            commands::sleuthkit::generate_image_timeline,
            commands::extraction::start_extraction_techniques,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
