//! Rows of the layout writer: the round trip, the same bytes for the same value, the order, the bound.
//!
//! Pattern: Table of cases – each row names one rule of the writer and proves it on a small text.

use super::*;

const SAMPLE: &str = r#"[layout]
format = 3
name = "fs-contacts-layout"
program = "contacts"
version = "0.0.1"
host = "fs-engine-blinc-window"

[[module]]
name = "person"
requires = ">=0.0.5, <0.1.0"

[[module]]
name = "group"
requires = "^0.2"

[[file]]
role = "exchange"
frontend = "contacts-list"
path = "forms/contacts-list.toml"
covers = "all"

[[file]]
role = "exchange"
frontend = "contacts-card"
path = "forms/contacts-card.toml"
covers = "person,group"
"#;

#[test]
fn what_the_writer_writes_the_reader_reads_back_to_an_equal_value() {
    let layout = parse_layout(SAMPLE).unwrap();
    let text = write_layout(&layout).unwrap();
    assert_eq!(parse_layout(&text).unwrap(), layout);
}

#[test]
fn the_same_value_gives_the_same_bytes_and_the_text_is_a_fixed_point() {
    let layout = parse_layout(SAMPLE).unwrap();
    let first = write_layout(&layout).unwrap();
    assert_eq!(write_layout(&layout).unwrap(), first);
    // a text that differs only in comments, spaces and key order writes to the same bytes
    let shuffled = "# a comment\n[layout]\nhost = \"fs-engine-blinc-window\"\nversion=\"0.0.1\"\nprogram = \"contacts\"\nname = \"fs-contacts-layout\"\nformat = 3\n"
        .to_owned()
        + &SAMPLE[SAMPLE.find("[[module]]").unwrap()..];
    let other = write_layout(&parse_layout(&shuffled).unwrap()).unwrap();
    assert_eq!(other, first);
    // the written text is what the writer writes again
    assert_eq!(write_layout(&parse_layout(&first).unwrap()).unwrap(), first);
}

#[test]
fn the_canonical_order_is_layout_then_modules_then_frontends_as_held() {
    let text = write_layout(&parse_layout(SAMPLE).unwrap()).unwrap();
    assert_eq!(text, SAMPLE.replace(">=0.0.5, <0.1.0", ">=0.0.5, <0.1.0"));
    assert!(text.ends_with('\n') && !text.ends_with("\n\n"));
    assert!(!text.contains('#'), "no comment, no time");
}

#[test]
fn a_layout_without_modules_writes_and_reads_back() {
    let none = SAMPLE[..SAMPLE.find("[[module]]").unwrap()].to_owned()
        + &SAMPLE[SAMPLE.find("[[file]]").unwrap()..];
    let layout = parse_layout(&none).unwrap();
    assert!(layout.modules().is_empty());
    let text = write_layout(&layout).unwrap();
    assert_eq!(parse_layout(&text).unwrap(), layout);
}
