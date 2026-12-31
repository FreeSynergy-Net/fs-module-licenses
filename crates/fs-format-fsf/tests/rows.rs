//! Rows of the frontend file reader: the header, each refusal by its word and place, the bounds.
//!
//! Pattern: Table of cases – each row names one rule of the reader and proves it on a small text.

use fs_format_fsf::{BODY_MOST, Fault, HEADER_MOST, Limits, parse_frontend, parse_frontend_with};

const SAMPLE: &str = r#"format = "fsf/1"
name = "contacts-list"
title = "contacts-list-title"
engine = "fs-engine-blinc-window"
extends = "net.freesynergy.Contacts"
style = "default"

[[requires]]
contract = "person@>=0.9.1, <0.10.0"

[[source]]
n = 1
type = "Person"
"#;

/// The header of a forms description of today (format 4): refused, the three old keys are the first unknown ones.
const OLD: &str = "schema = 4\nkind = \"frontend\"\nid = \"calendar\"\nexec = \"fs-forms-run\"\ntitle = \"calendar-title\"\n\n[[requires]]\ncontract = \"event@>=0.2.0, <0.3.0\"\n";

fn fault(text: &str) -> (Fault, String) {
    let error = parse_frontend(text).expect_err(text);
    (error.fault(), error.place().to_owned())
}

fn with(from: &str, to: &str) -> String {
    assert!(SAMPLE.contains(from), "{from}");
    SAMPLE.replacen(from, to, 1)
}

#[test]
fn the_sample_header_reads_and_the_body_is_left_alone() {
    let header = parse_frontend(SAMPLE).unwrap();
    assert_eq!(header.name().as_str(), "contacts-list");
    assert_eq!(header.title(), "contacts-list-title");
    assert_eq!(header.engine(), Some("fs-engine-blinc-window"));
    assert_eq!(header.extends(), Some("net.freesynergy.Contacts"));
    assert_eq!(header.style(), Some("default"));
}

#[test]
fn engine_extends_and_style_are_optional() {
    let text = "format = \"fsf/1\"\nname = \"a\"\ntitle = \"t\"\n";
    let header = parse_frontend(text).unwrap();
    assert_eq!(header.engine(), None);
    assert_eq!(header.extends(), None);
    assert_eq!(header.style(), None);
}

#[test]
fn a_body_table_may_hold_any_key_it_is_the_forms_readers() {
    let text = with("type = \"Person\"", "engine = \"anything\"\nexec = \"x\"");
    assert!(parse_frontend(&text).is_ok());
}

#[test]
fn the_header_of_today_is_refused_at_its_first_old_key() {
    assert_eq!(fault(OLD), (Fault::KeyUnknown, "exec".to_owned()));
    let installer = parse_frontend(OLD).expect_err("old");
    assert_eq!(installer.installer_word(), "frontend-refused");
}

#[test]
fn an_unknown_header_key_is_refused_at_its_place() {
    let text = with(
        "style = \"default\"\n",
        "style = \"default\"\ncolour = \"red\"\n",
    );
    assert_eq!(fault(&text), (Fault::KeyUnknown, "colour".to_owned()));
}

#[test]
fn a_reserved_name_is_refused_whatever_its_value_a_table_does_not_hide_it() {
    for key in ["engine", "exec", "schema", "kind", "start"] {
        let text =
            format!("format = \"fsf/1\"\nname = \"a\"\ntitle = \"t\"\n{key} = {{ x = 1 }}\n");
        let error = parse_frontend(&text).expect_err(key);
        assert_eq!(error.place(), key, "{key}");
    }
    let text = format!("{SAMPLE}\n[engine]\nx = 1\n");
    assert!(parse_frontend(&text).is_err());
}

#[test]
fn start_is_not_a_header_key_the_program_file_owns_it() {
    let text = with(
        "style = \"default\"\n",
        "style = \"default\"\nstart = true\n",
    );
    assert_eq!(fault(&text), (Fault::KeyUnknown, "start".to_owned()));
}

#[test]
fn a_missing_required_key_names_it() {
    for key in ["format", "name", "title"] {
        let text: String = SAMPLE
            .lines()
            .filter(|line| !line.starts_with(&format!("{key} =")))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(fault(&text), (Fault::KeyMissing, key.to_owned()), "{key}");
    }
}

#[test]
fn the_format_must_be_fsf_one() {
    assert_eq!(
        fault(&with("fsf/1", "fsf/2")),
        (Fault::FormatWrong, "format".to_owned())
    );
    assert_eq!(
        fault(&with("\"fsf/1\"", "1")),
        (Fault::ValueType, "format".to_owned())
    );
}

#[test]
fn the_engine_is_a_kebab_name_never_a_path() {
    for bad in ["../evil", "a/b", "a\\b", "Fs Engine", "", "fs-engine.exe"] {
        let text = with("fs-engine-blinc-window", bad);
        assert_eq!(
            fault(&text),
            (Fault::EngineInvalid, "engine".to_owned()),
            "{bad}"
        );
    }
}

#[test]
fn name_title_extends_and_style_are_checked() {
    assert_eq!(
        fault(&with("contacts-list\"", "Contacts List\"")),
        (Fault::NameInvalid, "name".to_owned())
    );
    assert_eq!(
        fault(&with("contacts-list-title", "Not A Key")),
        (Fault::TitleInvalid, "title".to_owned())
    );
    assert_eq!(
        fault(&with("net.freesynergy.Contacts", "net..x")),
        (Fault::ExtendsInvalid, "extends".to_owned())
    );
    assert_eq!(
        fault(&with("\"default\"", "\"Default Style\"")),
        (Fault::StyleInvalid, "style".to_owned())
    );
    assert_eq!(
        fault(&with("name = \"contacts-list\"", "name = 3")),
        (Fault::ValueType, "name".to_owned())
    );
}

#[test]
fn a_text_that_is_not_toml_is_refused() {
    assert_eq!(fault("format = [oops"), (Fault::NotToml, String::new()));
    assert_eq!(
        fault(&format!("{SAMPLE}\n[[broken\n")),
        (Fault::NotToml, String::new())
    );
}

#[test]
fn the_bounds_are_ceilings_a_caller_may_only_lower() {
    let long_header = format!(
        "format = \"fsf/1\"\nname = \"a\"\ntitle = \"t\"\n# {}\n",
        "x".repeat(HEADER_MOST)
    );
    let error = parse_frontend(&long_header).expect_err("long header");
    assert_eq!(error.fault(), Fault::HeaderTooLong);
    let huge = Limits {
        header: usize::MAX,
        body: usize::MAX,
    };
    assert_eq!(
        parse_frontend_with(&long_header, huge)
            .expect_err("still bounded")
            .fault(),
        Fault::HeaderTooLong
    );
    let long_body = format!("{SAMPLE}\n# {}\n", "x".repeat(BODY_MOST));
    assert_eq!(
        parse_frontend(&long_body).expect_err("body").fault(),
        Fault::BodyTooLong
    );
    let tiny = Limits {
        header: 10,
        body: BODY_MOST,
    };
    assert_eq!(
        parse_frontend_with(SAMPLE, tiny)
            .expect_err("lowered")
            .fault(),
        Fault::HeaderTooLong
    );
    let tiny_body = Limits {
        header: HEADER_MOST,
        body: 10,
    };
    assert_eq!(
        parse_frontend_with(SAMPLE, tiny_body)
            .expect_err("lowered")
            .fault(),
        Fault::BodyTooLong
    );
}
