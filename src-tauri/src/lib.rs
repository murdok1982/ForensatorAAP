pub mod commands;
pub mod custody;
pub mod db;
pub mod error;
pub mod events;
pub mod forensic;
pub mod reports;
pub mod security;

pub async fn run() {
    env_logger::init();

    let db_path = "sqlite:forensator.db";
    let pool = db::init_db(db_path)
        .await
        .expect("Failed to initialize database");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(pool)
        .invoke_handler(tauri::generate_handler![
            commands::auth::login,
            commands::auth::logout,
            commands::auth::get_current_user,
            commands::cases::list_cases,
            commands::cases::get_case,
            commands::cases::create_case,
            commands::cases::update_case_status,
            commands::cases::delete_case,
            commands::evidence::list_evidences,
            commands::evidence::get_evidence,
            commands::evidence::add_evidence,
            commands::evidence::delete_evidence,
            commands::disk::start_disk_imaging,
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
