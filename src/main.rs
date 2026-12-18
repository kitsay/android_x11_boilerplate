fn main() -> Result<(), Box<dyn std::error::Error>> {
    egui_termux_x11_previewer::run(2.75, rustapp::ui::draw)
}
