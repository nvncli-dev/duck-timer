use chrono::{DateTime, Local, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::time::Duration;

#[derive(Clone, Copy)]
pub struct EventSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub generator: &'static str,
    pub length: u32,
}
impl EventSpec {
    pub fn inspection(self) -> bool {
        !self.id.ends_with("bf") && self.id != "333fm"
    }
}
const fn event(
    id: &'static str,
    name: &'static str,
    generator: &'static str,
    length: u32,
) -> EventSpec {
    EventSpec {
        id,
        name,
        generator,
        length,
    }
}
pub const EVENTS: [EventSpec; 18] = [
    event("333", "3×3 Cube", "333", 0),
    event("222", "2×2 Cube", "222so", 0),
    event("444", "4×4 Cube", "444wca", 40),
    event("555", "5×5 Cube", "555wca", 60),
    event("666", "6×6 Cube", "666wca", 80),
    event("777", "7×7 Cube", "777wca", 100),
    event("333oh", "3×3 One-Handed", "333oh", 0),
    event("333bf", "3×3 Blindfolded", "333ni", 0),
    event("333fm", "3×3 Fewest Moves", "333fm", 0),
    event("clock", "Clock", "clkwca", 0),
    event("minx", "Megaminx", "mgmp", 70),
    event("pyram", "Pyraminx", "pyrso", 10),
    event("skewb", "Skewb", "skbso", 0),
    event("sq1", "Square-1", "sqrs", 0),
    event("444bf", "4×4 Blindfolded", "444bld", 40),
    event("555bf", "5×5 Blindfolded", "555bld", 60),
    event("333mbf", "3×3 Multi-Blind", "r3ni", 5),
    event("fto", "FTO", "ftoso", 0),
];
pub fn spec(id: &str) -> EventSpec {
    EVENTS.into_iter().find(|e| e.id == id).unwrap_or(EVENTS[0])
}

pub type Ms = u64;
pub const DNF: Ms = Ms::MAX;
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Penalty {
    #[serde(rename = "")]
    Ok,
    #[serde(rename = "+2")]
    Plus,
    #[serde(rename = "DNF")]
    Dnf,
}
impl Penalty {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::Plus => "+2",
            Self::Dnf => "DNF",
        }
    }
    fn at(d: Duration) -> Self {
        match d.as_millis() {
            0..15000 => Self::Ok,
            15000..17000 => Self::Plus,
            _ => Self::Dnf,
        }
    }
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Session {
    pub id: String,
    pub name: String,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Solve {
    pub id: String,
    pub date: i64,
    pub session: String,
    pub event: String,
    pub ms: Ms,
    pub penalty: Penalty,
    pub scramble: String,
}
impl Solve {
    pub fn value(&self) -> Ms {
        match self.penalty {
            Penalty::Ok => self.ms,
            Penalty::Plus => self.ms.saturating_add(2000),
            Penalty::Dnf => DNF,
        }
    }
    pub fn date(&self) -> DateTime<Utc> {
        DateTime::from_timestamp_millis(self.date).unwrap_or_default()
    }
    pub fn local_date(&self) -> String {
        self.date()
            .with_timezone(&Local)
            .format("%Y-%m-%d  %H:%M:%S")
            .to_string()
    }
}
pub fn id() -> String {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).expect("system randomness");
    format!("{:032x}", u128::from_le_bytes(bytes))
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SolveDisplay {
    #[default]
    Full,
    Seconds,
    Hidden,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SessionList {
    pub selected: String,
    pub sessions: Vec<Session>,
}

impl Default for SessionList {
    fn default() -> Self {
        Self {
            selected: "main".into(),
            sessions: vec![Session {
                id: "main".into(),
                name: "Session 1".into(),
            }],
        }
    }
}

impl SessionList {
    pub fn current(&self) -> &Session {
        self.sessions
            .iter()
            .find(|s| s.id == self.selected)
            .unwrap()
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Data {
    pub event: String,
    pub by_event: BTreeMap<String, SessionList>,
    pub solves: Vec<Solve>,
    pub theme: String,
    #[serde(default)]
    pub accent: Option<[u8; 3]>,
    pub digits: usize,
    #[serde(default)]
    pub solve_display: SolveDisplay,
    #[serde(default)]
    pub type_time: bool,
    pub hold: u64,
    pub inspection: bool,
    pub count: u32,
    pub focus: bool,
    pub preview: bool,
}
impl Default for Data {
    fn default() -> Self {
        Data {
            event: "333".into(),
            by_event: EVENTS
                .iter()
                .map(|e| (e.id.to_owned(), SessionList::default()))
                .collect(),
            solves: vec![],
            theme: "dark".into(),
            accent: None,
            digits: 2,
            solve_display: SolveDisplay::default(),
            type_time: false,
            hold: 300,
            inspection: false,
            count: 5,
            focus: true,
            preview: true,
        }
    }
}
impl Data {
    pub fn active(&self) -> &SessionList {
        &self.by_event[&self.event]
    }
    pub fn active_mut(&mut self) -> &mut SessionList {
        self.by_event.get_mut(&self.event).unwrap()
    }
    pub fn is_selected(&self, solve: &Solve) -> bool {
        self.by_event
            .get(&solve.event)
            .is_some_and(|list| list.selected == solve.session)
    }
    pub fn delete_session(&mut self, index: usize) {
        let list = self.active_mut();
        let deleted = list.sessions.remove(index);
        if list.sessions.is_empty() {
            *list = SessionList::default();
        } else if list.selected == deleted.id {
            list.selected = list.sessions[index.min(list.sessions.len() - 1)].id.clone();
        }
        self.solves
            .retain(|s| s.event != self.event || s.session != deleted.id);
    }

    pub fn split_sessions(&mut self, sessions: Vec<Session>, selected: &str) {
        let used: HashSet<_> = self
            .solves
            .iter()
            .map(|s| (s.event.as_str(), s.session.as_str()))
            .collect();
        let nonempty: HashSet<_> = self.solves.iter().map(|s| s.session.as_str()).collect();
        for event in EVENTS {
            let local: Vec<_> = sessions
                .iter()
                .filter(|s| {
                    used.contains(&(event.id, s.id.as_str()))
                        || (event.id == self.event && !nonempty.contains(s.id.as_str()))
                })
                .cloned()
                .collect();
            let list = if local.is_empty() {
                SessionList::default()
            } else {
                let current = local.iter().find(|s| s.id == selected).unwrap_or(&local[0]);
                SessionList {
                    selected: current.id.clone(),
                    sessions: local,
                }
            };
            self.by_event.insert(event.id.into(), list);
        }
    }
    pub fn event(&self) -> EventSpec {
        spec(&self.event)
    }
    pub fn inspection(&self) -> bool {
        self.inspection && self.event().inspection()
    }
    pub fn indices(&self) -> Vec<usize> {
        self.solves
            .iter()
            .enumerate()
            .filter(|(_, s)| s.event == self.event && s.session == self.active().selected)
            .map(|(i, _)| i)
            .collect()
    }
    pub fn add(&mut self, ms: Ms, penalty: Penalty, scramble: String) {
        self.solves.push(Solve {
            id: id(),
            date: Utc::now().timestamp_millis(),
            session: self.active().selected.clone(),
            event: self.event.clone(),
            ms,
            penalty,
            scramble,
        })
    }
    pub fn csv(&self) -> String {
        let mut lines = vec![
            r#""Attempt","Date","Event","Raw seconds","Penalty","Result","Scramble""#.to_string(),
        ];
        for (i, index) in self.indices().iter().enumerate() {
            let s = &self.solves[*index];
            let row = [
                (i + 1).to_string(),
                s.date().to_rfc3339_opts(SecondsFormat::Millis, true),
                spec(&s.event).name.into(),
                format!("{}.{:03}", s.ms / 1000, s.ms % 1000),
                if s.penalty == Penalty::Ok {
                    String::new()
                } else {
                    s.penalty.label().into()
                },
                time(s.value(), 3),
                s.scramble.clone(),
            ];
            lines.push(
                row.map(|f| format!("\"{}\"", f.replace('"', "\"\"")))
                    .join(","),
            );
        }
        lines.join("\r\n")
    }
}
pub fn time(ms: Ms, digits: usize) -> String {
    if ms == DNF {
        return "DNF".into();
    }
    let sec = ms / 1000;
    let whole = if sec >= 60 {
        format!("{}:{:02}", sec / 60, sec % 60)
    } else {
        sec.to_string()
    };
    if digits == 0 {
        return whole;
    }
    let frac = format!("{:03}", ms % 1000);
    format!("{}.{}", whole, &frac[..digits])
}
pub fn opt(ms: Option<Ms>, digits: usize) -> String {
    ms.map_or_else(|| "—".into(), |v| time(v, digits))
}
// Bare digits use M:SS.hh. Keep explicit separators for precise entries.
pub fn typed_display(input: &str) -> String {
    if input.is_empty() || input.len() > 8 || !input.bytes().all(|b| b.is_ascii_digit()) {
        return input.to_owned();
    }
    let digits = format!("{input:0>3}");
    let (main, fraction) = digits.split_at(digits.len() - 2);
    if main.len() > 2 {
        let (minutes, seconds) = main.split_at(main.len() - 2);
        format!("{minutes}:{seconds}.{fraction}")
    } else {
        format!("{main}.{fraction}")
    }
}

pub fn parse(input: &str) -> Option<Ms> {
    fn num(s: &str, limit: usize) -> Option<Ms> {
        if s.len() > limit || !s.bytes().all(|c| c.is_ascii_digit()) {
            None
        } else {
            s.parse().ok()
        }
    }
    let input = input.trim();
    let (main, ms) = if let Some((main, f)) = input.split_once(['.', ',']) {
        (main, num(f, 3)? * 10u64.pow(3 - f.len() as u32))
    } else {
        (input, 0)
    };
    let secs = if let Some((m, s)) = main.split_once(':') {
        let secs = num(s, 2)?;
        if secs > 59 {
            return None;
        }
        num(m, 4)? * 60 + secs
    } else {
        num(main, 6)?
    };
    let raw = secs * 1000 + ms;
    (raw > 0).then_some(raw)
}
fn mean(values: &[Ms]) -> Option<Ms> {
    if values.is_empty() {
        return None;
    }
    if values.contains(&DNF) {
        return Some(DNF);
    }
    let n = values.len() as u128;
    Some(((values.iter().map(|&v| v as u128).sum::<u128>() + n / 2) / n) as Ms)
}
fn avg(window: &[Ms]) -> Ms {
    let mut sorted = window.to_vec();
    sorted.sort_unstable();
    let n = sorted.len();
    let cut = if n < 5 { 0 } else { n.div_ceil(20) };
    mean(&sorted[cut..n - cut]).unwrap()
}
#[derive(Default)]
pub struct Stats {
    pub rows: Vec<usize>,
    pub values: Vec<Ms>,
    pub metrics: [Option<Ms>; 4],
    pub dnfs: usize,
    pub averages: Vec<(usize, Option<Ms>, Option<Ms>)>,
}
impl Stats {
    pub fn new(db: &Data) -> Self {
        let rows = db.indices();
        let values: Vec<_> = rows.iter().map(|&i| db.solves[i].value()).collect();
        let valid: Vec<_> = values.iter().copied().filter(|&v| v != DNF).collect();
        let dnfs = values.len() - valid.len();
        let averages: Vec<_> = [3, 5, 12, 50, 100]
            .into_iter()
            .map(|n| {
                let now = values.windows(n).next_back().map(avg);
                (n, now, values.windows(n).map(avg).min())
            })
            .collect();
        let metrics = [
            valid.iter().min().copied(),
            mean(&valid),
            averages[1].1,
            averages[2].1,
        ];
        Self {
            rows,
            values,
            metrics,
            dnfs,
            averages,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Control {
    Space,
    Pointer,
}
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    #[default]
    Idle,
    Prepare(Control),
    Inspection(Duration),
    Holding {
        control: Control,
        at: Duration,
        inspection: Option<Duration>,
    },
    Running {
        at: Duration,
        penalty: Penalty,
    },
}
impl Phase {
    pub fn active(self) -> bool {
        self != Self::Idle
    }
    pub fn running(self) -> bool {
        matches!(self, Self::Running { .. })
    }
    pub fn down(
        &mut self,
        control: Control,
        now: Duration,
        inspect: bool,
    ) -> Option<(Ms, Penalty)> {
        *self = match *self {
            Self::Idle if inspect => Self::Prepare(control),
            Self::Idle => Self::Holding {
                control,
                at: now,
                inspection: None,
            },
            Self::Inspection(t) => Self::Holding {
                control,
                at: now,
                inspection: Some(t),
            },
            Self::Running { at, penalty } => {
                *self = Self::Idle;
                return Some(((now - at).as_millis() as Ms, penalty));
            }
            _ => return None,
        };
        None
    }
    pub fn cancel_hold(&mut self) {
        *self = match *self {
            Self::Prepare(_) => Self::Idle,
            Self::Holding { inspection, .. } => inspection.map_or(Self::Idle, Self::Inspection),
            phase => phase,
        }
    }
    pub fn ready(self, now: Duration, hold: u64) -> bool {
        matches!(self,Self::Holding{at,..} if now-at>=Duration::from_millis(hold))
    }
    pub fn release(&mut self, input: Control, now: Duration, hold: u64) {
        match *self {
            Self::Prepare(c) if c == input => *self = Self::Inspection(now),
            Self::Holding {
                control,
                inspection,
                ..
            } if input == control => {
                if self.ready(now, hold) {
                    *self = Self::Running {
                        at: now,
                        penalty: inspection.map_or(Penalty::Ok, |i| Penalty::at(now - i)),
                    }
                } else {
                    self.cancel_hold()
                }
            }
            _ => {}
        }
    }
    pub fn display(self, now: Duration, digits: usize, mode: SolveDisplay) -> String {
        match self {
            Self::Running { at, .. } => {
                let elapsed = (now - at).as_millis() as Ms;
                match mode {
                    SolveDisplay::Full => time(elapsed, digits),
                    SolveDisplay::Seconds => time(elapsed, 0),
                    SolveDisplay::Hidden => "...".into(),
                }
            }
            Self::Inspection(t)
            | Self::Holding {
                inspection: Some(t),
                ..
            } => {
                let d = now - t;
                match Penalty::at(d) {
                    Penalty::Ok => (15 - d.as_secs()).to_string(),
                    p => p.label().into(),
                }
            }
            _ => time(0, digits),
        }
    }
}
