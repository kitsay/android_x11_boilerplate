fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut state = rustapp::ui::State::default();
    egui_termux_x11_previewer::run(2.75, |ui| rustapp::ui::draw(ui, &mut state))
}
