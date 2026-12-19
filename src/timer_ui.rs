use super::*;

pub struct Layout {
    pub header: Rect,
    pub scramble: Rect,
    pub stage: Rect,
    pub session: Rect,
    pub metrics: Rect,
}
impl Layout {
    pub fn new(full: Rect) -> Self {
        let w = full.width();
        let h = full.height();
        let small = h < 740.;
        let cw = (w * 0.912).min(1260.);
        let x = (w - cw) / 2.;
        let header = rect(
            x,
            0.,
            cw,
            if small {
                74.
            } else {
                (h * 0.124).clamp(84., 124.)
            },
        );
        let scramble = rect(
            x,
            header.bottom(),
            cw,
            if small {
                138.
            } else {
                (h * 0.24).clamp(170., 250.)
            },
        );
        let mh = if small {
            76.
        } else {
            (h * 0.13).clamp(90., 138.)
        };
        let metrics = rect(x, h - mh - if small { 18. } else { h * 0.044 }, cw, mh);
        let session = rect(x, metrics.top() - if small { 50. } else { 58. }, cw, 42.);
        let stage = rect(
            x,
            scramble.bottom(),
            cw,
            session.top() - scramble.bottom() - 6.,
        );
        Self {
            header,
            scramble,
            stage,
            session,
            metrics,
        }
    }
}
impl App {
    pub fn header(&mut self, ui: &mut Ui, l: &Layout) {
        let c = self.palette;
        let h = l.header;
        let small = h.width() < 865.;
        let p = ui.painter();
        let y = h.center().y;
        let size = (h.width() * 0.024).clamp(21., 30.);
        self.art.draw(
            p,
            "duck",
            pos2(h.left() + size * 0.85, y),
            size * 1.76,
            C::WHITE,
        );
        p.text(
            pos2(h.left() + size * 2.08, y),
            Align2::LEFT_CENTER,
            "Duck Timer",
            title(size),
            c.text,
        );
        let total = if small { 302. } else { 366. };
        let nav = center(h.center(), total, 52.);
        p.rect_filled(nav, 26, c.card);
        let mut left = nav.left() + 5.;
        for (page, name, icon, ratio) in [
            (Page::Timer, "Timer", "Timer", 0.32),
            (Page::History, "History", "History", 0.36),
            (Page::Stats, "Stats", "ChartNoAxesColumn", 0.32),
        ] {
            let width = (total - 10.) * ratio;
            let area = rect(left, y - 21., width, 42.);
            let resp = action(ui, area, name, true);
            if resp.clicked() {
                self.page = page;
                self.limit = 100;
            }
            let on = self.page == page;
            if on || resp.hovered() {
                p.rect_filled(area, 21, if on { c.primary } else { c.high });
            }
            let color = if on { c.on } else { c.muted };
            let tx = p.layout_no_wrap(name.into(), bold(15.), color);
            let start = area.center().x - (tx.size().x + 28.) / 2.;
            self.art.draw(p, icon, pos2(start + 10., y), 20., color);
            p.galley(pos2(start + 28., y - tx.size().y / 2.), tx, color);
            left += width;
        }
        let full = ui.ctx().input(|i| i.viewport().fullscreen.unwrap_or(false));
        let button = |n: f32| {
            center(
                pos2(h.right() - 20. - n * if small { 39. } else { 50. }, y),
                if small { 38. } else { 44. },
                42.,
            )
        };
        if self.art.icon(
            ui,
            button(2.),
            if self.dark { "Sun" } else { "Moon" },
            "Switch theme",
            c,
            false,
            true,
        ) {
            self.dark = !self.dark;
            self.db.theme = if self.dark { "dark" } else { "light" }.into();
            self.dirty = true;
            self.apply_style(ui.ctx());
        }
        if self.art.icon(
            ui,
            button(1.),
            if full { "Minimize" } else { "Maximize" },
            "Toggle fullscreen",
            c,
            false,
            true,
        ) {
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::Fullscreen(!full));
        }
        if self
            .art
            .icon(ui, button(0.), "Settings", "Settings", c, false, true)
        {
            self.dialog = Some(Dialog::Settings)
        }
    }
    pub fn event_button(&mut self, ui: &mut Ui, at: Pos2) {
        let c = self.palette;
        let name = self.db.event().name;
        let g = ui.painter().layout_no_wrap(name.into(), bold(15.), c.tint);
        let area = rect(at.x, at.y, g.size().x + 86., 42.);
        let resp = action(ui, area, "event", true);
        ui.painter().rect_filled(area, 22, c.soft);
        self.art.draw(
            ui.painter(),
            "Box",
            area.left_center() + vec2(25., 0.),
            20.,
            c.tint,
        );
        ui.painter()
            .galley(area.left_center() + vec2(44., -g.size().y / 2.), g, c.tint);
        self.art.draw(
            ui.painter(),
            "ChevronDown",
            area.right_center() - vec2(22., 0.),
            18.,
            c.tint,
        );
        if resp.clicked() {
            self.dialog = Some(Dialog::Events)
        }
    }
    pub fn scramble_view(&mut self, ui: &mut Ui, l: &Layout) {
        let r = l.scramble;
        let c = self.palette;
        let small = r.height() < 150.;
        let inner = r.shrink2(vec2(
            (r.width() * 0.029).max(22.),
            if small { 14. } else { 24. },
        ));
        ui.painter()
            .rect_filled(r, if small { 26 } else { 36 }, c.card);
        let mut moves = inner;
        if self.db.preview {
            let split = inner.right() - (r.width() * 0.235).clamp(185., 300.);
            moves.max.x = split - if small { 18. } else { 32. };
            let mut img = inner;
            img.min.x = split + 18.;
            ui.painter()
                .vline(split, inner.y_range(), Stroke::new(1.0_f32, c.line));
            if let Some(scramble) = &self.scramble {
                picture(ui.painter(), &scramble.texture, img.shrink(2.));
                self.art.draw(
                    ui.painter(),
                    "Expand",
                    img.right_bottom() - vec2(0., 8.),
                    16.,
                    c.muted,
                );
                if action(ui, img, "diagram", true)
                    .on_hover_text("Enlarge scramble")
                    .clicked()
                {
                    self.dialog = Some(Dialog::Diagram)
                }
            }
        }
        self.event_button(ui, moves.min);
        let btn = |offset: f32| center(moves.right_top() + vec2(-22. - offset, 21.), 42., 42.);
        if self.art.icon(
            ui,
            btn(52.),
            "Copy",
            "Copy scramble",
            c,
            true,
            self.scramble.is_some(),
        ) {
            if let Some(s) = &self.scramble {
                ui.ctx().copy_text(s.moves.clone());
                self.notify("Scramble copied")
            }
        }
        if self.art.icon(
            ui,
            btn(0.),
            "Shuffle",
            "New scramble",
            c,
            true,
            self.scramble.is_some(),
        ) {
            self.advance(ui.ctx());
        }
        moves.min.y += if small { 50. } else { 57. };
        if let Some(s) = &self.scramble {
            let mut child = ui.new_child(
                UiBuilder::new()
                    .max_rect(moves)
                    .id_salt(("moves", self.generation)),
            );
            child.set_clip_rect(moves);
            let long = s.moves.len() > 100;
            let size = if long {
                (r.width() * 0.018).clamp(15., 22.)
            } else {
                (r.width() * 0.025).clamp(18., moves.height() * 0.34)
            };
            let mut shown = s.moves.clone();
            if !long {
                let words: Vec<_> = shown.split_whitespace().collect();
                let joined = words.join("  ");
                shown = if words.len() > 17
                    || ui
                        .painter()
                        .layout_no_wrap(joined.clone(), body(size), c.text)
                        .size()
                        .x
                        > moves.width() - 10.
                {
                    let mid = words.len().div_ceil(2);
                    format!("{}\n{}", words[..mid].join("  "), words[mid..].join("  "))
                } else {
                    joined
                };
            }
            ScrollArea::vertical()
                .max_height(moves.height())
                .auto_shrink([false, true])
                .show(&mut child, |ui| {
                    ui.add(
                        Label::new(RichText::new(shown).font(body(size)).color(c.text))
                            .wrap()
                            .selectable(true),
                    );
                });
        } else if let Some(e) = &self.error {
            if pill(
                ui,
                rect(moves.left(), moves.top(), 170., 38.),
                "Retry scramble",
                c,
                false,
            ) {
                self.advance(ui.ctx())
            } else {
                fit(
                    ui.painter(),
                    rect(moves.left() + 182., moves.top(), moves.width() - 184., 38.),
                    e,
                    body(14.),
                    c.warn,
                );
            }
        } else {
            let message = if self.waiting_since.elapsed().as_secs() >= 2 {
                "Preparing scramble tables… You can switch events."
            } else {
                "Generating scramble…"
            };
            fit(ui.painter(), moves, message, body(18.), c.muted);
        }
    }

    pub fn stage(&mut self, ui: &mut Ui, area: Rect, focus: bool) {
        let c = self.palette;
        let phase = self.phase;
        let now = self.origin.elapsed();
        let ready = phase.ready(now, self.db.hold);
        let last = if self.last_result && self.draft.is_empty() && !phase.active() {
            self.stats.rows.last().copied()
        } else {
            None
        };
        let shown = if !self.draft.is_empty() {
            typed_display(&self.draft)
        } else {
            last.map(|i| time(self.db.solves[i].value(), self.db.digits))
                .unwrap_or_else(|| phase.display(now, self.db.digits, self.db.solve_display))
        };
        let p = ui.painter().clone();
        if !phase.active() && shown.len() < 6 {
            self.art.decoration(&p, area, c)
        }
        self.timer_area = area;
        if shown == "..." && !self.db.type_time {
            let radius = area.height().min(area.width()) * 0.045;
            for offset in [-3.5, 0., 3.5] {
                p.circle_filled(area.center() + vec2(offset * radius, 0.), radius, c.digit);
            }
            return;
        }
        if last.is_some() {
            self.timer_area.max.y -= 40.;
        }
        let at = area.center()
            - vec2(
                0.,
                if focus {
                    13.
                } else if last.is_some() {
                    33.
                } else {
                    24.
                },
            );
        let color = if ready {
            c.good
        } else if matches!(phase, Phase::Holding { .. }) {
            c.warn
        } else {
            c.digit
        };
        let max_width = if focus {
            0.84
        } else if shown.len() > 5 || phase.active() {
            0.77
        } else {
            0.47
        };
        let size = (area.height() * if focus { 0.38 } else { 0.65 })
            .min(area.width() * max_width / (shown.len() as f32 * 0.58))
            .min(if focus { 540. } else { 275. });
        // Use equal-width digit positions so the decimal point stays still during a solve.
        let font = title(size);
        let width = p.layout_no_wrap("0".into(), font.clone(), color).size().x;
        let advance = |ch: char| {
            if ch.is_ascii_digit() {
                width
            } else {
                p.layout_no_wrap(ch.to_string(), font.clone(), color)
                    .size()
                    .x
            }
        };
        let total: f32 = shown.chars().map(advance).sum();
        let bounds = center(at, total, size);
        let mut x = bounds.left();
        for ch in shown.chars() {
            let w = advance(ch);
            p.text(
                pos2(x + w / 2., at.y),
                Align2::CENTER_CENTER,
                ch,
                font.clone(),
                color,
            );
            x += w;
        }
        if last.is_some_and(|i| self.db.solves[i].penalty == Penalty::Plus) {
            p.text(
                pos2(bounds.right(), at.y - size * 0.24),
                Align2::LEFT_CENTER,
                "+",
                title(size * 0.25),
                color,
            );
        }
        let hint_at = pos2(
            at.x,
            (at.y + size * 0.5 + 14.).min(self.timer_area.bottom() - 16.),
        );
        let hint = match phase {
            Phase::Idle if self.scramble.is_none() => "Waiting for scramble",
            Phase::Idle if self.db.type_time && self.draft.is_empty() => {
                "Type your time  ·  1234 = 12.34  ·  Enter to save"
            }
            Phase::Idle if self.db.type_time => "Enter to save  ·  Esc to clear",
            Phase::Idle => "",
            Phase::Prepare(_) => "Release for inspection",
            Phase::Inspection(_) => "Hold Space to start",
            Phase::Holding { .. } if ready => "Release to start",
            Phase::Holding { .. } => "Keep holding…",
            Phase::Running { .. } => "Press any key to stop",
        };
        if hint.is_empty() {
            let inspect = self.db.inspection();
            let kbd = center(hint_at - vec2(if inspect { 30. } else { 8. }, 0.), 78., 31.);
            p.rect_filled(kbd, 8, c.card);
            p.rect_stroke(kbd, 8, Stroke::new(1.0_f32, c.line), StrokeKind::Inside);
            p.text(
                kbd.left_center() - vec2(9., 0.),
                Align2::RIGHT_CENTER,
                if inspect { "Press" } else { "Hold" },
                body(16.),
                c.muted,
            );
            p.text(
                kbd.center(),
                Align2::CENTER_CENTER,
                "Space",
                bold(14.),
                c.text,
            );
            p.text(
                kbd.right_center() + vec2(9., 0.),
                Align2::LEFT_CENTER,
                if inspect {
                    "for inspection"
                } else {
                    "to start"
                },
                body(16.),
                c.muted,
            );
        } else {
            p.text(hint_at, Align2::CENTER_CENTER, hint, body(16.), c.muted);
        }
        if let Some(i) = last {
            let base = area.center_bottom() - vec2(0., 18.);
            for (p, x) in [(Penalty::Plus, -77.), (Penalty::Dnf, -11.)] {
                let selected = self.db.solves[i].penalty == p;
                if pill(
                    ui,
                    center(base + vec2(x, 0.), 60., 34.),
                    p.label(),
                    c,
                    selected,
                ) {
                    self.db.solves[i].penalty = if selected { Penalty::Ok } else { p };
                    self.refresh()
                }
            }
            if self.art.icon(
                ui,
                center(base + vec2(44., 0.), 36., 36.),
                "Pencil",
                "Edit last solve",
                c,
                false,
                true,
            ) {
                self.edit(Some(i))
            }
            if self.art.icon(
                ui,
                center(base + vec2(87., 0.), 36., 36.),
                "Trash2",
                "Delete last solve",
                c,
                false,
                true,
            ) {
                self.dialog = Some(Dialog::Delete(i))
            }
        }
    }
    pub fn session_row(&mut self, ui: &mut Ui, area: Rect, timer: bool) {
        let c = self.palette;
        let name = &self.db.active().current().name;
        let p = ui.painter().clone();
        let g = p.layout_no_wrap(name.clone(), title(19.), c.text);
        let width = g.size().x.min((area.width() - 172.).min(196.)) + 66.;
        let button = rect(area.left(), area.top(), width, 42.);
        self.art.draw(
            &p,
            "FolderOpen",
            button.left_center() + vec2(12., 0.),
            23.,
            c.digit,
        );
        fit(
            &p,
            rect(button.left() + 32., button.top(), width - 59., 42.),
            name,
            title(19.),
            c.text,
        );
        self.art.draw(
            &p,
            "ChevronDown",
            button.right_center() - vec2(13., 0.),
            17.,
            c.text,
        );
        if action(ui, button, "sessions", true).clicked() {
            self.text.clear();
            self.dialog = Some(Dialog::Sessions);
        }
        let count = self.stats.rows.len();
        p.vline(
            button.right() + 12.,
            area.center().y - 10.0..=area.center().y + 10.,
            Stroke::new(1.0_f32, c.line),
        );
        p.text(
            button.right_center() + vec2(28., 0.),
            Align2::LEFT_CENTER,
            format!("{count} solve{}", if count == 1 { "" } else { "s" }),
            body(14.),
            c.muted,
        );
        if timer {
            let button = rect(area.right() - 128., area.top(), 128., 42.);
            let toggle = rect(button.left() - 169., area.top(), 150., 42.);
            if switch(
                ui,
                toggle,
                "Inspection",
                !self.db.type_time && self.db.inspection(),
                !self.db.type_time && self.db.event().inspection(),
                c,
            ) {
                self.db.inspection = !self.db.inspection;
                self.dirty = true;
            }
            let resp = action(ui, button, "add", self.scramble.is_some());
            p.rect_filled(button, 22, if resp.hovered() { c.high } else { c.card });
            let color = if self.scramble.is_some() {
                c.text
            } else {
                c.muted
            };
            self.art.draw(
                &p,
                "Keyboard",
                button.left_center() + vec2(26., 0.),
                20.,
                color,
            );
            p.text(
                button.left_center() + vec2(45., 0.),
                Align2::LEFT_CENTER,
                "Add time",
                bold(15.),
                color,
            );
            if resp.clicked() {
                self.edit(None)
            }
        }
    }
}
