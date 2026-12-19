use rustapp::ui::{MyApp, draw};

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let mut app = MyApp::default();
  egui_termux_x11_previewer::run(2.75, |ui| {
    draw(ui, &mut app);
  })
}
