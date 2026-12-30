//! The closed list of faults of a layout text, each with a stable kebab word.
//!
//! Pattern: Value object – one table gives the enum, the word and the explanation, so the starter and a test name a fault by the same word.

macro_rules! faults {
    ($($(#[$doc:meta])* $name:ident => $word:literal, $says:literal;)*) => {
        /// What is wrong with a layout text.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum LayoutFault {
            $($(#[$doc])* $name,)*
        }

        impl LayoutFault {
            /// The stable kebab word of the fault (`format-old`).
            #[must_use]
            pub const fn word(self) -> &'static str {
                match self { $(Self::$name => $word,)* }
            }

            /// The fault in plain English.
            #[must_use]
            pub const fn says(self) -> &'static str {
                match self { $(Self::$name => $says,)* }
            }
        }
    };
}

faults! {
    /// The text is longer than the bound.
    TooLong => "too-long", "the layout text is too long";
    /// The text is not TOML.
    NotToml => "not-toml", "the layout text is not TOML";
    /// A key or a section the grammar does not know, or a key of the wrong type.
    KeyUnknown => "key-unknown", "a key the layout does not know, or a key of the wrong type";
    /// A required key or section is missing.
    KeyMissing => "key-missing", "a required key is missing";
    /// The format number is lower than 3 (formats 1 and 2 are not read).
    FormatOld => "format-old", "the layout is of an older format";
    /// The format number is higher than 3.
    FormatNew => "format-new", "the layout is of a newer format";
    /// A program, module, frontend or layout name is not a checked name.
    NameInvalid => "name-invalid", "a name is not a checked name";
    /// The version is not a semantic version.
    VersionInvalid => "version-invalid", "the version is not a semantic version";
    /// A module `requires` is not a version range.
    RequiresInvalid => "requires-invalid", "a requires is not a version range";
    /// The host is not a plain binary name.
    HostInvalid => "host-invalid", "the host is not a plain binary name";
    /// A path is not a relative path inside the package.
    PathInvalid => "path-invalid", "a path is not a relative path inside the package";
    /// `covers` is neither `all` nor a list of checked entries.
    CoversInvalid => "covers-invalid", "covers is neither all nor a list of entries";
    /// A `role` other than `exchange`.
    RoleUnknown => "role-unknown", "the role of a file is unknown";
    /// A module is named twice.
    ModuleTwice => "module-twice", "a module is named twice";
    /// A frontend is named twice.
    FrontendTwice => "frontend-twice", "a frontend is named twice";
    /// The layout names no frontend.
    NoFrontend => "no-frontend", "the layout names no frontend";
    /// More modules or frontends than the bound.
    TooMany => "too-many", "more entries than the layout may hold";
}
