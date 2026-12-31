//! The reader: text to a checked [`FrontendHeader`].
//!
//! Pattern: Strict reader – the sizes are checked before the parser runs, the text is parsed as TOML, the plain top-level keys are the header (a closed
//! set), every table is the body and is left to the forms reader; the first fault is returned as a stable word with its place.

use fs_core_command::FrontendName;
use fs_core_value::{CheckedName, ModuleName, check_kebab};
use toml::Value;

use crate::header::{FORMAT, FrontendHeader};
use crate::{Fault, FsfError, Limits};

/// The longest value of a header key, in bytes.
const VALUE_MOST: usize = 128;

/// Where the body starts: the first line that opens a table (`[` or `[[`); the text before it is the header.
fn body_start(text: &str) -> usize {
    if text.starts_with('[') {
        return 0;
    }
    text.find("\n[").map_or(text.len(), |at| at + 1)
}

/// The header keys and the keys of the old forms header: reserved names, whatever their value (a table named `engine` is not a body key).
const RESERVED: [&str; 10] = [
    "format", "name", "title", "engine", "extends", "style", "schema", "kind", "exec", "start",
];

/// A table or an array of tables belongs to the body.
fn is_body(value: &Value) -> bool {
    match value {
        Value::Table(_) => true,
        Value::Array(items) => !items.is_empty() && items.iter().all(Value::is_table),
        _ => false,
    }
}

fn string(value: &Value, key: &str) -> Result<String, FsfError> {
    match value {
        Value::String(text) => Ok(text.clone()),
        _ => Err(FsfError::new(Fault::ValueType, key)),
    }
}

fn kebab(text: &str, most: usize, fault: Fault, key: &str) -> Result<String, FsfError> {
    if text.len() > most || check_kebab(text).is_err() {
        return Err(FsfError::new(fault, key));
    }
    Ok(text.to_owned())
}

/// A dotted name (`net.freesynergy.Calendars`): non-empty parts of letters, digits, `-` and `_`.
fn dotted(text: &str, key: &str) -> Result<String, FsfError> {
    let part = |p: &str| {
        !p.is_empty()
            && p.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    };
    if text.len() > VALUE_MOST || !text.split('.').all(part) {
        return Err(FsfError::new(Fault::ExtendsInvalid, key));
    }
    Ok(text.to_owned())
}

/// Reads the header of a frontend file inside the ceilings of the crate.
///
/// # Errors
///
/// [`FsfError`]: a bound is exceeded, the text is not TOML, a header key is unknown, missing, of the wrong kind or not a checked value.
pub fn parse_frontend(text: &str) -> Result<FrontendHeader, FsfError> {
    parse_frontend_with(text, Limits::CEILING)
}

/// Reads the header of a frontend file inside bounds the caller lowers (a number above a ceiling is cut down to it).
///
/// # Errors
///
/// As [`parse_frontend`].
pub fn parse_frontend_with(text: &str, limits: Limits) -> Result<FrontendHeader, FsfError> {
    let limits = limits.clamped();
    let (head, body) = text.split_at(body_start(text));
    if head.len() > limits.header {
        return Err(FsfError::new(Fault::HeaderTooLong, ""));
    }
    if body.len() > limits.body {
        return Err(FsfError::new(Fault::BodyTooLong, ""));
    }
    let table: toml::Table = text
        .parse()
        .map_err(|_| FsfError::new(Fault::NotToml, ""))?;
    let (mut format, mut name, mut title) = (None, None, None);
    let (mut engine, mut extends, mut style) = (None, None, None);
    for (key, value) in &table {
        if is_body(value) && !RESERVED.contains(&key.as_str()) {
            continue;
        }
        match key.as_str() {
            "format" => format = Some(string(value, key)?),
            "name" => name = Some(string(value, key)?),
            "title" => title = Some(string(value, key)?),
            "engine" => engine = Some(string(value, key)?),
            "extends" => extends = Some(string(value, key)?),
            "style" => style = Some(string(value, key)?),
            _ => return Err(FsfError::new(Fault::KeyUnknown, key)),
        }
    }
    let missing = |key: &str| FsfError::new(Fault::KeyMissing, key);
    if format.ok_or_else(|| missing("format"))? != FORMAT {
        return Err(FsfError::new(Fault::FormatWrong, "format"));
    }
    let name = name.ok_or_else(|| missing("name"))?;
    let title = title.ok_or_else(|| missing("title"))?;
    Ok(FrontendHeader {
        name: FrontendName::parse(&name).map_err(|_| FsfError::new(Fault::NameInvalid, "name"))?,
        // the one text key rule of fsp (`TextKey`): the module-name rule (A1 K2: one type in fs-core-value is a card)
        title: ModuleName::parse(&title)
            .map(|_| title.clone())
            .map_err(|_| FsfError::new(Fault::TitleInvalid, "title"))?,
        engine: engine
            .map(|e| kebab(&e, VALUE_MOST, Fault::EngineInvalid, "engine"))
            .transpose()?,
        extends: extends.map(|e| dotted(&e, "extends")).transpose()?,
        style: style
            .map(|s| kebab(&s, VALUE_MOST, Fault::StyleInvalid, "style"))
            .transpose()?,
    })
}
