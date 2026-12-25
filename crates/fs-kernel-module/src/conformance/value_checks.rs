//! The checks of rule 22: one object per standard a value field can carry, all behind [`ValueCheck`] and found by their word.
//!
//! Pattern: Strategy (+ Registry) - a new standard is one new object plus one registration; a module brings the check of its own
//! standard through `FormSourceFixture::value_checks`, with no change here.

use fs_kernel_interfaces::forms::{MarkKey, PinnedLabel};
use fs_kernel_interfaces::object::{Keyed, Registry};
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{BasicValue, Duration, TimeZoneName};

use super::css_names::NAMES;

/// Pattern: Strategy - one check of one standard; its [`Keyed::key`] is the word a [`crate::ValueField`] names it by.
/// No `Send + Sync`: the suite runs on one thread.
pub trait ValueCheck: Keyed {
    /// Whether `text` is a correct value in the form of the standard.
    fn holds(&self, text: &str) -> bool;

    /// Whether one card may carry several values of this kind.
    fn repeats(&self) -> bool {
        false
    }
}

/// `description` (RFC 8984 section 4.2.2): free text, not empty.
struct Description;

impl Keyed for Description {
    fn key(&self) -> &'static str {
        "description"
    }
}

impl ValueCheck for Description {
    fn holds(&self, text: &str) -> bool {
        !text.is_empty()
    }
}

/// `color` (RFC 8984 section 4.2.11): a CSS3 colour name or `#rgb` / `#rrggbb`.
struct Color;

impl Keyed for Color {
    fn key(&self) -> &'static str {
        "color"
    }
}

impl ValueCheck for Color {
    fn holds(&self, text: &str) -> bool {
        match text.strip_prefix('#') {
            Some(hex) => matches!(hex.len(), 3 | 6) && hex.chars().all(|c| c.is_ascii_hexdigit()),
            None => NAMES.contains(&text.to_ascii_lowercase().as_str()),
        }
    }
}

/// `estimated` = `estimatedDuration` (RFC 8984 sections 5.2.3 and 1.4.6): an ISO 8601 duration such as `PT1H` (no spaces, no
/// sign); `fs-kernel-types` reads the subset.
struct Estimated;

impl Keyed for Estimated {
    fn key(&self) -> &'static str {
        "estimated"
    }
}

impl ValueCheck for Estimated {
    fn holds(&self, text: &str) -> bool {
        text == text.trim() && Duration::parse(text).is_ok()
    }
}

/// `column-limit`, the WIP limit of a column (no standard): a whole number of at least 1; no limit = no value.
struct ColumnLimit;

impl Keyed for ColumnLimit {
    fn key(&self) -> &'static str {
        "column-limit"
    }
}

impl ValueCheck for ColumnLimit {
    fn holds(&self, text: &str) -> bool {
        text.parse::<u32>().is_ok_and(|n| n >= 1)
    }
}

/// `priority` (RFC 8984 section 4.4.1): an integer 0 to 9.
struct Priority;

impl Keyed for Priority {
    fn key(&self) -> &'static str {
        "priority"
    }
}

impl ValueCheck for Priority {
    fn holds(&self, text: &str) -> bool {
        text.parse::<u8>().is_ok_and(|n| n <= 9)
    }
}

/// The five words of RFC 8984 section 5.2.5 `progress`, as written.
const PROGRESS: &[&str] = &[
    "needs-action",
    "in-process",
    "completed",
    "failed",
    "cancelled",
];

/// `state` = `progress` (RFC 8984 section 5.2.5): one of the five words, or a vendor word `<domain>:<name>` (a dot in the
/// domain, no blanks).
struct State;

impl Keyed for State {
    fn key(&self) -> &'static str {
        "state"
    }
}

impl ValueCheck for State {
    fn holds(&self, text: &str) -> bool {
        PROGRESS.contains(&text)
            || text.split_once(':').is_some_and(|(d, n)| {
                d.contains('.')
                    && !n.is_empty()
                    && !text.chars().any(|c| c.is_whitespace() || c.is_control())
            })
    }
}

/// `time-zone` = `timeZone` (RFC 8984 section 4.7.1): an IANA name known to the tz database, written exactly as the database
/// writes it (`TimeZoneName` of fs-kernel-types reads it, no parser of our own; `europe/berlin`, `utc`, `zulu`, the tzdata file
/// `posixrules` and a custom `/...` id are refused).
struct TimeZone;

impl Keyed for TimeZone {
    fn key(&self) -> &'static str {
        "time-zone"
    }
}

impl ValueCheck for TimeZone {
    fn holds(&self, text: &str) -> bool {
        text == text.trim() && TimeZoneName::parse(text).is_ok()
    }
}

/// `assignee`, a person as reference: an absolute IRI (RFC 3987: `scheme ":" rest`, scheme = ALPHA *( ALPHA / DIGIT / "+" /
/// "-" / "." )), rest not empty, no blank or control character. The ONLY shipped check whose value may repeat at one card (one
/// value per person).
struct Assignee;

impl Keyed for Assignee {
    fn key(&self) -> &'static str {
        "assignee"
    }
}

impl ValueCheck for Assignee {
    fn holds(&self, text: &str) -> bool {
        let Some((scheme, rest)) = text.split_once(':') else {
            return false;
        };
        let mut c = scheme.chars();
        c.next().is_some_and(|f| f.is_ascii_alphabetic())
            && c.all(|x| x.is_ascii_alphanumeric() || matches!(x, '+' | '-' | '.'))
            && !rest.is_empty()
            && !text.chars().any(|x| x.is_whitespace() || x.is_control())
    }

    fn repeats(&self) -> bool {
        true
    }
}

/// `mark` (channel `mark` of `rows@1.1.0` and `single-record@1.3.0`): the key of a kind of actor, [`MarkKey`].
struct Mark;

impl Keyed for Mark {
    fn key(&self) -> &'static str {
        "mark"
    }
}

impl ValueCheck for Mark {
    fn holds(&self, text: &str) -> bool {
        MarkKey::parse(text).is_ok()
    }
}

/// `pinned-label` (channel of `rows@1.2.0`): the NAME of a text object, [`PinnedLabel`], never the words.
struct PinnedLabelCheck;

impl Keyed for PinnedLabelCheck {
    fn key(&self) -> &'static str {
        "pinned-label"
    }
}

impl ValueCheck for PinnedLabelCheck {
    fn holds(&self, text: &str) -> bool {
        PinnedLabel::parse(text).is_ok()
    }
}

/// The shipped checks, then the fixture's own ones. A word that is taken (or empty) is never replaced: it comes back as a fault.
pub(crate) fn registry(own: Vec<Box<dyn ValueCheck>>) -> (Registry<dyn ValueCheck>, Vec<String>) {
    let shipped: [Box<dyn ValueCheck>; 10] = [
        Box::new(Description),
        Box::new(Color),
        Box::new(Estimated),
        Box::new(ColumnLimit),
        Box::new(Priority),
        Box::new(State),
        Box::new(TimeZone),
        Box::new(Assignee),
        Box::new(Mark),
        Box::new(PinnedLabelCheck),
    ];
    let mut checks = Registry::new();
    let faults = shipped
        .into_iter()
        .chain(own)
        .filter_map(|c| checks.insert(c).err().map(|e| e.to_string()))
        .collect();
    (checks, faults)
}

#[cfg(test)]
mod tests {
    use super::registry;

    #[test]
    fn the_shipped_mark_check_takes_a_key_and_nothing_else() {
        let (checks, faults) = registry(Vec::new());
        assert_eq!(faults, Vec::<String>::new());
        let mark = checks.get("mark").expect("shipped");
        assert!(mark.holds("core.ai") && !mark.repeats());
        for bad in ["", "true", "KI", "Assistant"] {
            assert!(!mark.holds(bad), "{bad}");
        }
    }

    #[test]
    fn the_shipped_pinned_label_check_takes_a_text_object_name_and_never_the_words() {
        let (checks, faults) = registry(Vec::new());
        assert_eq!(faults, Vec::<String>::new());
        let label = checks.get("pinned-label").expect("shipped");
        assert!(label.holds("mycard.you") && !label.repeats());
        for bad in ["", "You", "you", "My Card", "mycard..you"] {
            assert!(!label.holds(bad), "{bad}");
        }
    }

    #[test]
    fn the_shipped_time_zone_check_takes_the_exact_spelling_of_a_database_name() {
        let (checks, faults) = registry(Vec::new());
        assert_eq!(faults, Vec::<String>::new());
        let zone = checks.get("time-zone").expect("shipped");
        for good in ["Europe/Berlin", "UTC", "Etc/UTC", "US/Pacific", "GMT"] {
            assert!(zone.holds(good), "{good}");
        }
        for bad in [
            "Mars/Olympus",
            "europe/berlin",
            "EUROPE/BERLIN",
            "utc",
            "zulu",
            "posixrules",
            "/x",
            "",
            " Europe/Berlin",
        ] {
            assert!(!zone.holds(bad), "{bad}");
        }
    }
}
