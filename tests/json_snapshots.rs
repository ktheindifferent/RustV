// SPDX-License-Identifier: GPL-3.0-only
//! Independent uncompressed Zstandard frames put token boundaries at
//! controlled offsets, without depending on either snapshot writer.
use rustv_modules::json::rv_read_zstd as read;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::{collections::BTreeMap, fs, path::PathBuf};

#[derive(Deserialize, Serialize, Debug, PartialEq)]
enum Label {
    Unit,
    Number(i64),
    Pair(bool, String),
    Named { id: u64 },
}

#[derive(Deserialize, Serialize, Debug)]
struct Sample {
    title: String,
    labels: Vec<Label>,
    tags: BTreeMap<i64, Option<bool>>,
    small: f32,
    large: f64,
    raw: Box<RawValue>,
}

fn frame(data: &[u8]) -> Vec<u8> {
    let mut out = b"\x28\xb5\x2f\xfd\xa0".to_vec();
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    let mut left = data.len();
    for block in data.chunks(131072) {
        left -= block.len();
        let header = (block.len() as u32) << 3 | u32::from(left == 0);
        out.extend_from_slice(&header.to_le_bytes()[..3]);
        out.extend_from_slice(block);
    }
    out
}

fn place(prefix: &mut String, part: &str, before: usize) {
    let pad = (65536 - (prefix.len() + before) % 65536) % 65536;
    prefix.push_str(&" ".repeat(pad));
    prefix.push_str(part);
}

async fn readers(file: PathBuf) {
    // Rust hosts can request integers wider than RustV's built-in JSON
    // numbers. Preserve all their digits, including numeric object keys.
    let wide = BTreeMap::from([(i128::MIN, u128::MAX), (i128::MAX, 1)]);
    let wide_doc =
        " ".repeat(65530) + &serde_json::to_string(&(i128::MIN, u128::MAX, &wide)).unwrap();
    fs::write(&file, frame(wide_doc.as_bytes())).unwrap();
    let limits = read::<(i128, u128, BTreeMap<i128, u128>)>(file.clone(), 70000, 70000)
        .await
        .unwrap();
    assert_eq!(limits, (i128::MIN, u128::MAX, wide));

    let mut doc = String::from("{");
    place(&mut doc, r#""ti\u0074le""#, 5);
    place(&mut doc, ":", 1);
    let long = "é\n\"🦀\\".repeat(30000);
    place(&mut doc, &serde_json::to_string(&long).unwrap(), 2);
    place(&mut doc, r#","labels":["Unit",{"Number":-42},"#, 1);
    place(&mut doc, r#"{"Pair":[true,"\uD83C\uDF75"]},"#, 3);
    place(
        &mut doc,
        r#"{"Named":{"id":18446744073709551615}}],"tags":{"-2":null,"0":true},"#,
        6,
    );
    place(&mut doc, r#""small":-1.003e-19,"large":1.2e+77,"#, 16);
    place(&mut doc, r#""unused":[{"big":1e999,"x":"a\"b"},"#, 17);
    // The visitor never requests this deeply nested field.
    doc.push_str(&"[".repeat(4000));
    doc.push_str(&" ]".repeat(4000));
    doc.push_str(r#"],"raw":"#);
    let raw = format!(
        r#"{{ "number": 1.000E+05, "extra": [{} -0, true] }}"#,
        "\n".repeat(140000)
    );
    doc.push_str(&raw);
    doc.push('}');
    doc.push_str(&" ".repeat(70000));
    let size = doc.len() as u64;
    let data = frame(doc.as_bytes());
    let cap = data.len() as u64;
    fs::write(&file, &data).unwrap();
    let item = read::<Sample>(file.clone(), cap, size).await.unwrap();
    assert_eq!(item.title, long);
    assert_eq!(
        item.labels,
        [
            Label::Unit,
            Label::Number(-42),
            Label::Pair(true, "🍵".into()),
            Label::Named { id: u64::MAX }
        ]
    );
    assert_eq!(item.tags, BTreeMap::from([(-2, None), (0, Some(true))]));
    assert_eq!(item.small, -1.003e-19_f32);
    assert_eq!(item.large, 1.2e77);
    assert_eq!(item.raw.get(), raw);
    assert!(read::<Sample>(file.clone(), cap - 1, size).await.is_err());
    assert!(read::<Sample>(file.clone(), cap, size - 1).await.is_err());
    fs::write(&file, &data[..data.len() - 1]).unwrap();
    assert!(read::<Sample>(file.clone(), cap, size).await.is_err());

    let mut trailing = data;
    trailing.extend(frame(b"false"));
    fs::write(&file, trailing).unwrap();
    assert!(read::<Sample>(file.clone(), cap + 100, size + 100)
        .await
        .is_err());
    for suffix in [
        "]",
        "false,]",
        "null",
        "{} false]",
        r#""unterminated\"#,
        "1.2e-]",
    ] {
        let input = "[true,\n".to_owned() + &" ".repeat(131072) + suffix;
        fs::write(&file, frame(input.as_bytes())).unwrap();
        let issue = read::<Vec<serde_json::Value>>(file.clone(), 150000, 150000)
            .await
            .unwrap_err();
        assert!(issue.contains("line 2 column 1310"), "{issue}");
    }
    let duplicate = r#"{"title":"first","#.to_owned() + &" ".repeat(65536) + r#""title":null}"#;
    fs::write(&file, frame(duplicate.as_bytes())).unwrap();
    let issue = read::<Sample>(file, 70000, 70000).await.unwrap_err();
    assert!(issue.contains("duplicate field"), "{issue}");
}

fn main() {
    rustv_std::block_on(readers("record.zst".into()));
}
