use super::*;
impl App {
    pub fn records(&mut self, ui: &mut Ui, layout: &timer_ui::Layout) {
        let c = self.palette;
        let bounds = layout.scramble;
        self.event_button(ui, bounds.min);
        let right_width = (bounds.width() - 280.).min(355.);
        self.session_row(
            ui,
            rect(bounds.right() - right_width, bounds.top(), right_width, 42.),
            false,
        );
        let line = rect(bounds.left(), bounds.top() + 62., bounds.width(), 42.);
        let stats = self.page == Page::Stats;
        let p = ui.painter();
        p.text(
            line.left_center(),
            Align2::LEFT_CENTER,
            if stats { "Stats" } else { "History" },
            title(28.),
            c.text,
        );
        let import_area = rect(line.right() - 450., line.top(), 140., 42.);
        if pill(ui, import_area, "Import CSV", c, false) {
            if let Some(path) = rfd::FileDialog::new()
                .set_title("Import solves")
                .add_filter("CSV", &["csv"])
                .pick_file()
            {
                match import::read(&path, &self.db) {
                    Ok(batch) => {
                        self.pending_import = Some(batch);
                        self.dialog = Some(Dialog::Import);
                    }
                    Err(error) => self.notify(error),
                }
            }
        }
        let p = ui.painter();
        for (export, label, icon, x, enabled) in [
            (
                true,
                "Export CSV",
                "ArrowDownToLine",
                300.,
                !self.stats.rows.is_empty(),
            ),
            (false, "Add time", "Plus", 140., self.scramble.is_some()),
        ] {
            let area = rect(
                line.right() - x,
                line.top(),
                if export { 150. } else { 140. },
                42.,
            );
            let resp = action(ui, area, label, enabled);
            p.rect_filled(
                area,
                21,
                if !enabled {
                    c.card
                } else if !export {
                    c.primary
                } else if resp.hovered() {
                    c.hover
                } else {
                    c.high
                },
            );
            let color = if !enabled {
                c.muted
            } else if export {
                c.text
            } else {
                c.on
            };
            self.art
                .draw(p, icon, area.left_center() + vec2(27., 0.), 20., color);
            p.text(
                area.left_center() + vec2(46., 0.),
                Align2::LEFT_CENTER,
                label,
                bold(15.),
                color,
            );
            if resp.clicked() && enabled {
                if export {
                    self.notify(match storage::export(&self.db) {
                        Ok(path) => format!("Saved to {}", path.display()),
                        Err(e) => format!("Could not export CSV: {e}"),
                    });
                } else {
                    self.edit(None)
                }
            }
        }
        let content = Rect::from_min_max(
            pos2(line.left(), line.bottom() + 16.),
            layout.metrics.right_bottom(),
        );
        let mut child = ui.new_child(UiBuilder::new().max_rect(content));
        child.set_clip_rect(content);
        ScrollArea::vertical()
            .auto_shrink([false, true])
            .id_salt((
                self.page as u8,
                self.db.active().selected.clone(),
                self.db.event.clone(),
            ))
            .show(&mut child, |ui| {
                ui.spacing_mut().item_spacing.y = 0.;
                if stats {
                    self.statistics(ui, layout.metrics.height())
                } else {
                    self.history(ui)
                }
            });
    }
    fn history(&mut self, ui: &mut Ui) {
        let c = self.palette;
        let count = self.stats.rows.len();
        if count == 0 {
            let r = space(ui, 220.);
            let p = ui.painter();
            p.rect_filled(r, 26, c.card);
            self.art
                .draw(p, "History", r.center() - vec2(0., 39.), 42., c.digit);
            p.text(
                r.center() + vec2(0., 8.),
                Align2::CENTER_CENTER,
                "No solves yet",
                title(22.),
                c.text,
            );
            p.text(
                r.center() + vec2(0., 41.),
                Align2::CENTER_CENTER,
                "Start the timer or add a time to see it here.",
                body(16.),
                c.muted,
            );
            return;
        }
        let mut edit = None;
        for (i, &index) in self.stats.rows.iter().rev().take(self.limit).enumerate() {
            let r = space(ui, 58.);
            if !ui.is_rect_visible(r) {
                continue;
            }
            let s = &self.db.solves[index];
            let resp = action(ui, r, &s.id, true);
            if resp.clicked() {
                edit = Some(index)
            }
            let p = ui.painter();
            if resp.hovered() {
                p.rect_filled(r, 12, c.card);
            }
            let start = r.left_center();
            p.text(
                start + vec2(12., 0.),
                Align2::LEFT_CENTER,
                format!("#{}", count - i),
                body(15.),
                c.muted,
            );
            let mut shown = time(s.value(), self.db.digits);
            if s.penalty == Penalty::Plus {
                shown.push_str(" +")
            }
            fit(
                p,
                rect(r.left() + 77., r.top(), 115., r.height()),
                &shown,
                title(21.),
                c.text,
            );
            let clip = rect(r.left() + 205., r.top(), r.width() - 420., r.height());
            p.with_clip_rect(p.clip_rect().intersect(clip)).text(
                clip.left_center(),
                Align2::LEFT_CENTER,
                s.scramble.lines().next().unwrap_or(""),
                body(15.),
                c.text,
            );
            p.text(
                r.right_center() - vec2(42., 0.),
                Align2::RIGHT_CENTER,
                s.local_date(),
                body(15.),
                c.muted,
            );
            self.art.draw(
                p,
                "ChevronRight",
                r.right_center() - vec2(17., 0.),
                19.,
                c.muted,
            );
            p.hline(r.x_range(), r.bottom() - 1., Stroke::new(1.0_f32, c.line));
        }
        if let Some(i) = edit {
            self.edit(Some(i))
        }
        if count > self.limit {
            let r = space(ui, 56.);
            if pill(ui, center(r.center(), 160., 42.), "Show more", c, false) {
                self.limit += 100
            }
        }
    }
    fn statistics(&self, ui: &mut Ui, height: f32) {
        let c = self.palette;
        let d = self.db.digits;
        let r = space(ui, height);
        self.art.metrics(ui, r, &self.stats, d, c);
        ui.add_space(16.);
        let values = &self.stats.values;
        let data = &values[values.len().saturating_sub(50)..];
        let good: Vec<_> = data.iter().copied().filter(|v| *v != DNF).collect();
        let card = space(ui, if good.len() < 2 { 150. } else { 240. });
        let p = ui.painter();
        p.rect_filled(card, 26, c.card);
        if good.len() < 2 {
            p.text(
                card.center(),
                Align2::CENTER_CENTER,
                "Finish two solves to see your trend.",
                body(16.),
                c.muted,
            );
        } else {
            let min = *good.iter().min().unwrap();
            let max = *good.iter().max().unwrap();
            let chart = Rect::from_min_max(card.min + vec2(110., 68.), card.max - vec2(28., 38.));
            p.text(
                card.min + vec2(22., 16.),
                Align2::LEFT_TOP,
                format!("Last {} solves", data.len()),
                title(21.),
                c.text,
            );
            let y = |v: Ms| {
                if v == DNF {
                    chart.bottom() + 21.
                } else if min == max {
                    chart.center().y
                } else {
                    chart.bottom() - chart.height() * (v - min) as f32 / (max - min) as f32
                }
            };
            let mut ticks = vec![min, min + (max - min) / 2, max];
            ticks.dedup();
            for v in ticks {
                p.text(
                    pos2(card.left() + 18., y(v)),
                    Align2::LEFT_CENTER,
                    time(v, d),
                    body(14.),
                    c.muted,
                );
                p.hline(chart.x_range(), y(v), Stroke::new(1.0_f32, c.line));
            }
            let mut prev = None;
            for (i, &v) in data.iter().enumerate() {
                let at = pos2(
                    chart.left() + chart.width() * i as f32 / (data.len() - 1) as f32,
                    y(v),
                );
                if v != DNF {
                    if let Some(last) = prev {
                        p.line_segment([last, at], Stroke::new(2.5_f32, c.primary));
                    }
                    prev = Some(at);
                }
                p.circle_filled(at, 5., if v == DNF { c.warn } else { c.primary });
                ui.interact(
                    center(at, 16., 16.),
                    ui.id().with(("trend", i)),
                    Sense::hover(),
                )
                .on_hover_text(format!(
                    "#{} · {}",
                    values.len() - data.len() + i + 1,
                    time(v, d)
                ));
            }
        }
        let draw = |ui: &mut Ui, labels: [String; 3], header: bool| {
            let row = space(ui, 52.);
            for (i, label) in labels.iter().enumerate() {
                let x = row.left() + row.width() * [0.01, 0.5, 0.75][i];
                ui.painter().text(
                    pos2(x, row.center().y),
                    Align2::LEFT_CENTER,
                    label,
                    if header { bold(16.) } else { body(16.) },
                    c.text,
                );
            }
            ui.painter().hline(
                row.x_range(),
                row.bottom() - 1.,
                Stroke::new(1.0_f32, c.line),
            );
        };
        draw(
            ui,
            ["Average".into(), "Current".into(), "Best".into()],
            true,
        );
        for &(n, current, best) in &self.stats.averages {
            draw(
                ui,
                [
                    format!("{} of {n}", if n == 3 { "Mean" } else { "Average" }),
                    opt(current, d),
                    opt(best, d),
                ],
                false,
            );
        }
        ui.add_space(18.);
        ui.label(RichText::new(format!("{} finished · {} DNF · Mean excludes DNFs. Averages drop the fastest and slowest 5% each, rounded up.",values.len()-self.stats.dnfs,self.stats.dnfs)).color(c.muted).font(body(15.)));
        ui.add_space(15.);
    }
}
fn space(ui: &mut Ui, h: f32) -> Rect {
    ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover())
        .0
}
