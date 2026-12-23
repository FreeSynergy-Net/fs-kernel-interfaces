//! Pattern: Value Object (checked newtypes) – the small words of a declaration. Each is made through ONE door that
//! refuses what is not plain; nobody compares raw texts.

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
