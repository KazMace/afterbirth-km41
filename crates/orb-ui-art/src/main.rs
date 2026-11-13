//! `ui-art gen [DIR]` writes the art set (default `assets/ui`);
//! `ui-art check [DIR]` renders the committed set at 1x, 2x and 3x with resvg
//! and writes the panel and a sheet of all parts as PNGs to `DIR/preview`;
//! `ui-art iconset DIR` renders the app icon at the sizes of a macOS `.iconset` (task-110);
//! `ui-art ico [FILE]` writes the Windows icon (default `assets/app_icon.ico`, task-111).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use orb_ui_art::{
    SCALES, check_parts, contact_sheet, generate, iconset_files, parts, render, render_size,
};

fn default_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/ui")
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let cmd = args.next().unwrap_or_default();
    let explicit_dir = args.next().map(PathBuf::from);
    let dir = explicit_dir.clone().unwrap_or_else(default_dir);
    match cmd.as_str() {
        "gen" => {
            fs::create_dir_all(&dir).unwrap();
            let files = generate();
            // Remove parts that no longer exist.
            for e in fs::read_dir(&dir).unwrap().flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.ends_with(".svg") && !files.iter().any(|(f, _)| *f == name) {
                    fs::remove_file(e.path()).unwrap();
                    println!("removed {name}");
                }
            }
            for (name, content) in &files {
                fs::write(dir.join(name), content).unwrap();
            }
            println!("wrote {} files to {}", files.len(), dir.display());
            ExitCode::SUCCESS
        }
        "check" => {
            let all = parts::all_parts();
            let problems = check_parts(&all);
            for p in &problems {
                eprintln!("{p}");
            }
            let preview = dir.join("preview");
            fs::create_dir_all(&preview).unwrap();
            let panel = fs::read_to_string(dir.join("panel.svg")).expect("panel.svg");
            let sheet = contact_sheet(&all);
            for scale in SCALES {
                for (name, svg) in [("panel", &panel), ("parts", &sheet)] {
                    let px = render(svg, scale).expect("render");
                    let path = preview.join(format!("{name}_{scale}x.png"));
                    px.save_png(&path).unwrap();
                    println!("{} ({}x{})", path.display(), px.width(), px.height());
                }
            }
            println!(
                "{} parts x {} scales checked, {} problems",
                all.len(),
                SCALES.len(),
                problems.len()
            );
            if problems.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "iconset" => {
            // The macOS icon (task-110): `iconutil -c icns DIR` turns this folder into an .icns.
            // DIR is required: the default folder is assets/ui, which must not get PNGs.
            let Some(dir) = explicit_dir else {
                eprintln!("usage: ui-art iconset DIR");
                return ExitCode::from(2);
            };
            let svg = fs::read_to_string(default_dir().join("app_icon.svg")).expect("app_icon.svg");
            fs::create_dir_all(&dir).unwrap();
            for (name, size) in iconset_files() {
                let px = render_size(&svg, size).expect("render");
                let path = dir.join(name);
                px.save_png(&path).unwrap();
                println!("{} ({}x{})", path.display(), px.width(), px.height());
            }
            ExitCode::SUCCESS
        }
        "ico" => {
            // The Windows icon (task-111): assets/app_icon.ico, embedded by orb-ui's build.rs.
            // The optional argument is the output file.
            let out = explicit_dir.unwrap_or_else(|| default_dir().join("../app_icon.ico"));
            let svg = fs::read_to_string(default_dir().join("app_icon.svg")).expect("app_icon.svg");
            let bytes = orb_ui_art::ico(&svg).expect("render");
            fs::write(&out, &bytes).unwrap();
            println!("{} ({} bytes)", out.display(), bytes.len());
            ExitCode::SUCCESS
        }
        "android-icon" => {
            // The Android launcher icon: the adaptive icon's two 108 dp layers
            // (crates/orb-android/android/icon_*.svg) as PNGs in the res folder's mipmap
            // folders, which scripts/android-apk.sh compiles into the APK.
            let android = Path::new(env!("CARGO_MANIFEST_DIR")).join("../orb-android/android");
            let res = explicit_dir.unwrap_or_else(|| android.join("res"));
            for layer in ["foreground", "background"] {
                let svg = fs::read_to_string(android.join(format!("icon_{layer}.svg")))
                    .expect("icon svg");
                for (density, size) in [
                    ("mdpi", 108),
                    ("hdpi", 162),
                    ("xhdpi", 216),
                    ("xxhdpi", 324),
                    ("xxxhdpi", 432),
                ] {
                    let dir = res.join(format!("mipmap-{density}"));
                    fs::create_dir_all(&dir).unwrap();
                    let path = dir.join(format!("ic_launcher_{layer}.png"));
                    render_size(&svg, size).expect("render").save_png(&path).unwrap();
                    println!("{} ({size}x{size})", path.display());
                }
            }
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("usage: ui-art gen|check [DIR] | iconset DIR | ico [FILE] | android-icon [RES]");
            ExitCode::from(2)
        }
    }
}
