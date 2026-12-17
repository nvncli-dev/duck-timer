use crate::engine::raster;
use crate::model::{Stats, opt};
use eframe::egui::*;
use std::collections::HashMap;

pub type C = Color32;
pub fn rgb(n: u32) -> C {
    C::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
pub fn center(at: Pos2, w: f32, h: f32) -> Rect {
    Rect::from_center_size(at, vec2(w, h))
}
pub fn body(size: f32) -> FontId {
    FontId::proportional(size.round())
}
pub fn bold(size: f32) -> FontId {
    FontId::new(size.round(), FontFamily::Name("Bold".into()))
}
pub fn title(size: f32) -> FontId {
    FontId::new(size.round(), FontFamily::Name("Outfit".into()))
}
pub fn fonts(ctx: &Context) {
    let mut defs = FontDefinitions::default();
    for (name, data) in [
        (
            "Bold",
            include_bytes!("../assets/fonts/dm-sans-700.ttf").as_slice(),
        ),
        (
            "Outfit",
            include_bytes!("../assets/fonts/outfit-600.ttf").as_slice(),
        ),
        (
            "Body",
            include_bytes!("../assets/fonts/dm-sans-500.ttf").as_slice(),
        ),
    ] {
        defs.font_data
            .insert(name.into(), FontData::from_static(data).into());
        let mut fallback = defs.families[&FontFamily::Proportional].clone();
        fallback.insert(0, name.into());
        let family = if name == "Body" {
            FontFamily::Proportional
        } else {
            FontFamily::Name(name.into())
        };
        defs.families.insert(family, fallback);
    }
    ctx.set_fonts(defs)
}
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: C,
    pub card: C,
    pub high: C,
    pub hover: C,
    pub text: C,
    pub muted: C,
    pub line: C,
    pub primary: C,
    pub on: C,
    pub soft: C,
    pub tint: C,
    pub digit: C,
    pub good: C,
    pub warn: C,
    pub colors: [C; 4],
}
impl Palette {
    pub fn new(dark: bool, accent: Option<[u8; 3]>) -> Self {
        let [
            bg,
            card,
            high,
            hover,
            text,
            muted,
            line,
            primary,
            on,
            soft,
            tint,
            digit,
            good,
            warn,
            g,
            m,
            l,
            p,
        ] = (if dark {
            [
                0x181815, 0x24241f, 0x30302a, 0x3c3b33, 0xf7f5eb, 0xbcbbae, 0x47473d, 0xffdb73,
                0x3b2d04, 0x514526, 0xffe398, 0xffdd7e, 0xa1e4af, 0xffa58e, 0xffda70, 0xa7dfbd,
                0xccb6fc, 0xffad90,
            ]
        } else {
            [
                0xfffaf0, 0xf4efdf, 0xebe5d3, 0xdfd7bd, 0x252419, 0x65614e, 0xd5cdb6, 0x725400,
                0xfff9e8, 0xffe399, 0x5b4200, 0x594300, 0x176a42, 0xae3726, 0xf2bd39, 0x87cda6,
                0xbda4f0, 0xffa382,
            ]
        })
        .map(rgb);
        let mut palette = Self {
            bg,
            card,
            high,
            hover,
            text,
            muted,
            line,
            primary,
            on,
            soft,
            tint,
            digit,
            good,
            warn,
            colors: [g, m, l, p],
        };
        if let Some(seed) = accent {
            palette.tint_surfaces(seed, dark);
        }
        palette
    }

    fn tint_surfaces(&mut self, seed: [u8; 3], dark: bool) {
        let (hue, saturation, value) = ecolor::hsv_from_rgb(seed.map(|v| v as f32 / 255.));
        // Shift the chosen hue toward black or white to keep text legible in either mode.
        let tone = |offset: f32, brightness: f32, strength: f32| {
            let hue = (hue + offset).rem_euclid(1.);
            let [r, g, b] = ecolor::rgb_from_hsv((hue, saturation * value, 1.));
            let luma = 0.299 * r + 0.587 * g + 0.114 * b;
            let scale = if luma > brightness {
                brightness / luma
            } else {
                (1. - brightness) / (1. - luma)
            };
            let channel =
                |v: f32| ((brightness + (v - luma) * scale * strength) * 255.).round() as u8;
            C::from_rgb(channel(r), channel(g), channel(b))
        };
        let shade = |night, day, strength| tone(0., if dark { night } else { day }, strength);
        self.bg = shade(0.09, 0.98, 0.14);
        self.card = shade(0.14, 0.94, 0.19);
        self.high = shade(0.19, 0.89, 0.22);
        self.hover = shade(0.24, 0.83, 0.28);
        self.line = shade(0.30, 0.79, 0.24);
        self.text = shade(0.96, 0.13, 0.12);
        self.muted = shade(0.74, 0.37, 0.14);
        self.primary = shade(0.79, 0.32, 0.94);
        self.on = shade(0.15, 0.99, 0.60);
        self.soft = shade(0.27, 0.86, 0.63);
        self.tint = shade(0.88, 0.23, 0.85);
        self.digit = shade(0.81, 0.28, 0.96);
        self.colors = [0., 0.16, -0.15, 0.42]
            .map(|offset| tone(offset, if dark { 0.78 } else { 0.71 }, 0.87));
    }
}
pub struct Art(HashMap<String, TextureHandle>);
impl Art {
    pub fn new(ctx: &Context) -> Self {
        let mut map = HashMap::new();
        let mut add = |name: &str, svg: &str, size| {
            let pixels = raster(svg, [size, size], &Default::default()).expect("bundled drawing");
            map.insert(
                name.into(),
                ctx.load_texture(name, pixels, TextureOptions::LINEAR),
            );
        };
        add("duck", include_str!("../assets/duck.svg"), 160);
        macro_rules! icons{($($name:literal),*)=>{$(add($name,include_str!(concat!("../assets/icons/",$name,".svg")),80);)*}}
        icons!(
            "Timer",
            "History",
            "ChartNoAxesColumn",
            "Settings",
            "Sun",
            "Moon",
            "Maximize",
            "Minimize",
            "ChevronDown",
            "Copy",
            "Shuffle",
            "Check",
            "Box",
            "Plus",
            "FolderOpen",
            "Expand",
            "Pencil",
            "Keyboard",
            "Trash2",
            "RotateCw",
            "X",
            "Trophy",
            "ChartNoAxesCombined",
            "Layers",
            "Grid2x2",
            "ArrowDownToLine",
            "ChevronRight"
        );
        let shapes: HashMap<String, String> =
            serde_json::from_str(include_str!("../assets/material-shapes.json")).unwrap();
        for (name, d) in shapes {
            let angle = match name.as_str() {
                "soft_burst" => -12,
                "flower" => 15,
                "puffy" => -25,
                _ => 0,
            };
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 380 380" width="380" height="380"><path fill="white" transform="rotate({angle} 190 190)" d="{d}"/></svg>"#
            );
            add(&name, &svg, 192);
        }
        Self(map)
    }
    pub fn draw(&self, p: &Painter, name: &str, at: Pos2, size: f32, color: C) {
        p.image(
            self.0[name].id(),
            center(at, size, size),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            color,
        );
    }
    pub fn decoration(&self, p: &Painter, stage: Rect, c: Palette) {
        let s = (stage.width() * 0.96 / 1000.).min(stage.height() * 0.95 / 300.);
        for (name, x, y, size, color) in [
            ("soft_burst", 83., 112., 80., 0),
            ("soft_burst", 121., 76., 25., 0),
            ("puffy", 188., 197., 58., 2),
            ("circle", 203., 71., 14., 1),
            ("flower", 877., 115., 81., 1),
            ("circle", 936., 193., 14., 0),
            ("soft_boom", 792., 197., 55., 3),
        ] {
            self.draw(
                p,
                name,
                stage.center() + vec2(x - 500., y - 150.) * s,
                size * s,
                c.colors[color],
            );
        }
    }
    pub fn icon(
        &self,
        ui: &mut Ui,
        area: Rect,
        name: &str,
        tip: &str,
        c: Palette,
        filled: bool,
        enabled: bool,
    ) -> bool {
        let resp = action(ui, area, tip, enabled);
        let hover = resp.hovered() && enabled;
        let p = ui.painter();
        if filled || hover {
            p.rect_filled(area, 100, if hover { c.hover } else { c.high });
        }
        self.draw(
            p,
            name,
            area.center(),
            if filled { 19. } else { 22. },
            if enabled {
                c.text
            } else {
                c.muted.gamma_multiply(0.55)
            },
        );
        enabled && resp.on_hover_text(tip).clicked()
    }
    pub fn metrics(&self, ui: &Ui, area: Rect, stats: &Stats, digits: usize, c: Palette) {
        let p = ui.painter();
        let w = (area.width() - 36.) / 4.;
        for (i, (label, shape, icon)) in [
            ("Best", "cookie_12", "Trophy"),
            ("Mean", "diamond", "ChartNoAxesCombined"),
            ("Ao5", "clover_4", "Layers"),
            ("Ao12", "pill", "Grid2x2"),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(
                area.left() + (w + 12.) * i as f32,
                area.top(),
                w,
                area.height(),
            );
            p.rect_filled(r, if w < 215. { 20 } else { 26 }, c.card);
            let d = (area.height() * 0.6).min(w * 0.28).min(76.);
            let at = r.left_center() + vec2(w * 0.09 + d / 2., 0.);
            self.draw(p, shape, at, d * 1.12, c.colors[i]);
            self.draw(p, icon, at, d * 0.44, rgb(0x30281c));
            let x = at.x + d / 2. + w * 0.06;
            p.text(
                pos2(x, at.y - 13.),
                Align2::LEFT_CENTER,
                label,
                body(15.),
                c.muted,
            );
            let value = opt(stats.metrics[i], digits);
            fit(
                p,
                rect(x, at.y - 2., r.right() - x - 8., 32.),
                &value,
                title((w * 0.107).clamp(20., 32.)),
                c.text,
            );
        }
    }
}
pub fn fit(p: &Painter, r: Rect, text: &str, mut font: FontId, color: C) {
    let mut g = p.layout_no_wrap(text.into(), font.clone(), color);
    if g.size().x > r.width() {
        font.size = (font.size * r.width() / g.size().x).max(10.).floor();
        g = p.layout_no_wrap(text.into(), font, color);
    }
    p.with_clip_rect(p.clip_rect().intersect(r)).galley(
        pos2(r.left(), r.center().y - g.size().y / 2.),
        g,
        color,
    );
}
pub fn action(ui: &Ui, r: Rect, id: impl std::hash::Hash, enabled: bool) -> Response {
    let response = ui.interact(
        r,
        ui.id().with(id),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if enabled && ui.is_enabled() {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}
pub fn picture(p: &Painter, tex: &TextureHandle, area: Rect) {
    let size = tex.size_vec2();
    let scale = (area.width() / size.x).min(area.height() / size.y);
    p.image(
        tex.id(),
        Rect::from_center_size(area.center(), size * scale),
        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
        C::WHITE,
    );
}
pub fn pill(ui: &mut Ui, area: Rect, text: &str, c: Palette, selected: bool) -> bool {
    let resp = action(ui, area, text, true);
    let p = ui.painter();
    p.rect_filled(
        area,
        100,
        if selected {
            c.primary
        } else if resp.hovered() {
            c.hover
        } else {
            c.high
        },
    );
    p.text(
        area.center(),
        Align2::CENTER_CENTER,
        text,
        bold(15.),
        if selected { c.on } else { c.text },
    );
    resp.clicked()
}
pub fn switch(
    ui: &mut Ui,
    area: Rect,
    label: &str,
    value: bool,
    enabled: bool,
    c: Palette,
) -> bool {
    let resp = action(ui, area, label, enabled);
    let p = ui.painter();
    let color = if !enabled {
        c.line
    } else if resp.hovered() {
        c.text
    } else {
        c.muted
    };
    p.text(
        area.left_center(),
        Align2::LEFT_CENTER,
        label,
        body(16.),
        color,
    );
    let track = center(area.right_center() - vec2(26., 0.), 52., 32.);
    p.rect_filled(track, 16, if value { c.primary } else { c.high });
    if !value {
        p.rect_stroke(track, 16, Stroke::new(2.0_f32, color), StrokeKind::Inside);
    }
    let progress = ui.ctx().animate_bool_with_time(resp.id, value, 0.12);
    let pos = track.center() + vec2(-10. + 20. * progress, 0.);
    p.circle_filled(pos, 8. + 4. * progress, if value { c.on } else { color });
    if value {
        p.line_segment(
            [pos + vec2(-5., 0.), pos + vec2(-1., 4.)],
            Stroke::new(2.0_f32, c.primary),
        );
        p.line_segment(
            [pos + vec2(-1., 4.), pos + vec2(6., -4.)],
            Stroke::new(2.0_f32, c.primary),
        );
    }
    resp.clicked() && enabled
}
