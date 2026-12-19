#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod dialogs;
mod engine;
mod graphics;
mod import;
mod model;
mod records;
mod storage;
#[cfg(test)]
mod tests;
mod timer_ui;

use eframe::egui::*;
use graphics::*;
use model::*;
use std::collections::HashMap;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};
use storage::Store;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Page {
    Timer,
    History,
    Stats,
}
#[derive(Clone, Copy, PartialEq)]
enum Dialog {
    Events,
    Settings,
    Sessions,
    RenameSession(usize),
    DeleteSession(usize),
    Import,
    Diagram,
    Solve(Option<usize>),
    Delete(usize),
}
struct Scramble {
    moves: String,
    texture: TextureHandle,
}
struct App {
    store: Store,
    db: Data,
    stats: Stats,
    art: Art,
    palette: Palette,
    dark: bool,
    page: Page,
    dialog: Option<Dialog>,
    pending_import: Option<import::Import>,
    text: String,
    penalty: Penalty,
    request_focus: bool,
    confirm: bool,
    origin: Instant,
    phase: Phase,
    last_result: bool,
    draft: String,
    awake: Sender<bool>,
    timer_area: Rect,
    workers: HashMap<u8, engine::Worker>,
    scramble: Option<Scramble>,
    next: Option<Scramble>,
    error: Option<String>,
    generation: usize,
    waiting_since: Instant,
    notice: Option<(String, Instant)>,
    dirty: bool,
    save_error: bool,
    limit: usize,
}

fn main() -> eframe::Result {
    let Some(store) = Store::open(storage::root()).expect("Cannot open Duck Timer profile") else {
        return Ok(());
    };
    let loaded = store.load();
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/duck.png")).unwrap();
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1220., 830.])
            .with_min_inner_size([760., 610.])
            .with_icon(icon)
            .with_app_id("Duck Timer"),
        multisampling: 0,
        ..Default::default()
    };
    eframe::run_native(
        "Duck Timer",
        options,
        Box::new(move |cc| {
            let ctx = &cc.egui_ctx;
            fonts(ctx);
            match loaded {
                Ok((data, imported)) => Ok(Box::new(App::new(ctx, store, data, imported))),
                Err(err) => Ok(Box::new(LoadError(err.to_string()))),
            }
        }),
    )
}
struct LoadError(String);
impl eframe::App for LoadError {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        CentralPanel::default().show(ctx,|ui|{
            ui.heading("Unable to load Duck Timer data");
            ui.label(&self.0);
            ui.label("Your original data hasn't been overwritten. Close any older version and try again.");
            if ui.button("Close").clicked(){ctx.send_viewport_cmd(ViewportCommand::Close)}
        });
    }
}
fn awake_thread() -> Sender<bool> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let mut guard = None;
        while let Ok(on) = rx.recv() {
            if on && guard.is_none() {
                guard = keepawake::Builder::default()
                    .display(true)
                    .reason("Timing a solve")
                    .app_name("Duck Timer")
                    .app_reverse_domain("org.ducktimer.app")
                    .create()
                    .ok();
            } else if !on {
                guard = None
            }
        }
    });
    tx
}
impl App {
    fn new(ctx: &Context, store: Store, db: Data, imported: bool) -> Self {
        let stats = Stats::new(&db);
        let dark = db.theme == "dark";
        let palette = Palette::new(dark, db.accent);
        let mut app = Self {
            store,
            db,
            stats,
            art: Art::new(ctx),
            dark,
            palette,
            page: Page::Timer,
            dialog: None,
            pending_import: None,
            text: String::new(),
            penalty: Penalty::Ok,
            request_focus: false,
            confirm: false,
            origin: Instant::now(),
            phase: Phase::Idle,
            last_result: false,
            draft: String::new(),
            awake: awake_thread(),
            timer_area: Rect::NOTHING,
            workers: HashMap::new(),
            scramble: None,
            next: None,
            error: None,
            generation: 0,
            waiting_since: Instant::now(),
            notice: None,
            dirty: false,
            save_error: false,
            limit: 100,
        };
        app.apply_style(ctx);
        app.request(ctx);
        if imported {
            app.notify(format!("Imported {} saved solves", app.db.solves.len()));
        }
        app
    }
    fn apply_style(&mut self, ctx: &Context) {
        self.palette = Palette::new(self.dark, self.db.accent);
        let c = self.palette;
        let mut v = if self.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        v.panel_fill = c.bg;
        v.window_fill = c.card;
        v.extreme_bg_color = c.high;
        v.override_text_color = Some(c.text);
        v.widgets.inactive.weak_bg_fill = c.high;
        v.widgets.hovered.weak_bg_fill = c.hover;
        v.selection.bg_fill = c.soft;
        v.selection.stroke = Stroke::new(1.5_f32, c.primary);
        ctx.set_theme(if self.dark { Theme::Dark } else { Theme::Light });
        ctx.set_visuals(v);
        ctx.style_mut(|s| {
            s.text_styles.insert(TextStyle::Body, body(16.));
            s.text_styles.insert(TextStyle::Button, bold(15.));
            s.spacing.item_spacing = vec2(8., 10.);
            s.spacing.interact_size.y = 34.;
        });
    }
    fn notify(&mut self, s: impl Into<String>) {
        self.notice = Some((s.into(), Instant::now() + Duration::from_secs(4)))
    }
    fn refresh(&mut self) {
        self.stats = Stats::new(&self.db);
        self.dirty = true;
    }
    fn group(&self) -> u8 {
        match self.db.event.as_str() {
            "444" | "444bf" => 1,
            "fto" => 2,
            "333mbf" => 3,
            _ => 0,
        }
    }
    fn request(&mut self, ctx: &Context) {
        let group = self.group();
        self.workers
            .entry(group)
            .or_insert_with(|| engine::Worker::spawn(ctx.clone()))
            .request(self.db.event(), self.db.count);
    }
    fn change_event(&mut self, ctx: &Context) {
        self.draft.clear();
        self.scramble = None;
        self.next = None;
        self.last_result = false;
        self.error = None;
        self.limit = 100;
        self.waiting_since = Instant::now();
        self.request(ctx);
        self.refresh()
    }
    fn advance(&mut self, ctx: &Context) {
        self.waiting_since = Instant::now();
        self.draft.clear();
        self.scramble = self.next.take();
        self.generation += 1;
        if self.scramble.is_some() || self.error.take().is_some() {
            self.request(ctx)
        }
    }
    fn poll(&mut self, ctx: &Context) {
        let Some(reply) = self.workers[&self.group()].poll() else {
            return;
        };
        match reply {
            Err(e) => self.error = Some(e),
            Ok((moves, pixels)) => {
                let texture = ctx.load_texture("scramble", pixels, TextureOptions::LINEAR);
                let result = Scramble { moves, texture };
                self.error = None;
                if self.scramble.is_none() {
                    self.generation += 1;
                    self.scramble = Some(result);
                    self.request(ctx);
                } else {
                    self.next = Some(result)
                }
            }
        }
    }
    fn add(&mut self, ctx: &Context, ms: Ms, p: Penalty) {
        if let Some(scramble) = self.scramble.as_ref() {
            self.db.add(ms, p, scramble.moves.clone());
            self.refresh();
            self.last_result = true;
            self.advance(ctx);
        }
    }
    fn remove(&mut self, index: usize) {
        if self.stats.rows.last() == Some(&index) {
            self.last_result = false
        }
        self.db.solves.remove(index);
        self.refresh();
    }
    fn edit(&mut self, index: Option<usize>) {
        self.dialog = Some(Dialog::Solve(index));
        self.request_focus = true;
        self.confirm = false;
        self.text = index
            .map(|i| time(self.db.solves[i].ms, 3))
            .unwrap_or_default();
        self.penalty = index
            .map(|i| self.db.solves[i].penalty)
            .unwrap_or(Penalty::Ok);
    }
    fn typed_inputs(&mut self, ctx: &Context) {
        for event in ctx.input(|i| i.events.clone()) {
            match event {
                Event::Text(s) | Event::Paste(s) => {
                    let s = s.trim();
                    if self.draft.len() + s.len() <= 12
                        && s.bytes().all(|b| b.is_ascii_digit() || b".,:".contains(&b))
                    {
                        self.draft.push_str(s);
                    } else {
                        self.notify("Use digits, a decimal point or a colon.");
                    }
                }
                Event::Key {
                    key,
                    pressed: true,
                    repeat,
                    ..
                } => match key {
                    Key::Backspace => {
                        self.draft.pop();
                    }
                    Key::Escape if self.draft.is_empty() => {
                        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false))
                    }
                    Key::Escape => self.draft.clear(),
                    Key::Enter if !repeat && !self.draft.is_empty() => {
                        if self.scramble.is_none() {
                            self.notify("Wait for the scramble, then press Enter again.");
                        } else if let Some(ms) = parse(&typed_display(&self.draft)) {
                            self.add(ctx, ms, Penalty::Ok);
                        } else {
                            self.notify("Enter a positive time like 12.34 or 1:02.34.");
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }
    fn inputs(&mut self, ctx: &Context) {
        if self.dialog.is_some() || self.page != Page::Timer {
            return;
        }
        if self.db.type_time {
            self.typed_inputs(ctx);
            return;
        }
        let active = self.phase.active();
        for e in ctx.input(|i| i.events.clone()) {
            let now = self.origin.elapsed();
            let (control, pressed) = match e {
                Event::WindowFocused(false)
                | Event::Touch {
                    phase: TouchPhase::Cancel,
                    ..
                } => {
                    self.phase.cancel_hold();
                    continue;
                }
                Event::Key {
                    key: Key::Escape,
                    pressed: true,
                    ..
                } => {
                    if self.phase.active() {
                        self.phase = Phase::Idle
                    } else {
                        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false))
                    }
                    continue;
                }
                Event::Key {
                    key,
                    pressed,
                    repeat: false,
                    modifiers,
                    ..
                } if (!pressed || (!modifiers.ctrl && !modifiers.alt && !modifiers.command))
                    && (key == Key::Space || self.phase.running()) =>
                {
                    (Control::Space, pressed)
                }
                Event::PointerButton {
                    button: PointerButton::Primary,
                    pressed,
                    pos,
                    ..
                } if !pressed || self.timer_area.contains(pos) => (Control::Pointer, pressed),
                _ => continue,
            };
            if pressed && self.scramble.is_some() {
                if let Some((ms, p)) = self.phase.down(control, now, self.db.inspection()) {
                    self.add(ctx, ms, p);
                    break;
                }
            } else if !pressed {
                self.phase.release(control, now, self.db.hold)
            }
        }
        if active != self.phase.active() {
            let _ = self.awake.send(self.phase.active());
        }
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.poll(ctx);
        self.inputs(ctx);
        if let Phase::Running { at, .. } = self.phase {
            match self.db.solve_display {
                SolveDisplay::Full => ctx.request_repaint(),
                SolveDisplay::Seconds => {
                    let elapsed = self.origin.elapsed() - at;
                    ctx.request_repaint_after(Duration::from_secs(elapsed.as_secs() + 1) - elapsed);
                }
                SolveDisplay::Hidden => {}
            }
        } else if self.phase.active() {
            ctx.request_repaint();
        } else {
            if self.store.activate() {
                ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(ViewportCommand::Focus);
            }
            ctx.request_repaint_after(Duration::from_millis(650));
        }
        CentralPanel::default()
            .frame(Frame::NONE.fill(self.palette.bg))
            .show(ctx, |ui| {
                let full = ui.max_rect();
                let layout = timer_ui::Layout::new(full);
                if self.phase.running() && self.db.focus {
                    self.stage(ui, full, true);
                    return;
                }
                if self.phase.active() {
                    ui.disable();
                    ui.set_opacity(1.0)
                }
                self.header(ui, &layout);
                if self.page == Page::Timer {
                    self.scramble_view(ui, &layout);
                    self.stage(ui, layout.stage, false);
                    self.session_row(ui, layout.session, true);
                    self.art.metrics(
                        ui,
                        layout.metrics,
                        &self.stats,
                        self.db.digits,
                        self.palette,
                    );
                } else {
                    self.records(ui, &layout);
                }
            });
        if let Some(dialog) = self.dialog {
            self.dialog_view(ctx, dialog);
            if self.dialog != Some(Dialog::Import) {
                self.pending_import = None;
            }
        }
        if self.dirty {
            self.save_error = self.store.save(&self.db).is_err();
            self.dirty = false;
        }
        let msg = if self.save_error {
            Some("Could not save changes. Export your solves before closing.")
        } else {
            self.notice
                .as_ref()
                .filter(|(_, end)| Instant::now() < *end)
                .map(|(s, _)| s.as_str())
        };
        if let Some(msg) = msg {
            let c = self.palette;
            let p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("notice")));
            let galley = p.layout(msg.into(), body(16.), c.bg, ctx.screen_rect().width() - 90.);
            let area = Rect::from_center_size(
                ctx.screen_rect().center_bottom() - vec2(0., 55.),
                galley.size() + vec2(40., 22.),
            );
            p.rect_filled(area, 24, c.text);
            p.galley(area.min + vec2(20., 11.), galley, c.bg);
        }
    }
}
