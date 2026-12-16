use egui::{
  Align, Button, Color32, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Stroke,
  TextEdit, vec2,
};

const BG: Color32 = Color32::from_rgb(13, 15, 20);
const CARD: Color32 = Color32::from_rgb(24, 27, 36);
const CARD_DONE: Color32 = Color32::from_rgb(19, 21, 28);
const ACCENT: Color32 = Color32::from_rgb(124, 108, 255);
const TEXT_MUTED: Color32 = Color32::from_rgb(138, 144, 162);

pub struct Task {
  pub title: String,
  pub done: bool,
}

pub struct State {
  pub tasks: Vec<Task>,
  pub draft: String,
}

impl Default for State {
  fn default() -> Self {
    Self {
      tasks: vec![
        Task { title: "Drink 2L of water".into(), done: true },
        Task { title: "Read 10 pages".into(), done: false },
        Task { title: "Build Rust UI on Termux".into(), done: false },
        Task { title: "Take a 15-min walk".into(), done: false },
      ],
      draft: String::new(),
    }
  }
}

pub fn draw(ui: &mut egui::Ui, s: &mut State) {
  // Updated for egui 0.38: mutate style directly on `ui`
  let style = ui.style_mut();
  style.visuals.override_text_color = Some(Color32::WHITE);
  style.visuals.widgets.inactive.bg_fill = CARD;
  style.visuals.widgets.inactive.corner_radius = CornerRadius::same(14);

  let page = Frame::new().fill(BG).inner_margin(Margin::symmetric(20, 28));

  egui::CentralPanel::default().frame(page).show(ui, |ui| {
    ui.spacing_mut().item_spacing = vec2(10.0, 14.0);

    // 1. Header
    ui.horizontal(|ui| {
      ui.vertical(|ui| {
        ui.label(RichText::new("Today").size(30.0).strong());
        ui.label(RichText::new("Focus on what matters").size(14.0).color(TEXT_MUTED));
      });
      ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if ui
          .add(
            Button::new(RichText::new("Clear done").size(13.0).color(TEXT_MUTED))
              .fill(CARD)
              .stroke(Stroke::NONE)
              .corner_radius(CornerRadius::same(12)),
          )
          .clicked()
        {
          s.tasks.retain(|t| !t.done);
        }
      });
    });

    // 2. Progress Summary Card
    let total = s.tasks.len();
    let done_count = s.tasks.iter().filter(|t| t.done).count();
    let progress = if total == 0 { 0.0 } else { done_count as f32 / total as f32 };

    Frame::new()
      .fill(CARD)
      .corner_radius(CornerRadius::same(20))
      .inner_margin(Margin::same(18))
      .show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
          ui.label(RichText::new("Daily Progress").size(16.0).strong());
          ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
              RichText::new(format!("{done_count}/{total}"))
                .size(16.0)
                .strong()
                .color(ACCENT),
            );
          });
        });
        ui.add_space(6.0);
        ui.add(
          egui::ProgressBar::new(progress)
            .desired_height(8.0)
            .corner_radius(CornerRadius::same(4))
            .fill(ACCENT),
        );
      });

    // 3. Add Task Input Row
    ui.horizontal(|ui| {
      let input_width = ui.available_width() - 56.0;
      let input = TextEdit::singleline(&mut s.draft)
        .hint_text("Add a new task...")
        .margin(Margin::symmetric(14, 12))
        .desired_width(input_width);

      let submitted = ui.add(input).lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

      let add_clicked = ui
        .add(
          Button::new(RichText::new("+").size(22.0).strong().color(Color32::WHITE))
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(14))
            .min_size(vec2(46.0, 44.0)),
        )
        .clicked();

      if (submitted || add_clicked) && !s.draft.trim().is_empty() {
        s.tasks.push(Task {
          title: s.draft.trim().to_string(),
          done: false,
        });
        s.draft.clear();
      }
    });

    // 4. Scrollable Task Cards
    let mut remove_idx = None;
    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
      ui.spacing_mut().item_spacing.y = 10.0;

      for (idx, task) in s.tasks.iter_mut().enumerate() {
        let card_bg = if task.done { CARD_DONE } else { CARD };

        Frame::new()
          .fill(card_bg)
          .corner_radius(CornerRadius::same(16))
          .inner_margin(Margin::symmetric(14, 12))
          .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
              // Custom circular toggle pill
              let check_text = if task.done { "✓" } else { "" };
              let check_btn = Button::new(RichText::new(check_text).size(14.0).strong())
                .fill(if task.done { ACCENT } else { Color32::TRANSPARENT })
                .stroke(Stroke::new(2.0, if task.done { ACCENT } else { TEXT_MUTED }))
                .corner_radius(CornerRadius::same(13))
                .min_size(vec2(26.0, 26.0));

              if ui.add(check_btn).clicked() {
                task.done = !task.done;
              }

              ui.add_space(4.0);

              // Task label (strikethrough + muted when done)
              let mut text = RichText::new(&task.title).size(16.0);
              if task.done {
                text = text.strikethrough().color(TEXT_MUTED);
              }
              if ui.add(egui::Label::new(text).sense(egui::Sense::click())).clicked() {
                task.done = !task.done;
              }

              // Right-aligned delete button
              ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                  .add(
                    Button::new(RichText::new("✕").size(13.0).color(TEXT_MUTED))
                      .fill(Color32::TRANSPARENT)
                      .stroke(Stroke::NONE),
                  )
                  .on_hover_text("Delete")
                  .clicked()
                {
                  remove_idx = Some(idx);
                }
              });
            });
          });
      }
    });

    if let Some(idx) = remove_idx {
      s.tasks.remove(idx);
    }
  });
}

