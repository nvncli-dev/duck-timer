use super::*;

fn row(ui: &mut Ui, height: f32) -> Rect {
    ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover())
        .0
}
fn action_button(
    ui: &mut Ui,
    r: Rect,
    label: &str,
    c: Palette,
    enabled: bool,
    primary: bool,
) -> bool {
    let resp = action(ui, r, label, enabled);
    let bg = if !enabled {
        c.high
    } else if primary {
        c.primary
    } else if resp.hovered() {
        c.hover
    } else {
        c.high
    };
    let fg = if !enabled {
        c.muted.gamma_multiply(0.55)
    } else if primary {
        c.on
    } else if label.starts_with("Delete") {
        c.warn
    } else {
        c.text
    };
    ui.painter().rect_filled(r, 22, bg);
    ui.painter()
        .text(r.center(), Align2::CENTER_CENTER, label, bold(16.), fg);
    resp.clicked() && enabled
}
fn input(ui: &mut Ui, text: &mut String, hint: &str, request: &mut bool, max: usize) -> bool {
    let resp = ui.add(
        TextEdit::singleline(text)
            .font(body(18.))
            .hint_text(hint)
            .char_limit(max)
            .desired_width(f32::INFINITY)
            .margin(Margin::symmetric(12, 10)),
    );
    if *request {
        resp.request_focus();
        *request = false
    }
    resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
}
fn notation(ui: &mut Ui, moves: &str, height: f32) {
    ScrollArea::vertical().max_height(height).show(ui, |ui| {
        ui.add(
            Label::new(RichText::new(moves).font(body(17.)))
                .wrap()
                .selectable(true),
        );
    });
}
impl App {
    pub fn dialog_view(&mut self, ctx: &Context, dialog: Dialog) {
        let c = self.palette;
        let (heading, wide) = match dialog {
            Dialog::Events => ("Choose event".to_owned(), true),
            Dialog::Sessions => (format!("{} sessions", self.db.event().name), false),
            Dialog::RenameSession(_) => ("Rename session".into(), false),
            Dialog::DeleteSession(_) => ("Delete session?".into(), false),
            Dialog::Import => ("Import CSV".into(), false),
            Dialog::Settings => ("Settings".into(), false),
            Dialog::Diagram => (self.db.event().name.to_owned(), true),
            Dialog::Delete(_) => ("Delete last solve?".into(), false),
            Dialog::Solve(None) => ("Add time".into(), false),
            Dialog::Solve(Some(i)) => (
                format!(
                    "Solve #{}",
                    self.stats
                        .rows
                        .iter()
                        .position(|&s| s == i)
                        .unwrap_or_default()
                        + 1
                ),
                false,
            ),
        };
        let width = (ctx.screen_rect().width() - 110.).min(if wide { 700. } else { 410. });
        let response = Modal::new(Id::new(("dialog", heading.as_str())))
            .frame(Frame::NONE.fill(c.card).inner_margin(26).corner_radius(30))
            .backdrop_color(C::from_black_alpha(155))
            .show(ctx, |ui| {
                ui.set_width(width);
                let area = row(ui, 40.);
                ui.painter().text(
                    area.left_center(),
                    Align2::LEFT_CENTER,
                    heading,
                    title(26.),
                    c.text,
                );
                if self.art.icon(
                    ui,
                    center(area.right_center() - vec2(18., 0.), 38., 38.),
                    "X",
                    "Close",
                    c,
                    false,
                    true,
                ) {
                    self.dialog = None;
                    return;
                }
                ui.add_space(6.);
                match dialog {
                    Dialog::Events => {
                        let h = ((ctx.screen_rect().height() - 225.) / 6.).clamp(38., 50.);
                        for events in EVENTS.chunks(3) {
                            let line = row(ui, h);
                            for (i, &ev) in events.iter().enumerate() {
                                let w = (width - 16.) / 3.;
                                let r = rect(line.left() + i as f32 * (w + 8.), line.top(), w, h);
                                let resp = action(ui, r, ev.id, true);
                                let chosen = self.db.event == ev.id;
                                let bg = if chosen {
                                    c.primary
                                } else if resp.hovered() {
                                    c.hover
                                } else {
                                    c.high
                                };
                                ui.painter().rect_filled(r, 16, bg);
                                fit(
                                    ui.painter(),
                                    r.shrink2(vec2(12., 0.)),
                                    ev.name,
                                    bold(16.),
                                    if chosen { c.on } else { c.text },
                                );
                                if chosen {
                                    self.art.draw(
                                        ui.painter(),
                                        "Check",
                                        r.right_center() - vec2(18., 0.),
                                        18.,
                                        c.on,
                                    );
                                }
                                if resp.clicked() {
                                    if !chosen {
                                        self.db.event = ev.id.into();
                                        self.change_event(ctx);
                                    }
                                    self.dialog = None;
                                }
                            }
                        }
                        ui.horizontal(|ui| {
                            ui.label("Multi-Blind cubes");
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let old = self.db.count;
                                ComboBox::from_id_salt("count")
                                    .selected_text(old.to_string())
                                    .show_ui(ui, |ui| {
                                        for n in 2..=100 {
                                            ui.selectable_value(
                                                &mut self.db.count,
                                                n,
                                                n.to_string(),
                                            );
                                        }
                                    });
                                if old != self.db.count {
                                    self.dirty = true;
                                    if self.db.event == "333mbf" {
                                        self.change_event(ctx)
                                    }
                                }
                            });
                        });
                    }
                    Dialog::Settings => self.settings(ui, ctx, width),
                    Dialog::Sessions => self.sessions(ui, ctx),
                    Dialog::RenameSession(index) => self.rename_session(ui, index),
                    Dialog::DeleteSession(index) => self.confirm_session_delete(ui, index),
                    Dialog::Import => self.import_preview(ui, ctx),
                    Dialog::Diagram => {
                        if let Some(s) = &self.scramble {
                            let area = row(ui, ctx.screen_rect().height() * 0.45);
                            picture(ui.painter(), &s.texture, area);
                            notation(ui, &s.moves, ctx.screen_rect().height() * 0.23);
                        }
                    }
                    Dialog::Delete(i) => {
                        let r = row(ui, 44.);
                        if pill(ui, rect(r.left(), r.top(), 125., 44.), "Cancel", c, false) {
                            self.dialog = None
                        }
                        if action_button(
                            ui,
                            rect(r.right() - 225., r.top(), 225., 44.),
                            &format!("Delete {}", time(self.db.solves[i].value(), self.db.digits)),
                            c,
                            true,
                            false,
                        ) {
                            self.remove(i);
                            self.dialog = None
                        }
                    }
                    Dialog::Solve(index) => {
                        ui.label("Time before penalties");
                        let enter = input(
                            ui,
                            &mut self.text,
                            "12.345 or 1:02.34",
                            &mut self.request_focus,
                            16,
                        );
                        let ms = parse(&self.text);
                        if !self.text.is_empty() && ms.is_none() {
                            ui.colored_label(
                                c.warn,
                                "Enter a positive time in seconds or minutes and seconds.",
                            );
                        }
                        let line = row(ui, 42.);
                        for (i, p) in [Penalty::Ok, Penalty::Plus, Penalty::Dnf]
                            .into_iter()
                            .enumerate()
                        {
                            let w = (width - 16.) / 3.;
                            if pill(
                                ui,
                                rect(line.left() + i as f32 * (w + 8.), line.top(), w, 42.),
                                p.label(),
                                c,
                                self.penalty == p,
                            ) {
                                self.penalty = p
                            }
                        }
                        if let Some(i) = index {
                            ui.label(RichText::new(self.db.solves[i].local_date()).color(c.muted));
                            notation(
                                ui,
                                &self.db.solves[i].scramble,
                                ctx.screen_rect().height() * 0.21,
                            );
                        }
                        let area = row(ui, 44.);
                        let left = rect(area.left(), area.top(), 125., 44.);
                        let right = rect(area.right() - 198., area.top(), 198., 44.);
                        if self.confirm {
                            if pill(ui, left, "Cancel", c, false) {
                                self.confirm = false
                            }
                            if action_button(ui, right, "Delete this solve?", c, true, false) {
                                self.remove(index.unwrap());
                                self.dialog = None;
                            }
                        } else {
                            if index.is_some() && action_button(ui, left, "Delete", c, true, false)
                            {
                                self.confirm = true
                            }
                            let save = action_button(
                                ui,
                                right,
                                if index.is_some() {
                                    "Save changes"
                                } else {
                                    "Add time"
                                },
                                c,
                                ms.is_some(),
                                true,
                            );
                            if let Some(ms) = ms.filter(|_| save || enter) {
                                if let Some(i) = index {
                                    self.db.solves[i].ms = ms;
                                    self.db.solves[i].penalty = self.penalty;
                                    self.refresh();
                                } else {
                                    self.add(ctx, ms, self.penalty)
                                }
                                self.dialog = None;
                            }
                        }
                    }
                }
            });
        if response.should_close() {
            self.dialog = None;
        }
    }
}

impl App {
    fn settings(&mut self, ui: &mut Ui, ctx: &Context, width: f32) {
        let c = self.palette;
        if ctx.screen_rect().height() < 680. {
            ui.spacing_mut().item_spacing.y = 6.;
        }
        self.theme_picker(ui);
        let line = row(ui, 38.);
        let w = (width - 8.) / 2.;
        for (i, label) in ["Space / tap", "Type your time"].into_iter().enumerate() {
            let typed = i == 1;
            let area = rect(
                line.left() + i as f32 * (w + 8.),
                line.top(),
                w,
                line.height(),
            );
            if pill(ui, area, label, c, self.db.type_time == typed) && self.db.type_time != typed {
                self.db.type_time = typed;
                self.draft.clear();
                self.dirty = true;
            }
        }
        ui.separator();
        for (label, value) in [
            ("Focus mode during solves", self.db.focus),
            ("Scramble diagram", self.db.preview),
            ("Show milliseconds", self.db.digits == 3),
        ] {
            if self.db.type_time && label == "Focus mode during solves" {
                continue;
            }
            let area = row(ui, 38.);
            if switch(ui, area, label, value, true, c) {
                match label {
                    "Scramble diagram" => self.db.preview = !value,
                    "Show milliseconds" => self.db.digits = if value { 2 } else { 3 },
                    _ => self.db.focus = !value,
                }
                self.dirty = true;
            }
        }
        if !self.db.type_time {
            ui.label("Time during solves");
            let options = [
                ("Full time", SolveDisplay::Full),
                ("Seconds only", SolveDisplay::Seconds),
                ("Hidden (…)", SolveDisplay::Hidden),
            ];
            let line = row(ui, 38.);
            let width = (line.width() - 16.) / 3.;
            for (i, (label, mode)) in options.into_iter().enumerate() {
                let area = rect(
                    line.left() + i as f32 * (width + 8.),
                    line.top(),
                    width,
                    line.height(),
                );
                let selected = self.db.solve_display == mode;
                if pill(ui, area, label, c, selected) && !selected {
                    self.db.solve_display = mode;
                    self.dirty = true;
                }
            }
            ui.add_space(4.);
            ui.horizontal(|ui| {
                ui.label("Hold to start");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ComboBox::from_id_salt("hold")
                        .selected_text(format!("{} ms", self.db.hold))
                        .show_ui(ui, |ui| {
                            for n in [100, 200, 300, 500, 700, 1000] {
                                if ui
                                    .selectable_value(&mut self.db.hold, n, format!("{n} ms"))
                                    .changed()
                                {
                                    self.dirty = true;
                                }
                            }
                        });
                });
            });
        }
        ui.separator();
        ScrollArea::vertical().max_height((ctx.screen_rect().height()-553.).clamp(46.,190.)).show(ui, |ui| {
                    if self.db.type_time {
                        ui.label("Type 1234 for 12.34 seconds, or enter 12.345 or 1:02.34. Press Enter to save, Backspace to correct a digit or Esc to clear.");
                    } else {
                    ui.label("Hold Space or press the timer until it turns green, then release. Press any key or tap to stop. Escape cancels an attempt.");
                    ui.label("With inspection on, tap first. Starting at 15 seconds adds +2. At 17 seconds the result is DNF. Blindfolded and Fewest Moves events skip inspection.");
                    }
                    let version = env!("CARGO_PKG_VERSION");
                    ui.label(RichText::new(format!("Duck Timer {version}  ·  Rust  ·  Practice scrambles by csTimer\nSaved on this device")).color(c.muted).font(body(14.)));
                    });
    }
    fn sessions(&mut self, ui: &mut Ui, ctx: &Context) {
        let c = self.palette;
        let mut select = None;
        ScrollArea::vertical()
            .max_height(ctx.screen_rect().height() * 0.38)
            .show(ui, |ui| {
                for (index, s) in self.db.active().sessions.iter().enumerate() {
                    let area = row(ui, 46.);
                    let mut name = area;
                    name.max.x -= 94.;
                    let resp = action(ui, name, &s.id, true);
                    let on = s.id == self.db.active().selected;
                    ui.painter().rect_filled(
                        name,
                        15,
                        if on {
                            c.primary
                        } else if resp.hovered() {
                            c.hover
                        } else {
                            c.high
                        },
                    );
                    fit(
                        ui.painter(),
                        name.shrink2(vec2(14., 0.)),
                        &s.name,
                        bold(16.),
                        if on { c.on } else { c.text },
                    );
                    if resp.clicked() {
                        select = Some(s.id.clone());
                    }
                    let button = |offset| center(area.right_center() - vec2(offset, 0.), 40., 40.);
                    if self.art.icon(
                        ui,
                        button(66.),
                        "Pencil",
                        &format!("Rename session {}", index + 1),
                        c,
                        false,
                        true,
                    ) {
                        self.text = s.name.clone();
                        self.request_focus = true;
                        self.dialog = Some(Dialog::RenameSession(index));
                    }
                    if self.art.icon(
                        ui,
                        button(21.),
                        "Trash2",
                        &format!("Delete session {}", index + 1),
                        c,
                        false,
                        true,
                    ) {
                        self.dialog = Some(Dialog::DeleteSession(index));
                    }
                }
            });
        if self.dialog != Some(Dialog::Sessions) {
            return;
        }
        ui.label("New session");
        let enter = input(
            ui,
            &mut self.text,
            &format!("Session {}", self.db.active().sessions.len() + 1),
            &mut self.request_focus,
            36,
        );
        let area = row(ui, 43.);
        let valid = !self.text.trim().is_empty();
        if action_button(ui, area, "Create session", c, valid, true) || (enter && valid) {
            let id = id();
            self.db.active_mut().sessions.push(Session {
                id: id.clone(),
                name: self.text.trim().to_owned(),
            });
            select = Some(id)
        }
        if let Some(id) = select {
            self.draft.clear();
            self.db.active_mut().selected = id;
            self.refresh();
            self.last_result = false;
            self.limit = 100;
            self.dialog = None;
        }
    }

    fn session_back(&mut self) {
        self.text.clear();
        self.request_focus = false;
        self.dialog = Some(Dialog::Sessions);
    }

    fn rename_session(&mut self, ui: &mut Ui, index: usize) {
        let enter = input(
            ui,
            &mut self.text,
            "Session name",
            &mut self.request_focus,
            36,
        );
        let valid = !self.text.trim().is_empty();
        let line = row(ui, 44.);
        if pill(
            ui,
            rect(line.left(), line.top(), 125., 44.),
            "Cancel",
            self.palette,
            false,
        ) {
            self.session_back();
            return;
        }
        if action_button(
            ui,
            rect(line.right() - 190., line.top(), 190., 44.),
            "Save name",
            self.palette,
            valid,
            true,
        ) || (enter && valid)
        {
            self.db.active_mut().sessions[index].name = self.text.trim().to_owned();
            self.dirty = true;
            self.session_back();
        }
    }

    fn confirm_session_delete(&mut self, ui: &mut Ui, index: usize) {
        let session = &self.db.active().sessions[index];
        let count = self
            .db
            .solves
            .iter()
            .filter(|s| s.event == self.db.event && s.session == session.id)
            .count();
        ui.label(format!(
            "Permanently delete “{}” and its {} solves? This cannot be undone.",
            session.name,
            self.db.event().name
        ));
        ui.label(RichText::new(format!("Solves to delete: {count}")).color(self.palette.warn));
        if self.db.active().sessions.len() == 1 {
            ui.label("A new empty session will be created.");
        }
        let line = row(ui, 44.);
        if pill(
            ui,
            rect(line.left(), line.top(), 125., 44.),
            "Cancel",
            self.palette,
            false,
        ) {
            self.session_back();
        } else if action_button(
            ui,
            rect(line.right() - 190., line.top(), 190., 44.),
            "Delete session",
            self.palette,
            true,
            false,
        ) {
            let mut updated = self.db.clone();
            updated.delete_session(index);
            if self.save_batch(updated, ui.ctx()) {
                self.session_back();
            }
        }
    }

    fn save_batch(&mut self, updated: Data, ctx: &Context) -> bool {
        if let Err(e) = self.store.save(&updated) {
            self.notify(format!("Could not save changes: {e}"));
            return false;
        }
        let changed_event = self.db.event != updated.event;
        self.draft.clear();
        self.db = updated;
        self.last_result = false;
        self.limit = 100;
        if changed_event {
            self.change_event(ctx);
        } else {
            self.stats = Stats::new(&self.db);
        }
        self.dirty = false;
        self.save_error = false;
        true
    }

    fn import_preview(&mut self, ui: &mut Ui, ctx: &Context) {
        let batch = self.pending_import.as_ref().unwrap();
        ui.label("Destination sessions");
        let count = batch.solves.len();
        if batch.duplicates > 0 {
            ui.label(format!("Already saved: {} (skipped)", batch.duplicates));
        }
        ScrollArea::vertical().max_height(190.).show(ui, |ui| {
            for event in EVENTS {
                let n = batch.solves.iter().filter(|s| s.event == event.id).count();
                if n > 0 {
                    ui.label(format!(
                        "{}  →  {}  ·  {n}",
                        event.name,
                        self.db.by_event[event.id].current().name
                    ));
                }
            }
        });
        let line = row(ui, 44.);
        if pill(
            ui,
            rect(line.left(), line.top(), 125., 44.),
            "Cancel",
            self.palette,
            false,
        ) {
            self.dialog = None;
        } else if action_button(
            ui,
            rect(line.right() - 230., line.top(), 230., 44.),
            &format!("Import {count}"),
            self.palette,
            count > 0,
            true,
        ) {
            let mut updated = self.db.clone();
            if !batch.solves.iter().any(|s| s.event == updated.event) {
                updated.event = batch.solves[0].event.clone();
            }
            let events: std::collections::HashSet<_> =
                batch.solves.iter().map(|s| s.event.as_str()).collect();
            let (mut merged, others): (Vec<_>, Vec<_>) = updated
                .solves
                .into_iter()
                .partition(|s| events.contains(s.event.as_str()) && self.db.is_selected(s));
            merged.extend_from_slice(&batch.solves);
            merged.sort_by_key(|s| s.date);
            updated.solves = others;
            updated.solves.append(&mut merged);
            if self.save_batch(updated, ctx) {
                self.notify(format!("Imported {count}"));
                self.dialog = None;
            }
        }
    }
}

impl App {
    fn theme_picker(&mut self, ui: &mut Ui) {
        let c = self.palette;
        let presets = [
            ("Duck yellow", None),
            ("Coral", Some([255, 104, 79])),
            ("Rose", Some([246, 78, 151])),
            ("Violet", Some([154, 89, 255])),
            ("Sky", Some([55, 152, 255])),
            ("Teal", Some([0, 187, 169])),
            ("Leaf", Some([108, 190, 53])),
        ];
        let mut selected = self.db.accent;
        let name = presets
            .iter()
            .find(|(_, color)| *color == selected)
            .map_or("Custom", |(name, _)| *name);
        ui.horizontal(|ui| {
            ui.label("Color theme");
            ui.label(RichText::new(name).color(c.primary));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut seed = selected.unwrap_or([255, 205, 59]);
                if ui
                    .color_edit_button_srgb(&mut seed)
                    .on_hover_text("Pick a custom color")
                    .changed()
                {
                    selected = Some(seed);
                }
                ui.label("Custom");
            });
        });
        let line = row(ui, 44.);
        let step = line.width() / presets.len() as f32;
        for (i, (name, seed)) in presets.into_iter().enumerate() {
            let at = line.left_center() + vec2(step * (i as f32 + 0.5), 0.);
            let response = action(ui, center(at, step - 4., 44.), name, true).on_hover_text(name);
            let swatch = Palette::new(true, seed);
            if selected == seed || response.hovered() {
                ui.painter().circle_stroke(
                    at,
                    21.,
                    Stroke::new(2.0_f32, if selected == seed { c.text } else { c.muted }),
                );
            }
            ui.painter().circle_filled(at, 17., swatch.primary);
            if selected == seed {
                self.art.draw(ui.painter(), "Check", at, 21., swatch.on);
            }
            if response.clicked() {
                selected = seed;
            }
        }
        if selected != self.db.accent {
            self.db.accent = selected;
            self.apply_style(ui.ctx());
            self.dirty = true;
            ui.ctx().request_repaint();
        }
    }
}
