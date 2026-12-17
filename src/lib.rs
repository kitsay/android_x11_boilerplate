pub mod ui;

#[cfg(feature = "apk")]
mod android {
  use egui::{FontData, FontDefinitions, FontFamily};
  use std::sync::Arc;
  use winit::platform::android::activity::AndroidApp;

  #[derive(Default)]
  struct App(crate::ui::State);

  impl eframe::App for App {
    fn ui(&mut self, root: &mut egui::Ui, _: &mut eframe::Frame) {
      crate::ui::draw(root, &mut self.0);
    }
  }

  #[unsafe(no_mangle)]
  fn android_main(android_app: AndroidApp) {
    let options = eframe::NativeOptions {
      android_app: Some(android_app),
      ..Default::default()
    };
    eframe::run_native(
      "app",
      options,
      Box::new(|cc| {
        let mut fonts = FontDefinitions::default();
        for (i, path) in [
          "/system/fonts/Roboto-Regular.ttf",
          "/system/fonts/NotoSansSymbols-Regular-Subsetted.ttf",
          "/system/fonts/NotoSansSymbols2-Regular.ttf",
        ]
        .iter()
        .enumerate()
        {
          if let Ok(bytes) = std::fs::read(path) {
            let name = format!("sys_font_{i}");
            fonts.font_data.insert(name.clone(), Arc::new(FontData::from_owned(bytes)));
            fonts.families.entry(FontFamily::Proportional).or_default().push(name);
          }
        }
        cc.egui_ctx.set_fonts(fonts);
        Ok(Box::new(App::default()))
      }),
    )
    .unwrap();
  }
}

