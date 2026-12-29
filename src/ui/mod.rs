mod app;
mod style;
mod views;

use std::sync::Arc;

use eframe::{egui, NativeOptions, Renderer};

use crate::core::{service, AppPaths};
use crate::icon_art;
use crate::single_instance::{self, SingleInstance};

pub use app::App;

pub fn launch(single_instance: SingleInstance) {
    let paths = AppPaths::resolve();

    // The engine needs administrator rights for WinDivert and sc.exe. If the
    // process is not elevated, ask Windows for a UAC restart and exit this copy.
    // ZAPRET2_NO_ELEVATE is a development escape hatch for UI smoke tests.
    let skip_elevation = std::env::var_os("ZAPRET2_NO_ELEVATE").is_some();
    let _single_instance = if !skip_elevation && !service::is_elevated() {
        // The elevated process is a separate instance, so release the mutex
        // before it starts; otherwise it would see this copy as "already
        // running" and exit immediately. Keep the guard in a local binding so
        // the mutex lives for the whole application lifetime when UAC is
        // cancelled (and this copy continues running).
        single_instance.release();
        if service::relaunch_as_admin(&paths) {
            std::process::exit(0);
        }
        match SingleInstance::try_acquire() {
            Some(guard) => guard,
            None => std::process::exit(0),
        }
    } else {
        single_instance
    };

    let icon = egui::IconData {
        rgba: icon_art::render_rgba(64),
        width: 64,
        height: 64,
    };

    let options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Zapret 2 GUI")
            .with_inner_size([980.0, 620.0])
            .with_min_inner_size([980.0, 620.0])
            .with_max_inner_size([980.0, 620.0])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_decorations(true)
            .with_transparent(false)
            .with_icon(Arc::new(icon))
            .with_app_id("zapret2-gui"),
        renderer: Renderer::Glow,
        centered: true,
        ..Default::default()
    };

    let result = eframe::run_native(
        single_instance::WINDOW_TITLE,
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, paths, _single_instance)))),
    );

    if let Err(err) = result {
        eprintln!("zapret2-gui: не удалось запустить окно: {err}");
        std::process::exit(1);
    }
}
