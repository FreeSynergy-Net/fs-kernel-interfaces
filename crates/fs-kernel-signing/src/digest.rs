//! Pattern: Value object (Newtype) – a SHA-256 as 64 lower-case hex digits, checked once at the door.

/// SHA-256 of a file, as 64 lower-case hex digits. An approval, a catalog entry and a signature are bound to this value.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Digest(String);

/// The text is not a SHA-256 in hex.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DigestError(pub String);

/// How many bytes of a refused text an error message repeats.
const ECHO_LIMIT: usize = 80;

/// At most [`ECHO_LIMIT`] bytes of `text` (cut at a character), escaped so that no control character reaches a log
/// line; `…` marks a cut.
fn echo(text: &str) -> String {
    let mut end = text.len().min(ECHO_LIMIT);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let mut shown: String = text[..end].escape_debug().collect();
    if end < text.len() {
        shown.push('…');
    }
    shown
}

impl Digest {
    /// Takes 64 hex digits (upper case is folded to lower case). Whitespace around the digits is cut off first (the
    /// line a tool such as `sha256sum` prints ends in a newline); whitespace inside is refused.
    ///
    /// # Errors
    /// [`DigestError`] when the text has another length or another character. The message shows at most
    /// 80 bytes of the text, escaped, never the whole of an untrusted text.
    pub fn parse(hex: &str) -> Result<Self, DigestError> {
        let hex = hex.trim();
        if hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            Ok(Self(hex.to_ascii_lowercase()))
        } else {
            Err(DigestError(format!("not a sha256 in hex: {}", echo(hex))))
        }
    }

    /// The SHA-256 of `bytes`: the ONE place that measures. Whoever compares a file with a digest measures the bytes it
    /// will really use, with this, and never takes a digest somebody else says the file has. Feature `measure`.
    #[cfg(feature = "measure")]
    #[must_use]
    pub fn of(bytes: &[u8]) -> Self {
        use sha2::Digest as _;
        Self::hex(&sha2::Sha256::digest(bytes))
    }

    /// The SHA-256 of everything `reader` gives, read to its end in pieces: the same answer as [`Digest::of`] without the
    /// whole file in memory. The caller bounds how much it lets a reader give (`Read::take`). Feature `measure`.
    ///
    /// # Errors
    /// The reader failed; nothing was measured then.
    #[cfg(feature = "measure")]
    pub fn of_reader(reader: &mut dyn std::io::Read) -> std::io::Result<Self> {
        use sha2::Digest as _;
        let mut hasher = sha2::Sha256::new();
        let mut piece = vec![0_u8; 64 * 1024];
        loop {
            match reader.read(&mut piece) {
                Ok(0) => return Ok(Self::hex(&hasher.finalize())),
                Ok(n) => hasher.update(&piece[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
    }

    #[cfg(feature = "measure")]
    fn hex(hash: &[u8]) -> Self {
        use std::fmt::Write as _;
        let mut hex = String::with_capacity(64);
        for byte in hash {
            // writing into a String cannot fail
            let _ = write!(hex, "{byte:02x}");
        }
        Self(hex)
    }

    /// The 64 hex digits.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Digest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
