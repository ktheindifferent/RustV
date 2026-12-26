// SPDX-License-Identifier: GPL-3.0-only
//! Exercise the real desktop and browser schema without starting an engine.
use rustv_modules::json::{read_message, write_message};

#[allow(dead_code)]
#[path = "../../../native/replay_format.rs"]
mod replay;

use replay::{Step, Tape};

pub fn check() {
    for source in [
        r#"{"a":true,"b":[null,18446744073709551615,-9223372036854775808,3.75,"雪\n😀"]}"#,
        r#"[{},[],false,0,1e24,1e-27,-0.0]"#,
    ] {
        let previous: serde_json::Value = serde_json::from_str(source).unwrap();
        let current: rustv_modules::json::Value = read_message(source.as_bytes()).unwrap();
        assert_eq!(format!("{current:?}"), format!("{previous:?}"));
        assert_eq!(format!("{current:#?}"), format!("{previous:#?}"));
        assert_eq!(serde_json::Value::from(current), previous);
        assert_eq!(serde_json::Value::from(rustv_modules::json::Value::from(previous.clone())), previous);
    }

    let mut encoded = Vec::new();
    let sample = r#"{"version":1,"width":10,"height":5,"frames":[{},{"ticks":2,"text":"é 🌿\n\u0000","dt":0.016,"pressed":["F6"],"contacts":[{"id":1,"kind":"pen","x":1.25,"y":-0.5,"pressure":0.3,"tiltY":12}],"pad":{"axes":[0.5,-1,1,0,0,0.125]}}]}"#;
    let (tape, ticks) = Tape::read(sample.as_bytes(), 10, 5).unwrap();
    assert_eq!(ticks, 3);
    let previous: Tape = serde_json::from_str(sample).unwrap();
    write_message(&mut encoded, &tape).unwrap();
    assert_eq!(encoded, serde_json::to_vec(&previous).unwrap());
    let restored: Tape = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(restored.frames[1].text, "é 🌿\n\0");
    assert_eq!(restored.frames[1].contacts[0].tilt_y, 12.);
    for record in [
        r#"{"version":1,"version":1,"frames":[{}]}"#,
        r#"{"version":1,"frames":[{"x":1,"x":2}]}"#,
        r#"{"version":1,"frames":[{"text":"\uD800"}]}"#,
        r#"{"version":1,"frames":[{"pad":{"axes":[true]}}]}"#,
        r#"{"version":1,"frames":[{"buttons":[]}]}"#,
        r#"{"version":1,"frames":[{"contacts":[{"kind":"pencil"}]}]}"#,
        r#"{"version":1,"frames":[{}]} null"#,
    ] {
        assert!(serde_json::from_str::<Tape>(record).is_err());
        assert!(Tape::read(record.as_bytes(), 10, 5).is_err(), "{record}");
    }
    assert!(Tape::read(&[b' '; replay::BYTE_LIMIT+1], 10, 5).is_err());
    assert!(Tape::read(sample.as_bytes(), 5, 5).is_err());
    let row = br#"{"version":1,"frames":[{"ticks":0}]}"#;
    assert!(Tape::read(row, 10, 5).err().unwrap().contains("ticks must be positive"));
    // A malformed number must retain its path through both arrays.
    let row = br#"{"version":1,"frames":[{},{"pad":{"axes":[0,"wrong"]}}]}"#;
    let why = Tape::read(row, 10, 5).err().unwrap();
    assert!(why.contains("$.frames[1].pad.axes[1]"), "{why}");

    let mut seed = 42107_u32;
    for _ in 0..4096 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = f32::from_bits(seed);
        if !x.is_finite() || x == 0. { continue; }
        let value = Step { x, ..Step::default() };
        encoded.clear();
        write_message(&mut encoded, &value).unwrap();
        let native: Step = serde_json::from_slice(&encoded).unwrap();
        let parsed: Step = read_message(&serde_json::to_vec(&value).unwrap()).unwrap();
        assert_eq!(native.x.to_bits(), seed);
        assert_eq!(parsed.x.to_bits(), seed);
    }
}
