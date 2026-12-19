pub struct MyApp {
    name: String,
    age: u32,
}

impl Default for MyApp {
    fn default() -> Self {
        Self { name: "Pulkit".to_owned(), age: 0 }
    }
}

pub fn draw(ui: &mut egui::Ui, state: &mut MyApp) {
    egui::Window::new("Hello")
        .default_pos([100.0, 100.0])
        .title_bar(true)
        .show(ui.ctx(), |ui| {
            ui.horizontal(|ui| {
                ui.label("Your name: ");
                ui.text_edit_singleline(&mut state.name);
            });

            ui.add(egui::Slider::new(&mut state.age, 0..=120).text("Age: "));
            if ui.button("Increment").clicked() {
                state.age += 1;
            }

            ui.label(format!("Hello {}, age: {}", state.name, state.age));
        });
}
