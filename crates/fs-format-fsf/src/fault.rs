//! The refusals of the reader.
//!
//! Pattern: Closed set of words with a place – each fault has one stable word; the error adds the place (the key) and never quotes the input.

use std::fmt;

/// Why a frontend file was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The header is longer than its bound.
    HeaderTooLong,
    /// The body is longer than its bound.
    BodyTooLong,
    /// The text is not TOML (the header or the body).
    NotToml,
    /// A header key the format does not know (this includes the old `schema`, `kind` and `exec`).
    KeyUnknown,
    /// A required header key is missing.
    KeyMissing,
    /// A header key holds the wrong kind of value.
    ValueType,
    /// The `format` key is not `fsf/1`.
    FormatWrong,
    /// The `name` is not a checked frontend name.
    NameInvalid,
    /// The `title` is not a text key (a kebab word).
    TitleInvalid,
    /// The `engine` is not a kebab name (a path or a name with a separator is refused).
    EngineInvalid,
    /// The `extends` is not a dotted name.
    ExtendsInvalid,
    /// The `style` is not a kebab word.
    StyleInvalid,
}

impl Fault {
    /// The stable word of the fault.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::HeaderTooLong => "header-too-long",
            Self::BodyTooLong => "body-too-long",
            Self::NotToml => "not-toml",
            Self::KeyUnknown => "key-unknown",
            Self::KeyMissing => "key-missing",
            Self::ValueType => "value-type",
            Self::FormatWrong => "format-wrong",
            Self::NameInvalid => "name-invalid",
            Self::TitleInvalid => "title-invalid",
            Self::EngineInvalid => "engine-invalid",
            Self::ExtendsInvalid => "extends-invalid",
            Self::StyleInvalid => "style-invalid",
        }
    }
}

/// A refused frontend file: the fault and the place (the header key; empty for the whole text).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsfError {
    fault: Fault,
    place: String,
}

impl FsfError {
    pub(crate) fn new(fault: Fault, place: &str) -> Self {
        Self {
            fault,
            place: place.to_owned(),
        }
    }

    /// The fault.
    #[must_use]
    pub const fn fault(&self) -> Fault {
        self.fault
    }

    /// The place: the header key, or empty.
    #[must_use]
    pub fn place(&self) -> &str {
        &self.place
    }

    /// The one word the installer shows for any refused frontend file (`frontend-refused`); the specific word is [`Fault::word`].
    #[must_use]
    pub const fn installer_word(&self) -> &'static str {
        "frontend-refused"
    }
}

impl fmt::Display for FsfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.place.is_empty() {
            f.write_str(self.fault.word())
        } else {
            write!(f, "{} ({})", self.fault.word(), self.place)
        }
    }
}

impl std::error::Error for FsfError {}
