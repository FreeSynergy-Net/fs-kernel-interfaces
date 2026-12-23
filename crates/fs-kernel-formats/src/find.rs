//! Pattern: Chain of Responsibility – several [`Sniffer`] objects each say what a thing may be; the [`Finding`] keeps
//! every answer with how it is known and decides which counts. Deviation: the links do not stop the chain, all are
//! asked and the finding ranks (so "the bytes say something else than the claim" can be shown to the person).

use fs_kernel_registry::Keyed;

use fs_kernel_types::MediaType;

/// How many bytes of a thing a sniffer ever sees: the head. A [`Sample`] cannot hold more.
pub const HEAD_LIMIT: usize = 64 * 1024;

/// How a candidate is known, weakest first. Closed: these are the three sources there are (what somebody says, what
/// the name looks like, what the bytes are), and the order between them is read in ONE place ([`Finding::counting`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Evidence {
    /// Somebody said so: a `Content-Type`, the type the system gives a dropped object. A claim only.
    Claim,
    /// The name looks like it: the ending.
    Name,
    /// The bytes are it: magic numbers, the inner list of a container.
    Content,
}

/// One answer of one sniffer.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Candidate {
    /// What the thing may be.
    pub media_type: MediaType,
    /// How that is known.
    pub evidence: Evidence,
    /// The key of the sniffer (or probe) that said so.
    pub by: String,
}

impl Candidate {
    /// A candidate.
    #[must_use]
    pub fn new(media_type: MediaType, evidence: Evidence, by: &str) -> Self {
        Self {
            media_type,
            evidence,
            by: by.to_owned(),
        }
    }
}

/// The bounded piece of a thing that sniffers look at. Bounded by construction: whatever is handed in, the head is
/// cut at [`HEAD_LIMIT`].
#[derive(Debug, Clone, Copy)]
pub struct Sample<'a> {
    head: &'a [u8],
    name: Option<&'a str>,
    claimed: Option<&'a MediaType>,
}

impl<'a> Sample<'a> {
    /// A sample of the first bytes of a thing; more than [`HEAD_LIMIT`] bytes are not kept.
    #[must_use]
    pub fn new(head: &'a [u8]) -> Self {
        Self {
            head: &head[..head.len().min(HEAD_LIMIT)],
            name: None,
            claimed: None,
        }
    }

    /// The same sample with the file name the thing came with.
    #[must_use]
    pub fn named(mut self, name: &'a str) -> Self {
        self.name = Some(name);
        self
    }

    /// The same sample with the type the way claims for it.
    #[must_use]
    pub fn claimed(mut self, media_type: &'a MediaType) -> Self {
        self.claimed = Some(media_type);
        self
    }

    /// The first bytes, at most [`HEAD_LIMIT`].
    #[must_use]
    pub fn head(&self) -> &'a [u8] {
        self.head
    }

    /// The file name, when there is one.
    #[must_use]
    pub fn name(&self) -> Option<&'a str> {
        self.name
    }

    /// The claimed type, when there is one.
    #[must_use]
    pub fn claim(&self) -> Option<&'a MediaType> {
        self.claimed
    }
}

/// Pattern: Chain of Responsibility (one link) – says what a sample may be. A new way of detecting is a new object in
/// the registry; the order in which the links are asked is data and does not change the result.
///
/// Rules (checked by the conformance kit): the same sample gives the same answer; an empty sample gives no
/// [`Evidence::Content`] answer; a content answer never names a more special type than the bytes prove (plain text is
/// `text/plain`, not Markdown because the name ends in `.md`); a sniffer never reads anything but the sample and never panics on it.
pub trait Sniffer: Keyed + Send + Sync {
    /// What the sample may be; empty when this sniffer cannot tell.
    fn sniff(&self, sample: &Sample<'_>) -> Vec<Candidate>;
}

/// What was found out about one thing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Finding {
    /// Every answer, in the order it came.
    pub candidates: Vec<Candidate>,
    /// The host of the address, lower case, when the thing is an address with one.
    pub host: Option<String>,
}

impl Finding {
    /// Nothing found out yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks every sniffer and keeps all answers.
    #[must_use]
    pub fn sniffed<'s>(
        sample: &Sample<'_>,
        sniffers: impl IntoIterator<Item = &'s dyn Sniffer>,
    ) -> Self {
        let mut finding = Self::new();
        for sniffer in sniffers {
            finding.candidates.extend(sniffer.sniff(sample));
        }
        finding
    }

    /// The candidates that count: those of the strongest evidence there is. The bytes beat the name, the name beats
    /// the claim - a file that claims to be a PDF and is a program is looked up as a program.
    pub fn counting(&self) -> impl Iterator<Item = &Candidate> {
        let strongest = self.candidates.iter().map(|c| c.evidence).max();
        self.candidates
            .iter()
            .filter(move |c| Some(c.evidence) == strongest)
    }

    /// Whether a weaker answer (the name, a claim) says something else than what counts - the person is told, and the
    /// weaker word is never used for the lookup. `known` are the declarations at hand (installed and of the catalog):
    /// a weaker answer is NO disagreement when it names a counting type, or when a declaration of its type lists a
    /// counting type under [`FormatSpec::sub_class_of`](crate::FormatSpec) (a `.md` file whose bytes are `text/plain`
    /// agrees with itself).
    #[must_use]
    pub fn disagrees<'k>(&self, known: impl IntoIterator<Item = &'k crate::FormatSpec>) -> bool {
        let counting: Vec<&MediaType> = self.counting().map(|c| &c.media_type).collect();
        let known: Vec<&crate::FormatSpec> = known.into_iter().collect();
        self.candidates.iter().any(|c| {
            !counting.contains(&&c.media_type)
                && !known.iter().any(|spec| {
                    spec.media_type == c.media_type
                        && spec
                            .sub_class_of
                            .iter()
                            .any(|general| counting.contains(&general))
                })
        })
    }
}
