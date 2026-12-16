use egui::{
  Event as E, FontData, FontDefinitions, FontFamily, Key, Modifiers, MouseWheelUnit, PointerButton,
  Rect, TouchPhase, pos2, vec2,
};
use egui_glow::glow::{self, HasContext};
use khronos_egl as egl;
use std::{
  os::unix::net::UnixStream,
  sync::Arc,
  thread::sleep,
  time::{Duration, Instant},
};
use x11rb::{
  COPY_DEPTH_FROM_PARENT,
  connection::Connection,
  protocol::{Event, xproto::*},
  rust_connection::{DefaultStream, RustConnection},
  wrapper::ConnectionExt as _,
};

pub fn run<F>(scale: f32, mut draw_fn: F) -> Result<(), Box<dyn std::error::Error>>
where
  F: FnMut(&mut egui::Ui),
{
  let prefix = std::env::var("PREFIX")?;
  let socket = UnixStream::connect(format!("{prefix}/tmp/.X11-unix/X0"))
    .map_err(|_| "Cannot connect to Termux:X11. Run `termux-x11 :0 &` first.")?;
  let (stream, _) = DefaultStream::from_unix_stream(socket)?;
  let conn = RustConnection::connect_to_stream(stream, 0)?;
  let setup = conn.setup();
  let screen = &setup.roots[0];
  let (mut w, mut h) = (screen.width_in_pixels, screen.height_in_pixels);

  // 1. Fetch X11 Keyboard Mapping for typing support
  let min_kc = setup.min_keycode;
  let max_kc = setup.max_keycode;
  let kmap = conn.get_keyboard_mapping(min_kc, max_kc - min_kc + 1)?.reply()?;
  let syms_per_kc = kmap.keysyms_per_keycode as usize;

  // 2. Create Window & Subscribe to Touch, Scroll, Keys & Window Close
  let win = conn.generate_id()?;
  let mask = EventMask::EXPOSURE
    | EventMask::STRUCTURE_NOTIFY
    | EventMask::BUTTON_PRESS
    | EventMask::BUTTON_RELEASE
    | EventMask::POINTER_MOTION
    | EventMask::KEY_PRESS
    | EventMask::KEY_RELEASE;

  conn.create_window(
    COPY_DEPTH_FROM_PARENT,
    win,
    screen.root,
    0,
    0,
    w,
    h,
    0,
    WindowClass::INPUT_OUTPUT,
    screen.root_visual,
    &CreateWindowAux::new().event_mask(mask),
  )?;

  let wm_protocols = conn.intern_atom(false, b"WM_PROTOCOLS")?.reply()?.atom;
  let wm_delete = conn.intern_atom(false, b"WM_DELETE_WINDOW")?.reply()?.atom;
  conn.change_property32(PropMode::REPLACE, win, wm_protocols, AtomEnum::ATOM, &[wm_delete])?;

  conn.map_window(win)?;
  conn.flush()?;

  // 3. Initialize Termux Mesa EGL + OpenGL ES 2.0
  let api = unsafe {
    egl::DynamicInstance::<egl::EGL1_4>::load_required_from_filename(format!("{prefix}/lib/libEGL.so"))?
  };
  let display = unsafe { api.get_display(egl::DEFAULT_DISPLAY) }.ok_or("No EGL display")?;
  api.initialize(display)?;
  api.bind_api(egl::OPENGL_ES_API)?;

  let mut configs = Vec::with_capacity(64);
  api.choose_config(
    display,
    &[egl::SURFACE_TYPE, egl::WINDOW_BIT, egl::RENDERABLE_TYPE, egl::OPENGL_ES2_BIT, egl::NONE],
    &mut configs,
  )?;
  let config = configs
    .into_iter()
    .find(|c| api.get_config_attrib(display, *c, egl::NATIVE_VISUAL_ID).ok() == Some(screen.root_visual as egl::Int))
    .ok_or("No matching EGL config")?;

  let context = api.create_context(display, config, None, &[egl::CONTEXT_CLIENT_VERSION, 2, egl::NONE])?;
  let surface = unsafe { api.create_window_surface(display, config, win as usize as egl::NativeWindowType, None)? };
  api.make_current(display, Some(surface), Some(surface), Some(context))?;
  api.swap_interval(display, 0)?;

  // 4. Setup Egui Context & Load Android System Fonts
  let gl = Arc::new(unsafe {
    glow::Context::from_loader_function(|name| api.get_proc_address(name).map_or(std::ptr::null(), |f| f as *const _))
  });
  let mut painter = egui_glow::Painter::new(gl.clone(), "", None, false)?;
  let ctx = egui::Context::default();
  ctx.set_pixels_per_point(scale);
  load_android_fonts(&ctx);

  // 5. Main Event & Render Loop
  let start = Instant::now();
  let mut events = Vec::new();
  let mut next = Some(Instant::now());

  'main: loop {
    while let Some(ev) = conn.poll_for_event()? {
      match ev {
        Event::ClientMessage(e) if e.data.as_data32()[0] == wm_delete => break 'main,
        Event::ConfigureNotify(e) => (w, h) = (e.width, e.height),
        Event::MotionNotify(e) => {
          events.push(E::PointerMoved(pos2(e.event_x as f32, e.event_y as f32) / scale));
        }
        Event::ButtonPress(e) | Event::ButtonRelease(e) => {
          let pressed = e.response_type & 0x7f == BUTTON_PRESS_EVENT;
          let pos = pos2(e.event_x as f32, e.event_y as f32) / scale;
          match e.detail {
            1 => events.push(E::PointerButton {
              pos,
              button: PointerButton::Primary,
              pressed,
              modifiers: Modifiers::NONE,
            }),
                        4 if pressed => events.push(E::MouseWheel {
              unit: MouseWheelUnit::Point,
              delta: vec2(0.0, 40.0),
              phase: TouchPhase::Move,
              modifiers: Modifiers::NONE,
              source: egui::MouseWheelSource::Unknown,
            }),
            5 if pressed => events.push(E::MouseWheel {
              unit: MouseWheelUnit::Point,
              delta: vec2(0.0, -40.0),
              phase: TouchPhase::Move,
              modifiers: Modifiers::NONE,
              source: egui::MouseWheelSource::Unknown,
            }),
            _ => {}
          }
        }
        Event::KeyPress(e) | Event::KeyRelease(e) => {
          let pressed = e.response_type & 0x7f == KEY_PRESS_EVENT;
          let shift = (e.state.bits() & u16::from(KeyButMask::SHIFT)) != 0;
          if e.detail >= min_kc && e.detail <= max_kc && syms_per_kc > 0 {
            let base = (e.detail - min_kc) as usize * syms_per_kc;
            let sym = if shift && syms_per_kc > 1 && kmap.keysyms[base + 1] != 0 {
              kmap.keysyms[base + 1]
            } else {
              kmap.keysyms[base]
            };
            push_key_event(&mut events, sym, pressed, shift);
          }
        }
        _ => continue,
      }
      next = Some(Instant::now());
    }

    if next.is_some_and(|t| t <= Instant::now()) {
      let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Default::default(), vec2(w as f32, h as f32) / scale)),
        time: Some(start.elapsed().as_secs_f64()),
        events: std::mem::take(&mut events),
        ..Default::default()
      };
      let mut out = ctx.run_ui(input, |root| draw_fn(root));
      next = out.viewport_output.get(&egui::ViewportId::ROOT).and_then(|v| Instant::now().checked_add(v.repaint_delay));

      let prims = ctx.tessellate(out.shapes, out.pixels_per_point);
      painter.clear([w.into(), h.into()], [0.0, 0.0, 0.0, 1.0]);
      painter.paint_and_update_textures([w.into(), h.into()], out.pixels_per_point, &prims, &mut out.textures_delta);
      out.textures_delta.clear();

      unsafe { gl.finish() };
      api.swap_buffers(display, surface)?;
    }
    sleep(Duration::from_millis(8));
  }
  Ok(())
}

fn push_key_event(events: &mut Vec<E>, sym: u32, pressed: bool, shift: bool) {
  let modifiers = Modifiers { shift, ..Default::default() };
  let special = match sym {
    0xff08 => Some(Key::Backspace),
    0xff09 => Some(Key::Tab),
    0xff0d => Some(Key::Enter),
    0xff1b => Some(Key::Escape),
    0xff51 => Some(Key::ArrowLeft),
    0xff52 => Some(Key::ArrowUp),
    0xff53 => Some(Key::ArrowRight),
    0xff54 => Some(Key::ArrowDown),
    0xffff => Some(Key::Delete),
    _ => None,
  };
  if let Some(key) = special {
    events.push(E::Key { key, physical_key: None, pressed, repeat: false, modifiers });
  } else if pressed && (0x0020..=0x007e).contains(&sym) {
    if let Some(ch) = char::from_u32(sym) {
      events.push(E::Text(ch.to_string()));
    }
  }
}

fn load_android_fonts(ctx: &egui::Context) {
  let mut fonts = FontDefinitions::default();
  let paths = [
    "/system/fonts/Roboto-Regular.ttf",
    "/system/fonts/NotoSansSymbols-Regular-Subsetted.ttf",
    "/system/fonts/NotoSansSymbols2-Regular.ttf",
  ];
  for (i, path) in paths.iter().enumerate() {
    if let Ok(bytes) = std::fs::read(path) {
      let name = format!("android_font_{i}");
      fonts.font_data.insert(name.clone(), Arc::new(FontData::from_owned(bytes)));
      fonts.families.entry(FontFamily::Proportional).or_default().push(name);
    }
  }
  ctx.set_fonts(fonts);
}

