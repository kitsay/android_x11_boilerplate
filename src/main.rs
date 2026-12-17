fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut state = rustapp::ui::State::default();
    rustapp::x11::run(2.75, |ui| rustapp::ui::draw(ui, &mut state))
}
