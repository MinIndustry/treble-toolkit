use std::sync::Mutex;

use tauri::{Emitter, Manager};
use tauri_plugin_fs::FsExt;

use treble::audio::EventFilter;
use treble::prelude::App;

mod analysis;
mod audio;
mod commands;
mod error;
mod treble_state;
mod state;
mod types;

use treble_state::TrebleState;

/// Initialize toolkit-owned logging with colored terminal output and file logging.
fn init_toolkit_logging() {
    use simplelog::*;
    use std::fs;

    let cache_dir = directories::ProjectDirs::from("xyz", "minigrim0", "treble")
        .map(|d: directories::ProjectDirs| d.cache_dir().to_path_buf().join("toolkit"))
        .unwrap_or_else(|| std::path::PathBuf::from("/tmp/treble-toolkit"));

    let _ = fs::create_dir_all(&cache_dir);

    let log_file_path = cache_dir.join("treble-toolkit.log");

    let term_config = ConfigBuilder::new()
        .set_time_format_rfc3339()
        .set_target_level(LevelFilter::Info)
        .set_location_level(LevelFilter::Debug)
        .build();

    let term_logger = TermLogger::new(
        LevelFilter::Info,
        term_config,
        TerminalMode::Mixed,
        ColorChoice::Auto,
    );

    let mut loggers: Vec<Box<dyn SharedLogger>> = vec![term_logger];

    if let Ok(file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_file_path)
    {
        let file_config = ConfigBuilder::new()
            .set_time_format_rfc3339()
            .set_target_level(LevelFilter::Trace)
            .set_location_level(LevelFilter::Trace)
            .build();

        loggers.push(WriteLogger::new(LevelFilter::Trace, file_config, file));
    }

    let _ = CombinedLogger::init(loggers);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    init_toolkit_logging();

    log::info!("Starting Treble Toolkit");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .manage(std::sync::RwLock::new(state::AudioState::default()))
        .invoke_handler(tauri::generate_handler![
            commands::analyze::analyze_audio_file,
            commands::query::get_waveform,
            commands::query::get_spectrum,
            commands::query::get_top_frequencies,
            commands::query::get_spectrogram,
            commands::utils::frequency_to_note_command,
            commands::utils::save_analysis,
            commands::meta::get_graph_metadata,
            commands::settings::get_engine_config,
            commands::settings::set_engine_config,
            commands::graph::graph_add_node,
            commands::graph::graph_remove_node,
            commands::graph::graph_connect,
            commands::graph::graph_disconnect,
            commands::graph::graph_start_node,
            commands::graph::graph_stop_node,
            commands::graph::graph_kill_node,
            commands::graph::graph_set_parameter,
            commands::graph::graph_compile,
            commands::graph::graph_modulate,
            commands::graph::graph_demodulate,
            commands::graph::graph_trigger_play,
            commands::graph::graph_trigger_stop,
            commands::graph::graph_trigger_kill,
        ])
        .setup(|app| {
            // File system scope
            let scope = app.fs_scope();
            scope.allow_directory("/tmp", true)?;

            // Initialize the treble audio engine
            log::info!("Initializing treble audio engine");
            let mut treble_app = App::new();
            let event_rx = treble_app.start(EventFilter::default())?;

            // Bridge backend events to Tauri frontend events
            log::info!("Starting event bridge thread");
            let tauri_handle = app.handle().clone();
            std::thread::spawn(move || {
                log::info!("Treble event bridge started");
                while let Ok(event) = event_rx.recv() {
                    if let Err(e) = tauri_handle.emit("treble-event", &event) {
                        log::error!("Failed to emit treble event: {e}");
                    }
                }
                log::info!("Treble event bridge shut down");
            });

            app.manage(Mutex::new(TrebleState::new(treble_app)));

            log::info!("Setup complete");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
