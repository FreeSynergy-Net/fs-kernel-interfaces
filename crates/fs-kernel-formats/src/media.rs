//! Pattern: Value Object (checked newtypes) – the small words of a declaration. Each is made through ONE door that
//! refuses what is not plain; nobody compares raw texts.

use std::fmt;

/// A media type without parameters, lower case: `text/markdown`, `application/vnd.oasis.opendocument.text`,
/// `x-scheme-handler/webcal`. The names follow RFC 6838 section 4.2 (restricted names, at most 127 characters each).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MediaType(String);

impl MediaType {
    /// Reads `type/subtype`; upper case is folded, anything after a `;` (parameters) is left out. `None` when one of
    /// the two names is empty, too long or has a character RFC 6838 does not allow.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let bare = text.split(';').next()?.trim().to_ascii_lowercase();
        let (kind, subtype) = bare.split_once('/')?;
        (restricted(kind) && restricted(subtype)).then_some(Self(bare))
    }

    /// The type an address scheme is looked up under (`webcal` gives `x-scheme-handler/webcal`), as the freedesktop
    /// specifications name it: a scheme is looked up like a media type, there is no second key.
    #[must_use]
    pub fn of_scheme(scheme: &str) -> Option<Self> {
        Self::new(&format!("x-scheme-handler/{scheme}"))
    }

    /// The whole name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The part before the `/` (`text`).
    #[must_use]
    pub fn kind(&self) -> &str {
        self.0.split_once('/').map_or("", |(kind, _)| kind)
    }

    /// The part after the `/` (`markdown`).
    #[must_use]
    pub fn subtype(&self) -> &str {
        self.0.split_once('/').map_or("", |(_, subtype)| subtype)
    }
}

impl fmt::Display for MediaType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// RFC 6838, 4.2: a letter or digit first, then letters, digits and `! # $ & - ^ _ . +`; 1 to 127 characters.
fn restricted(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && name.len() <= 127
        && chars.all(|c| c.is_ascii_alphanumeric() || "!#$&-^_.+".contains(c))
}

/// The ending of a file name, lower case, without the leading dot: `md`, `tar.gz`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ending(String);

impl Ending {
    /// Reads an ending; one leading dot and upper case are folded. `None` when it is empty, longer than 32 characters,
    /// starts or ends with a dot, or has a character other than letters, digits and `. - _ +`.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let text = text.trim();
        let bare = text.strip_prefix('.').unwrap_or(text).to_ascii_lowercase();
        let plain = |c: char| c.is_ascii_alphanumeric() || ".-_+".contains(c);
        let ok = !bare.is_empty()
            && bare.len() <= 32
            && bare.chars().all(plain)
            && !bare.starts_with('.')
            && !bare.ends_with('.');
        ok.then_some(Self(bare))
    }

    /// The endings a file name can be read as, the longest first: `a.tar.gz` gives `tar.gz`, then `gz`. A name
    /// without a dot, or one that only starts with a dot (`.profile`), has none.
    #[must_use]
    pub fn of_name(name: &str) -> Vec<Self> {
        let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
        let name = name.strip_prefix('.').unwrap_or(name);
        let mut found = Vec::new();
        let mut rest = name;
        while let Some((_, tail)) = rest.split_once('.') {
            found.extend(Self::new(tail));
            rest = tail;
        }
        found
    }

    /// The ending as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Whether a format is open, by the rule of the house: open by a free, complete specification that is followed in
/// practice; open because an open-source reference implementation defines it; else closed. Closed by the three cases
/// of that rule and read in ONE place ([`Openness::is_open`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Openness {
    /// A free, complete specification that implementations really follow (ODF, iCalendar).
    Specification,
    /// Defined by an open-source reference implementation (Excalidraw).
    Reference,
    /// Everything else, and everything unclear.
    Closed,
}

impl Openness {
    /// Reads the word of a declaration (`open-specification`, `open-reference`, `closed`). Any other word is
    /// [`Openness::Closed`]: unclear is closed, a reader never guesses a format open.
    #[must_use]
    pub fn from_word(word: &str) -> Self {
        match word.trim() {
            "open-specification" => Self::Specification,
            "open-reference" => Self::Reference,
            _ => Self::Closed,
        }
    }

    /// The word of a declaration.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Specification => "open-specification",
            Self::Reference => "open-reference",
            Self::Closed => "closed",
        }
    }

    /// Whether the format is open.
    #[must_use]
    pub const fn is_open(self) -> bool {
        !matches!(self, Self::Closed)
    }
}

/// Pattern: Value Object (parse, don't validate) - the name of a feature INSIDE a file format that a reader must support to
/// read the file right: a required extension of glTF (`KHR_draco_mesh_compression`), a flag of a container. Case counts
/// (the formats that name them are case-sensitive).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FeatureName(String);

impl FeatureName {
    /// Reads a name; `None` when it is empty, longer than 128 characters, or has a character other than letters, digits
    /// and `. - _ : /`.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let plain = |c: char| c.is_ascii_alphanumeric() || ".-_:/".contains(c);
        let ok = !text.is_empty() && text.len() <= 128 && text.chars().all(plain);
        ok.then(|| Self(text.to_owned()))
    }

    /// The name as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
