pub fn draw(ui: &mut egui::Ui) {
    let painter = ui.painter();
    painter.circle_filled(egui::pos2(100.0, 100.0), 30.0, egui::Color32::RED);
}
