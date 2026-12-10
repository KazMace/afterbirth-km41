//! The Android entry point of OpenRB-338: what `crates/orb-ui/src/main.rs` does on the desktop,
//! without a command line. The NativeActivity loads this library and calls `android_main`.
#![cfg(target_os = "android")]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui;
use orb_engine::tables::Tables;
use orb_ui::app::App;
use orb_ui::link::Link;
use orb_ui::model::Panel;
use orb_ui::session;
use orb_ui::settings::Settings;
use winit::platform::android::activity::AndroidApp;

mod songs;

/// The preloaded song the app starts on.
#[cfg(feature = "bundled")]
const FIRST_SONG: &str = "ReBirth 1.0 Default Song.rbs";
/// The public build's one song (the same default song under a plain name).
#[cfg(not(feature = "bundled"))]
const FIRST_SONG: &str = "Default Song.rbs";

/// Points the desktop code's folders at the app's own storage: Android has no `HOME`. Returns
/// the folder that stands for the home folder.
fn set_folders(app: &AndroidApp) -> Option<PathBuf> {
    let data = app.internal_data_path()?;
    // songs and mods the user copies over with a file manager go to the external folder
    let home = app.external_data_path().unwrap_or_else(|| data.clone());
    let _ = std::fs::create_dir_all(&home);
    // SAFETY: called first in `android_main`, before any other thread of ours exists.
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("ORB_UI_CONFIG", data.join("ui.toml"));
        std::env::set_var("ORB_UI_LOG_DIR", data.join("logs"));
        // no native message box on Android: the crash log is enough
        std::env::set_var("ORB_UI_NO_CRASH_DIALOG", "1");
    }
    Some(home)
}

/// Writes the preloaded songs (or mods) that are not in `dir` yet (a file the user deleted
/// comes back; one the user changed stays as it is).
fn install_files(dir: &Path, files: &[(&str, &[u8])]) {
    if std::fs::create_dir_all(dir).is_err() {
        return;
    }
    for (name, data) in files {
        let file = dir.join(name);
        if !file.exists() {
            let _ = std::fs::write(file, data);
        }
    }
}

#[unsafe(no_mangle)]
fn android_main(android_app: AndroidApp) {
    let home = set_folders(&android_app);
    let songs_dir = home.as_ref().map(|h| h.join("Songs"));
    if let Some(dir) = &songs_dir {
        install_files(dir, songs::SONGS);
    }
    // Android has none of the desktop's default mod places: the preloaded songs' mods go here
    let mods_dir = home.as_ref().map(|h| h.join("Mods"));
    if let Some(dir) = &mods_dir {
        install_files(dir, songs::MODS);
    }
    orb_ui::crash::install(orb_ui::about::VERSION);

    let samples = Some(rbm::standard::builtin_samples());
    let (link, audio) = Link::new(Arc::new(Tables::new()), samples.clone());
    let mut start_errors: Vec<String> = Vec::new();
    // the app starts on a preloaded song, so Play is heard at once
    let mut startup = None;
    if let Some(path) = songs_dir.as_ref().map(|d| d.join(FIRST_SONG)) {
        match session::open_song(&path) {
            Ok(o) => startup = Some((path, o)),
            Err(e) => start_errors.push(e),
        }
    }
    // keeps the audio stream alive for the whole run
    let mut _stream = None;
    let mut audio_health = None;
    match orb_player::output::start(audio) {
        Ok(s) => {
            audio_health = Some(s.health());
            _stream = Some(s);
        }
        Err(e) => start_errors.push(format!("Audio output: {e}; the panel runs without sound")),
    }

    let options = eframe::NativeOptions {
        android_app: Some(android_app),
        ..Default::default()
    };
    eframe::run_native(
        "Afterbirth KM41",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_theme(egui::ThemePreference::Dark);
            // menus, the file browser and the dialogs larger: they are sized for a mouse
            cc.egui_ctx.set_zoom_factor(1.3);
            let mut app = App::with_link(Panel::new(), link, None);
            app.samples = samples;
            app.audio_health = audio_health;
            app.menu = true;
            // a phone's screen is small: the panel zoomed, panned by dragging its background
            app.pan_zoom = true;
            app.enable_logo_anim();
            app.settings = Settings::load();
            orb_ui::theme::set(orb_ui::theme::by_name(&app.settings.theme).unwrap_or(0));
            if app.settings.songs_dir.is_none() {
                app.settings.songs_dir = songs_dir;
            }
            if app.settings.mods_dir.is_none() {
                app.settings.mods_dir = mods_dir;
            }
            app.action(|app| {
                app.start(startup);
                for e in start_errors {
                    app.fail(e);
                }
            });
            Ok(Box::new(app))
        }),
    )
    .expect("the panel window");
}
