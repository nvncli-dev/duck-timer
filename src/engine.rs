use crate::model::EventSpec;
use eframe::egui::{self, ColorImage};
use resvg::{tiny_skia, usvg};
use rquickjs::{CatchResultExt, Context, Function, Runtime};
use std::sync::mpsc::{Receiver, Sender, channel};

pub fn raster(svg: &str, size: [u32; 2], options: &usvg::Options) -> Result<ColorImage, String> {
    let tree = usvg::Tree::from_str(svg, options).map_err(|e| e.to_string())?;
    let scale = (size[0] as f32 / tree.size().width()).min(size[1] as f32 / tree.size().height());
    let width = (tree.size().width() * scale).ceil() as u32;
    let height = (tree.size().height() * scale).ceil() as u32;
    let mut pix = tiny_skia::Pixmap::new(width, height).ok_or("Diagram size is invalid")?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pix.as_mut(),
    );
    Ok(ColorImage::from_rgba_premultiplied(
        [width as usize, height as usize],
        pix.data(),
    ))
}

struct Generator {
    context: Context,
    options: usvg::Options<'static>,
}
impl Generator {
    fn new(use_tables: bool) -> Result<Self, String> {
        let rt = Runtime::new().map_err(|e| e.to_string())?;
        rt.set_max_stack_size(4 * 1024 * 1024);
        let context = Context::full(&rt).map_err(|e| e.to_string())?;
        // Isolated JS context for the original csTimer module. No host files, network or browser.
        let seed = crate::model::id();
        context.with(|ctx| {
            ctx.eval::<(), _>(
                "var self=globalThis, WorkerGlobalScope=Object, module={exports:{}};",
            )
            .catch(&ctx)
            .map_err(|e| e.to_string())?;
            let mut module = include_str!("../vendor/cstimer_module.js").to_owned();
            if use_tables {
                use std::io::Read;
                // scripts/tables.cjs generates immutable tables and checks output equivalence.
                let start = "function Oa(){Oa=r;$.now();bb();X();F();k();Z();x();fa();";
                let end = "Ab=new da}function Sa";
                let offset = module.find(start).ok_or("Unknown csTimer init")? + start.len();
                let stop = module.find(end).ok_or("Unknown csTimer tables")?;
                module.replace_range(offset..stop, include_str!("../vendor/load-tables.js"));
                let mut raw = Vec::new();
                flate2::read::DeflateDecoder::new(
                    include_bytes!("../vendor/444.deflate").as_slice(),
                )
                .read_to_end(&mut raw)
                .map_err(|e| e.to_string())?;
                let data = raw
                    .chunks_exact(4)
                    .map(|p| i32::from_le_bytes(p.try_into().unwrap()))
                    .collect::<Vec<_>>();
                let tables =
                    rquickjs::TypedArray::new(ctx.clone(), data).map_err(|e| e.to_string())?;
                ctx.globals()
                    .set("duckTables", tables)
                    .map_err(|e| e.to_string())?;
            }
            ctx.eval::<(), _>(module)
                .catch(&ctx)
                .map_err(|e| e.to_string())?;
            ctx.eval::<(), _>(format!("var cs=module.exports; cs.setSeed('{seed}')"))
                .catch(&ctx)
                .map_err(|e| e.to_string())
        })?;
        let mut options = usvg::Options::default();
        options.font_family = "DM Sans".into();
        options
            .fontdb_mut()
            .load_font_data(include_bytes!("../assets/fonts/dm-sans-500.ttf").to_vec());
        options.fontdb_mut().set_sans_serif_family("DM Sans");
        Ok(Self { context, options })
    }
    fn generate(&self, event: EventSpec, count: u32) -> Result<(String, ColorImage), String> {
        let length = if event.id == "333mbf" {
            count.clamp(2, 100)
        } else {
            event.length
        };
        let (moves, mut svg) = self.context.with(|ctx| {
            let f: Function = ctx.eval("cs.getScramble").map_err(|e| e.to_string())?;
            let moves: String = f
                .call((event.generator, length))
                .catch(&ctx)
                .map_err(|e| e.to_string())?;
            let moves = moves
                .lines()
                .map(str::trim)
                .collect::<Vec<_>>()
                .join("\n")
                .trim()
                .to_owned();
            if moves.is_empty() {
                return Err("Empty scramble".to_string());
            }
            let img: Function = ctx.eval("cs.getImage").map_err(|e| e.to_string())?;
            let svg: String = img
                .call((moves.as_str(), event.generator))
                .catch(&ctx)
                .map_err(|e| e.to_string())?;
            Ok((moves, svg))
        })?;
        for (src, dst) in [
            ("#f00", "#ff6458"),
            ("#00f", "#5999ff"),
            ("#0d0", "#59d592"),
            ("#0f0", "#59d592"),
            ("#fa0", "#ff993d"),
            ("#ff0", "#ffdb54"),
            ("#fff", "#fffdf4"),
        ] {
            svg = svg.replace(&format!("fill:{src};"), &format!("fill:{dst};"));
        }
        svg = svg.replace(
            "stroke:#000;",
            "stroke:#191916;stroke-width:2.5;stroke-linejoin:round;",
        );
        Ok((moves, raster(&svg, [1480, 1000], &self.options)?))
    }
}
type Reply = Result<(String, ColorImage), String>;
pub struct Worker {
    send: Sender<(u64, EventSpec, u32)>,
    recv: Receiver<(u64, Reply)>,
    seq: u64,
}
impl Worker {
    pub fn spawn(ctx: egui::Context) -> Self {
        let (send, requests) = channel::<(u64, EventSpec, u32)>();
        let (output, recv) = channel();
        std::thread::Builder::new()
            .name("csTimer".into())
            .stack_size(8 * 1024 * 1024)
            .spawn(move || {
                let mut generator = None;
                loop {
                    // Release infrequently used puzzle tables after five minutes idle.
                    let mut job = match requests.recv_timeout(std::time::Duration::from_secs(300)) {
                        Ok(job) => job,
                        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                            generator = None;
                            continue;
                        }
                    };
                    for newer in requests.try_iter() {
                        job = newer
                    }
                    let (id, event, count) = job;
                    let result = (|| {
                        if generator.is_none() {
                            generator =
                                Some(Generator::new(event.id == "444" || event.id == "444bf")?)
                        }
                        generator.as_ref().unwrap().generate(event, count)
                    })();
                    if result.is_err() {
                        generator = None
                    }
                    if output.send((id, result)).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            })
            .expect("scramble worker");
        Self { send, recv, seq: 0 }
    }
    pub fn request(&mut self, event: EventSpec, count: u32) {
        self.seq += 1;
        let _ = self.send.send((self.seq, event, count));
    }
    pub fn poll(&self) -> Option<Reply> {
        self.recv
            .try_iter()
            .find(|(seq, _)| *seq == self.seq)
            .map(|(_, result)| result)
    }
}

#[test]
fn all_generators() {
    std::thread::Builder::new()
        .stack_size(8 * 1024 * 1024)
        .spawn(|| {
            let g = Generator::new(true).unwrap();
            for e in crate::model::EVENTS {
                let start = std::time::Instant::now();
                let (s, image) = g
                    .generate(e, 3)
                    .unwrap_or_else(|err| panic!("{}: {err}", e.id));
                eprintln!(
                    "{} {:?} {} moves",
                    e.name,
                    start.elapsed(),
                    s.split_whitespace().count()
                );
                assert!(image.pixels.iter().any(|c| c.a() > 0));
                match e.id {
                    "333fm" => assert!(s.starts_with("R' U' F ") && s.ends_with(" R' U' F")),
                    "333mbf" => assert_eq!(s.lines().count(), 3),
                    "555" | "666" | "777" => {
                        assert_eq!(s.split_whitespace().count(), e.length as usize)
                    }
                    _ => assert!(!s.is_empty()),
                }
            }
        })
        .unwrap()
        .join()
        .unwrap()
}
