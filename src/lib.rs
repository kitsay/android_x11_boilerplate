pub mod ui;

#[cfg(feature = "preview")]
pub fn run_preview() -> Result<(), Box<dyn std::error::Error>> {
    // 2.5 is a comfortable DPI scale for phone screens in Termux:X11
    slint_termux_x11_previewer::run(2.5, ui::create_ui)
}

#[cfg(feature = "apk")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).unwrap();
    let ui = ui::create_ui().unwrap();
    ui.run().unwrap();
}

