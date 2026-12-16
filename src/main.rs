mod x11_runner;
use rustapp::ui;

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let mut state = ui::State::default();
  x11_runner::run(2.5, |root| ui::draw(root, &mut state))
}

