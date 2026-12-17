use crate::model::*;
use fs2::FileExt;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

pub fn root() -> PathBuf {
    std::env::var_os("DUCK_TIMER_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            dirs::config_dir()
                .expect("user configuration directory")
                .join("Duck Timer")
        })
}
pub struct Store {
    root: PathBuf,
    _lock: File,
}

fn valid(db: Data) -> io::Result<Data> {
    if !db.sessions.iter().any(|s| s.id == db.session)
        || !(2..=3).contains(&db.digits)
        || !(2..=100).contains(&db.count)
        || !EVENTS.iter().any(|e| e.id == db.event)
    {
        return Err(io::Error::other("Invalid saved Duck Timer settings"));
    }
    Ok(db)
}

// Chromium's local storage encodes strings as Latin-1 (1) or UTF-16LE (0).
fn decode(raw: &[u8]) -> io::Result<Data> {
    let json = match raw.split_first() {
        Some((&1, data)) => data.iter().map(|&b| char::from(b)).collect(),
        Some((&0, data)) if data.len() % 2 == 0 => {
            let units = data
                .chunks_exact(2)
                .map(|p| u16::from_le_bytes([p[0], p[1]]))
                .collect::<Vec<_>>();
            String::from_utf16(&units).map_err(io::Error::other)?
        }
        _ => return Err(io::Error::other("Unknown local storage encoding")),
    };
    valid(serde_json::from_str(&json)?)
}
const LEGACY_KEY: &[u8] = b"_file://\x00\x01duck-timer.v1";
fn import(path: &Path) -> io::Result<Option<Data>> {
    if !path.is_dir() {
        return Ok(None);
    }
    // A LevelDB reader can write a log or rotate manifests even on open.
    // Always use a disposable snapshot and never touch the original files.
    let snapshot = tempfile::tempdir()?;
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        if entry.file_type()?.is_file() && entry.file_name() != "LOCK" {
            fs::copy(entry.path(), snapshot.path().join(entry.file_name()))?;
        }
    }
    let opts = rusty_leveldb::Options {
        create_if_missing: false,
        ..Default::default()
    };
    let mut db = rusty_leveldb::DB::open(snapshot.path(), opts).map_err(io::Error::other)?;
    db.get(LEGACY_KEY).map(|v| decode(&v)).transpose()
}
impl Store {
    pub fn open(root: PathBuf) -> io::Result<Option<Self>> {
        fs::create_dir_all(&root)?;
        let lock = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(root.join("native.lock"))?;
        if let Err(e) = FileExt::try_lock_exclusive(&lock) {
            if e.kind() == io::ErrorKind::WouldBlock
                || e.raw_os_error() == fs2::lock_contended_error().raw_os_error()
            {
                fs::write(root.join("activate"), "")?;
                return Ok(None);
            }
            return Err(e);
        }
        Ok(Some(Self { root, _lock: lock }))
    }
    pub fn activate(&self) -> bool {
        fs::remove_file(self.root.join("activate")).is_ok()
    }
    pub fn load(&self) -> io::Result<(Data, bool)> {
        let path = self.root.join("native-v2.json");
        if path.try_exists()? {
            return Ok((valid(serde_json::from_reader(File::open(path)?)?)?, false));
        }
        let previous = import(&self.root.join("Local Storage/leveldb"))?;
        let imported = previous.is_some();
        let data = previous.unwrap_or_default();
        self.save(&data)?;
        Ok((data, imported))
    }
    pub fn save(&self, db: &Data) -> io::Result<()> {
        let mut f = NamedTempFile::new_in(&self.root)?;
        f.write_all(&serde_json::to_vec(db)?)?;
        f.as_file().sync_all()?;
        f.persist(self.root.join("native-v2.json"))?;
        Ok(())
    }
}
pub fn export(db: &Data) -> io::Result<PathBuf> {
    let dir = if std::env::var_os("DUCK_TIMER_HOME").is_some() {
        root().join("Downloads")
    } else {
        dirs::download_dir().unwrap_or_else(|| root().join("Exports"))
    };
    fs::create_dir_all(&dir)?;
    let mut tmp = NamedTempFile::new_in(&dir)?;
    tmp.write_all(db.csv().as_bytes())?;
    for number in 0..10000 {
        let suffix = if number == 0 {
            String::new()
        } else {
            format!(" ({number})")
        };
        let path = dir.join(format!("duck-timer-{}{suffix}.csv", db.event));
        match tmp.persist_noclobber(&path) {
            Ok(_) => return Ok(path),
            Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => tmp = e.file,
            Err(e) => return Err(e.error),
        }
    }
    Err(io::Error::other("Too many existing exports"))
}

#[test]
fn import_unicode_and_persist() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("Local Storage/leveldb");
    fs::create_dir_all(&dir).unwrap();
    let mut db = Data::default();
    db.sessions[0].name = "Łódź 🦆".into();
    db.add(12345, Penalty::Plus, "B2 U2".into());
    let json = serde_json::to_string(&db).unwrap();
    let data: Vec<_> = std::iter::once(0)
        .chain(json.encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    {
        let mut old = rusty_leveldb::DB::open(&dir, Default::default()).unwrap();
        old.put(LEGACY_KEY, &data).unwrap();
        old.flush().unwrap();
    }
    let store = Store::open(temp.path().to_owned()).unwrap().unwrap();
    let (mut d, imported) = store.load().unwrap();
    assert!(imported);
    assert_eq!(d.sessions[0].name, "Łódź 🦆");
    assert_eq!(d.solves[0].value(), 14345);
    d.solves.clear();
    store.save(&d).unwrap();
    assert!(store.load().unwrap().0.solves.is_empty());
    assert_eq!(import(&dir).unwrap().unwrap().solves.len(), 1);
    assert!(Store::open(temp.path().to_owned()).unwrap().is_none());
    assert!(store.activate());
}
