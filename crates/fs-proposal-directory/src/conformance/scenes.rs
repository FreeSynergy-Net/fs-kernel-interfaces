//! The data the rules work on.
//!
//! Pattern: Test data builder.

use crate::proposals_v1::{
    Action, AfterPartialCancel, Audience, BasicValue, CostOptions, Decimal, Intent, Measure,
    MultilineText, PersonArt, PersonRef, ProposalDraft, Purpose, Reference, Terms, Text, UnitRef,
};

/// # Panics
/// On a bad IRI (a mistake of the rule).
pub(crate) fn iri(s: &str) -> Reference {
    Reference::parse(s).expect("iri of a rule")
}

/// # Panics
/// On a bad number (a mistake of the rule).
pub(crate) fn pieces(n: &str) -> Measure {
    Measure::new(
        Decimal::parse(n).expect("number of a rule"),
        UnitRef::ece("C62").expect("unit of a rule"),
    )
}

/// A person of the conformance run (`zzconf-<name>`).
pub(crate) fn person(name: &str) -> PersonRef {
    PersonRef {
        id: iri(&format!("https://conformance.example/users/zzconf-{name}")),
        art: PersonArt::Person,
        abzug: None,
    }
}

/// A public offer of five pieces for free (a gift: no reciprocal), owned by `who`.
///
/// # Panics
/// On a bad text (a mistake of the rule).
pub(crate) fn draft(who: &PersonRef, primary_id: Reference) -> ProposalDraft {
    ProposalDraft {
        purpose: Purpose::Offer,
        name: Text::parse("zzconf bike").expect("text of a rule"),
        content: MultilineText::parse("zzconf").expect("text of a rule"),
        attributed_to: who.clone(),
        audience: Audience::Public,
        context: None,
        location: None,
        terms: Terms::Gift,
        primary: Intent {
            id: primary_id,
            action: Action::Transfer,
            conforms_to: iri("https://www.wikidata.org/wiki/Q11442"),
            resource: None,
            amount: pieces("5"),
            available: None,
            minimum: None,
            suggested: None,
            tiers: Vec::new(),
            window: None,
        },
        reciprocal: None,
        unit_based: true,
        valid: None,
        cost_options: CostOptions::default(),
        adjustments_after_partial_cancel: AfterPartialCancel::default(),
    }
}
