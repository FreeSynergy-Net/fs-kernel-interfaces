//! The answer to a request: the objects, the rows and one mutant per row.

use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fs_kernel_decision::kit::{self, Options, RequestFixture, RequestSuite, RuleId, run};
use fs_kernel_decision::{
    Accepted, CONFIRM, NO_SAY, NeedKey, Needed, Pending, ReasonCode, Refusal, RequestAnswer,
    Ruling, ask, asks_confirm,
};
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::variants::{CommonSets, LanguageChain};
use fs_kernel_types::{
    BasicValue, Language, ObjectName, Surroundings, Text, TextObject, Translated,
};

fn around() -> Surroundings {
    Surroundings::new(
        LanguageChain::new(vec![Language::parse("en").expect("a language")]),
        CommonSets::default(),
    )
}

fn sentence(words: &str) -> TextObject<Text> {
    let mut values = Translated::default();
    values.set(
        Some(Language::parse("en").expect("a language")),
        Text::parse(words).expect("a text"),
    );
    TextObject::new(ObjectName::parse("request.sample").expect("a name"), values)
}

fn empty() -> TextObject<Text> {
    TextObject::new(
        ObjectName::parse("request.sample").expect("a name"),
        Translated::default(),
    )
}

fn code(word: &str) -> ReasonCode {
    ReasonCode::parse(word).expect("a code")
}

struct Bench {
    answers: Vec<RequestAnswer>,
    codes: Vec<String>,
}

impl RequestFixture for Bench {
    fn answers(&self) -> Vec<RequestAnswer> {
        self.answers.clone()
    }

    fn codes(&self) -> Vec<String> {
        self.codes.clone()
    }

    fn around(&self) -> Surroundings {
        around()
    }
}

fn good() -> Bench {
    Bench {
        answers: vec![
            Ruling::Yes(Accepted::new()),
            Ruling::No(Refusal::new(
                code("no-such-item"),
                sentence("There is no such item."),
            )),
            Ruling::No(Refusal::new(NO_SAY, empty())),
            ask(Some(sentence("Really delete it?"))),
            ask(None),
        ],
        codes: vec!["no-such-item".into(), "no-say".into()],
    }
}

fn failed(mut bench: Bench) -> Vec<RuleId> {
    let report = match pin!(run(&RequestSuite, &mut bench, &Options::default()))
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(report) => report,
        Poll::Pending => panic!("ready at once"),
    };
    report.failures.iter().map(|f| f.rule).collect()
}

#[test]
fn a_refuser_that_keeps_the_standard_passes() {
    assert_eq!(failed(good()), []);
}

#[test]
fn an_empty_text_says_the_code() {
    let refusal = Refusal::new(NO_SAY, empty());
    assert_eq!(refusal.said(&around()), "no-say");
    let told = Refusal::new(NO_SAY, sentence("Nobody owns it."));
    assert_eq!(told.said(&around()), "Nobody owns it.");
}

#[test]
fn ask_waits_for_confirm_and_keeps_its_question() {
    let answer = ask(Some(sentence("Sure?")));
    assert!(asks_confirm(&answer));
    let Ruling::NotYet(pending) = answer else {
        panic!("not yet")
    };
    assert_eq!(pending.wake().1[0].key(), Some(&CONFIRM));
    assert!(pending.wake().1[0].said().is_some());
    // The question is for showing, not identity.
    assert_eq!(
        Needed::of(CONFIRM),
        Needed::of(CONFIRM).with_said(sentence("x"))
    );
    let other = Ruling::<Accepted, Refusal>::NotYet(Pending::missing(Needed::of(
        NeedKey::parse("other").expect("a key"),
    )));
    assert!(!asks_confirm(&other));
}

#[test]
fn each_mutant_is_caught_by_its_row() {
    // A refusal that says nothing: the object keeps the rule, so only a hand-made empty line could break R1; the
    // sentence of a refusal is never blank.
    let mut sentence_code = good();
    sentence_code.codes.push("Not A Code, a sentence".into());
    assert_eq!(failed(sentence_code), [kit::CODE_IS_DOTTED]);

    let mut blind = good();
    blind
        .answers
        .push(Ruling::NotYet(Pending::missing(Needed::of(
            NeedKey::parse("other").expect("a key"),
        ))));
    assert_eq!(failed(blind), [kit::ASK_CARRIES_CONFIRM]);

    let none = Bench {
        answers: Vec::new(),
        codes: Vec::new(),
    };
    assert_eq!(failed(none), [kit::SAID_NEVER_EMPTY]);
}
