use crate::model::*;
use chrono::{DateTime, Local, NaiveDateTime, Utc};
use std::collections::HashMap;
use std::path::Path;

pub struct Import {
    pub solves: Vec<Solve>,
    pub duplicates: usize,
}

fn timestamp(value: &str) -> Option<i64> {
    if let Ok(date) = DateTime::parse_from_rfc3339(value) {
        return Some(date.timestamp_millis());
    }
    let local = NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S%.f").ok()?;
    Some(
        local
            .and_local_timezone(Local)
            .earliest()?
            .timestamp_millis(),
    )
}

fn result(raw: &str, penalty: &str, is_raw: bool) -> Option<(Ms, Penalty)> {
    let penalty = match penalty.to_ascii_uppercase().as_str() {
        "" | "OK" | "0" => Penalty::Ok,
        "+2" | "2" => Penalty::Plus,
        "DNF" => Penalty::Dnf,
        _ => return None,
    };
    if !is_raw && penalty == Penalty::Ok {
        if let Some(inner) = raw.strip_prefix("DNF(").and_then(|v| v.strip_suffix(')')) {
            return Some((parse(inner)?, Penalty::Dnf));
        }
        if let Some(total) = raw.strip_suffix('+') {
            let ms = parse(total)?.checked_sub(2000)?;
            return (ms > 0).then_some((ms, Penalty::Plus));
        }
    }
    // A start and stop within the same millisecond can appear in a Duck Timer export.
    let ms = if is_raw && raw == "0.000" {
        0
    } else {
        parse(raw)?
    };
    Some((ms, penalty))
}

pub fn read(path: &Path, db: &Data) -> Result<Import, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("Could not read CSV: {e}"))?;
    parse_csv(&text, db)
}

fn parse_csv(text: &str, db: &Data) -> Result<Import, String> {
    let text = text.trim_start_matches('\u{feff}');
    let header = text.lines().next().unwrap_or_default();
    let delimiter = if header.contains(';') { b';' } else { b',' };
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .from_reader(text.as_bytes());
    let headers = reader.headers().map_err(|e| e.to_string())?.clone();
    let column = |name: &str| {
        headers
            .iter()
            .position(|v| v.trim().eq_ignore_ascii_case(name))
    };
    let raw = column("Raw seconds");
    let time_col = raw
        .or_else(|| column("Time"))
        .ok_or("Expected a Raw seconds or Time column.")?;
    let date = column("Date");
    let event = column("Event");
    let penalty = column("Penalty");
    let scramble = column("Scramble");
    let mut existing = HashMap::new();
    for s in db.solves.iter().filter(|s| db.is_selected(s)) {
        let key = (s.date, s.event.clone(), s.ms, s.penalty, s.scramble.clone());
        *existing.entry(key).or_insert(0usize) += 1;
    }
    let mut import = Import {
        solves: vec![],
        duplicates: 0,
    };
    let now = Utc::now().timestamp_millis();
    for (index, record) in reader.records().enumerate() {
        let row = index + 2;
        let record = record.map_err(|e| format!("Row {row}: {e}"))?;
        let get = |col: Option<usize>| col.map_or("", |i| &record[i]);
        let name = get(event).trim();
        let event_id = if name.is_empty() {
            db.event.as_str()
        } else {
            EVENTS
                .iter()
                .find(|e| e.name.eq_ignore_ascii_case(name) || e.id.eq_ignore_ascii_case(name))
                .ok_or_else(|| format!("Row {row}: unknown event."))?
                .id
        };
        let (ms, penalty) = result(record[time_col].trim(), get(penalty).trim(), raw.is_some())
            .ok_or_else(|| format!("Row {row}: invalid time or penalty."))?;
        let moves = get(scramble);
        let date = match get(date).trim() {
            "" => now,
            value => {
                let stamp = timestamp(value).ok_or_else(|| format!("Row {row}: invalid date."))?;
                if let Some(count) =
                    existing.get_mut(&(stamp, event_id.to_owned(), ms, penalty, moves.to_owned()))
                {
                    if *count > 0 {
                        *count -= 1;
                        import.duplicates += 1;
                        continue;
                    }
                }
                stamp
            }
        };
        import.solves.push(Solve {
            id: id(),
            date,
            session: db.by_event[event_id].selected.clone(),
            event: event_id.into(),
            ms,
            penalty,
            scramble: moves.into(),
        });
    }
    if import.solves.is_empty() && import.duplicates == 0 {
        return Err("The CSV contains no solves.".into());
    }
    Ok(import)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_and_reimport() {
        let mut db = Data::default();
        for p in [Penalty::Ok, Penalty::Plus, Penalty::Dnf] {
            db.add(62345, p, "U, R \"B\"\nD".into());
        }
        db.add(0, Penalty::Ok, "U".into());
        let csv = db.csv();
        let mut target = Data::default();
        let import = parse_csv(&csv, &target).unwrap();
        target.solves = import.solves;
        assert_eq!(target.csv(), csv);
        let again = parse_csv(&csv, &target).unwrap();
        assert_eq!(again.duplicates, 4);
        assert!(again.solves.is_empty());
        target.active_mut().selected = "other".into();
        assert_eq!(parse_csv(&csv, &target).unwrap().solves.len(), 4);
    }
    #[test]
    fn time_columns_and_errors() {
        let db = Data::default();
        let import = parse_csv(
            "\u{feff}No.;Time;Scramble;Date\n1;14,25+;R;2025-02-01 10:11:12\n2;DNF(8.42);U;",
            &db,
        )
        .unwrap();
        assert_eq!(import.solves[0].ms, 12250);
        assert_eq!(import.solves[0].penalty, Penalty::Plus);
        assert_eq!(import.solves[1].penalty, Penalty::Dnf);
        for bad in [
            "Time\n9\ninvalid",
            "Time,Event\n12,unknown",
            "Time,Date\n10,yesterday",
            "Time\n",
            "Result\n12",
            "Time,Penalty\n8,+3",
        ] {
            assert!(parse_csv(bad, &db).is_err());
        }
    }
}

#[test]
fn mixed_csv_uses_each_events_selection() {
    let mut db = Data::default();
    db.event = "222".into();
    db.active_mut().sessions.push(Session {
        id: "two".into(),
        name: "Sprint".into(),
    });
    db.active_mut().selected = "two".into();
    db.event = "333".into();
    let text = "Time,Event,Date\n12,333,2026-01-01T10:00:00Z\n4,222,2026-01-01T11:00:00Z";
    let batch = parse_csv(text, &db).unwrap();
    assert_eq!(batch.solves[0].session, "main");
    assert_eq!(batch.solves[1].session, "two");
    db.solves = batch.solves;
    assert_eq!(parse_csv(text, &db).unwrap().duplicates, 2);
}
