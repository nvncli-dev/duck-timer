use crate::model::*;
use std::time::Duration;
fn ms(t: u64) -> Duration {
    Duration::from_millis(t)
}

#[test]
fn starts_and_stops() {
    let mut timer = Phase::Idle;
    timer.down(Control::Space, ms(100), false);
    assert!(!timer.ready(ms(399), 300));
    timer.release(Control::Space, ms(399), 300);
    assert_eq!(timer, Phase::Idle);
    timer.down(Control::Pointer, ms(500), false);
    timer.release(Control::Space, ms(800), 300);
    assert!(timer.ready(ms(800), 300));
    timer.release(Control::Pointer, ms(800), 300);
    assert!(timer.running());
    assert_eq!(
        timer.down(Control::Space, ms(13239), false),
        Some((12439, Penalty::Ok))
    );
    assert_eq!(timer, Phase::Idle);
}

#[test]
fn live_display_only_changes_running_time() {
    let mut profile = serde_json::to_value(Data::default()).unwrap();
    profile.as_object_mut().unwrap().remove("solve_display");
    let mut db: Data = serde_json::from_value(profile).unwrap();
    assert_eq!(db.solve_display, SolveDisplay::Full);

    for (mode, expected) in [
        (SolveDisplay::Full, ["0.999", "59.999", "1:00.000"]),
        (SolveDisplay::Seconds, ["0", "59", "1:00"]),
        (SolveDisplay::Hidden, ["...", "...", "..."]),
    ] {
        db.solve_display = mode;
        let saved = serde_json::to_string(&db).unwrap();
        assert_eq!(
            serde_json::from_str::<Data>(&saved).unwrap().solve_display,
            mode
        );
        assert_eq!(Phase::Inspection(ms(0)).display(ms(2000), 3, mode), "13");
        let mut timer = Phase::Running {
            at: ms(500),
            penalty: Penalty::Ok,
        };
        for (elapsed, label) in [999, 59999, 60000].into_iter().zip(expected) {
            assert_eq!(timer.display(ms(500 + elapsed), 3, mode), label);
        }
        let result = timer.down(Control::Space, ms(61734), false);
        assert_eq!(result, Some((61234, Penalty::Ok)));
        assert_eq!(timer.display(ms(61734), 2, mode), "0.00");
    }
}

#[test]
fn inspection() {
    for (delay, penalty) in [
        (14999, Penalty::Ok),
        (15000, Penalty::Plus),
        (16999, Penalty::Plus),
        (17000, Penalty::Dnf),
    ] {
        let mut t = Phase::Idle;
        t.down(Control::Pointer, ms(0), true);
        t.release(Control::Pointer, ms(100), 300);
        assert_eq!(t.display(ms(100), 2, SolveDisplay::Full), "15");
        t.down(Control::Space, ms(1000), true);
        t.cancel_hold();
        assert_eq!(t, Phase::Inspection(ms(100)));
        t.down(Control::Space, ms(delay - 500), true);
        t.release(Control::Space, ms(delay + 100), 300);
        assert_eq!(
            t.down(Control::Space, ms(delay + 1500), true),
            Some((1400, penalty))
        );
    }
    for id in ["333bf", "444bf", "555bf", "333mbf", "333fm"] {
        assert!(!spec(id).inspection());
    }
}

#[test]
fn formatting_and_averages() {
    for t in ["", "0", "-2", "123.0123", "5:60.00", "1:", "1.2.3"] {
        assert_eq!(parse(t), None);
    }
    assert_eq!(parse("1:02.03"), Some(62030));
    assert_eq!(parse("23,6"), Some(23600));
    assert_eq!(time(61239, 2), "1:01.23");
    assert_eq!(time(61239, 3), "1:01.239");
    let mut db = Data::default();
    for i in 1..=6 {
        db.add(
            i * 1000,
            if i > 4 { Penalty::Dnf } else { Penalty::Ok },
            "U2".into(),
        );
    }
    let s = Stats::new(&db);
    assert_eq!(s.metrics, [Some(1000), Some(2500), Some(DNF), None]);
    assert_eq!(s.averages[1], (5, Some(DNF), Some(3000)));
    db.solves.clear();
    for i in 1..=100 {
        db.add(i * 1000, Penalty::Ok, "F".into());
    }
    let s = Stats::new(&db);
    assert_eq!(s.averages[2], (12, Some(94500), Some(6500)));
    assert_eq!(s.averages[3], (50, Some(75500), Some(25500)));
    assert_eq!(s.averages[4], (100, Some(50500), Some(50500)));
}
#[test]
fn session_csv() {
    let mut db = Data::default();
    db.add(145, Penalty::Plus, "B2".into());
    db.event = "333mbf".into();
    db.add(1002, Penalty::Plus, "1) U\n2) B".into());
    assert_eq!(db.indices(), [1]);
    assert!(
        db.csv()
            .ends_with("\"1.002\",\"+2\",\"3.002\",\"1) U\n2) B\"")
    );
    db.active_mut().selected = "test".into();
    assert!(db.indices().is_empty());
}

#[test]
fn deleting_sessions_preserves_other_events_and_keeps_a_selection() {
    let mut db = Data::default();
    db.add(1000, Penalty::Ok, "R".into());
    db.event = "222".into();
    db.add(2000, Penalty::Ok, "U".into());
    db.active_mut().sessions.push(Session {
        id: "second".into(),
        name: "Other".into(),
    });
    db.active_mut().selected = "second".into();
    db.add(3000, Penalty::Ok, "B".into());
    db.delete_session(0);
    assert_eq!(db.active().selected, "second");
    assert_eq!(db.solves.len(), 2);
    assert_eq!(db.solves[1].ms, 3000);
    db.active_mut().sessions.push(Session {
        id: "third".into(),
        name: "Third".into(),
    });
    db.delete_session(0);
    assert_eq!(db.active().selected, "third");
    db.delete_session(0);
    assert_eq!(db.active().sessions.len(), 1);
    assert_eq!(db.active().selected, db.active().sessions[0].id);
    assert!(db.indices().is_empty());
    db.event = "333".into();
    assert_eq!(db.indices(), [0]);
}

#[test]
fn keyboard_times() {
    for (input, expected) in [
        ("1", 10),
        ("12", 120),
        ("1234", 12340),
        ("10234", 62340),
        ("12.345", 12345),
        ("1:02.34", 62340),
        ("12,3", 12300),
    ] {
        assert_eq!(parse(&typed_display(input)), Some(expected));
    }
    for input in ["", "0", "16000", "12..3", "123456789"] {
        assert_eq!(parse(&typed_display(input)), None);
    }
    assert_eq!(parse("1234"), Some(1234000));
}

#[test]
fn old_profiles_keep_space_timing() {
    let mut profile = serde_json::to_value(Data::default()).unwrap();
    profile.as_object_mut().unwrap().remove("type_time");
    assert!(!serde_json::from_value::<Data>(profile).unwrap().type_time);
}
