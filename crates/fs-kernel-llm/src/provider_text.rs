//! Text a provider wrote about itself: an explanation of a refusal, an error message, an echo.
//!
//! Pattern: Value Object (the only constructor sanitizes). UNTRUSTED display text: bounded in length, stripped of control, bidirectional and
//! zero-width format characters, never a format string, never a reason code (no conversion to a code exists), never interpreted.

/// The longest provider text kept, in bytes (cut at a character border). A documented constant of this wrapper.
pub const PROVIDER_TEXT_MAX: usize = 1024;

/// Pattern: Value Object - sanitized, bounded text that came from a provider. Its `Debug` shows the length only.
#[derive(Clone, PartialEq, Eq)]
pub struct ProviderText(String);

fn is_bidi(c: char) -> bool {
    matches!(c, '\u{200E}' | '\u{200F}' | '\u{061C}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// Zero-width and other invisible format characters (zero-width space, non-joiner, joiner, word joiner, byte order mark).
fn is_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{2060}' | '\u{FEFF}'
    )
}

impl ProviderText {
    /// The text of a provider: control, bidirectional and zero-width characters removed, then cut to [`PROVIDER_TEXT_MAX`] bytes.
    #[must_use]
    pub fn new(raw: &str) -> Self {
        let mut kept = String::new();
        for c in raw
            .chars()
            .filter(|c| !c.is_control() && !is_bidi(*c) && !is_invisible(*c))
        {
            if kept.len() + c.len_utf8() > PROVIDER_TEXT_MAX {
                break;
            }
            kept.push(c);
        }
        Self(kept)
    }

    /// The sanitized text, for display only.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for ProviderText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ProviderText(<{} bytes>)", self.0.len())
    }
}
