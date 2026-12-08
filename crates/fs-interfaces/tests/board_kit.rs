//! The two board kits run over fake sources, and every row is proven to fail on a deliberately wrong one.
//!
//! Pattern: Fake (test double) with switchable faults (the mutants).

use std::future::Future;
use std::pin::pin;
use std::task::{Context as Waking, Poll, Waker};

use fs_conformance::{Applied, Mutant, MutantId, Options, RuleId, prove, run};
use fs_interfaces::board::conformance::{
    CardCase, CardFixture, CardSuite, ColumnCase, ColumnFixture, ColumnSuite, card_rows as c,
    column_rows as k,
};
use fs_interfaces::board::{
    Card, CardAsk, CardPage, CardSource, Column, ColumnAsk, ColumnSource, Source,
};
use fs_interfaces::module::{Actor, Caller, Context, Refusal, Value};
use fs_interfaces::object::{Disclosure, Keyed, ObjectRef, Reply};
use fs_types::BasicValue;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fault {
    None,
    WrongKey,
    ServesNothing,
    ReadsAnyway,
    GivesTwice,
    ForeignCard,
    GivesUnasked,
    GivesEverything,
    ShowsStrangers,
    SharedId,
    Wavers,
    Misplaces,
    CatchesAll,
    DropsStored,
}

fn someone(uid: &str) -> Context {
    let caller = Caller::Connection {
        system_id: uid.into(),
        system_name: None,
    };
    let person = fs_types::PersonRef {
        id: fs_types::Reference::parse(&format!("https://example.net/people/{uid}")).unwrap(),
        art: fs_types::PersonArt::Person,
        abzug: None,
    };
    Context::from_connection(caller, Actor::Person, person)
}

struct Tasks {
    fault: Fault,
    case: CardCase,
}

impl Tasks {
    fn new() -> Self {
        Self {
            fault: Fault::None,
            case: CardCase {
                who: someone("ada"),
                stranger: someone("eve"),
                served: Source::new("Task", "progress"),
                refused: Vec::new(),
                asks: Disclosure::only(["name"]),
                unseen: vec![ObjectRef::new("Task", "secret")],
            },
        }
    }
}

impl Keyed for Tasks {
    fn key(&self) -> &str {
        if self.fault == Fault::WrongKey {
            "Note"
        } else {
            "Task"
        }
    }
}

impl CardSource for Tasks {
    fn serves(&self, source: &Source) -> Result<(), Refusal> {
        let ours = source.kind == "Task" && source.by == "progress";
        if ours && self.fault != Fault::ServesNothing {
            Ok(())
        } else {
            Err(Refusal::of("invalid", 422, "unknown"))
        }
    }

    fn cards<'a>(&'a self, ask: CardAsk<'a>) -> Reply<'a, CardPage> {
        Box::pin(async move {
            if self.fault != Fault::ReadsAnyway {
                self.serves(ask.source)?;
            }
            let ada = ask.who.person() == self.case.who.person();
            let mut ids = vec!["one", "two"];
            if ada || self.fault == Fault::ShowsStrangers {
                ids.push("secret");
            }
            let kind = if self.fault == Fault::ForeignCard {
                "Note"
            } else {
                "Task"
            };
            let mut cards: Vec<Card> = ids
                .iter()
                .map(|id| {
                    let mut card = Card::new(ObjectRef::new(kind, id), "open");
                    for field in ["name", "owner"] {
                        let given = ask.asked.shows(field)
                            || self.fault == Fault::GivesUnasked
                            || (self.fault == Fault::GivesEverything
                                && ask.asked != Disclosure::default());
                        if given {
                            card.values.push(Value::new(field, "x"));
                        }
                    }
                    card
                })
                .collect();
            if self.fault == Fault::GivesTwice {
                cards.push(cards[0].clone());
            }
            let start: usize = ask.cursor.parse().unwrap_or(0);
            let size = if ask.limit == 0 {
                cards.len()
            } else {
                ask.limit as usize
            };
            let end = (start + size).min(cards.len());
            let next = if end < cards.len() {
                end.to_string()
            } else {
                String::new()
            };
            Ok(CardPage::new(cards[start..end].to_vec(), &next))
        })
    }
}

impl CardFixture for Tasks {
    fn source(&self) -> &dyn CardSource {
        self
    }
    fn case(&self) -> &CardCase {
        &self.case
    }
}

struct Listed {
    fault: Fault,
    asked: std::cell::Cell<u32>,
    case: ColumnCase,
}

impl Listed {
    fn new() -> Self {
        let mut open = Column::new("todo", "To do");
        open.values.push("open".into());
        let mut done = Column::new("done", "Done");
        done.values.push("completed".into());
        Self {
            fault: Fault::None,
            asked: std::cell::Cell::new(0),
            case: ColumnCase {
                who: someone("ada"),
                sources: vec![Source::new("Task", "progress")],
                stored: vec![open, done],
            },
        }
    }
}

impl Keyed for Listed {
    fn key(&self) -> &'static str {
        "list"
    }
}

impl ColumnSource for Listed {
    fn columns<'a>(&'a self, ask: ColumnAsk<'a>) -> Reply<'a, Vec<Column>> {
        Box::pin(async move {
            let mut all = ask.stored.to_vec();
            self.asked.set(self.asked.get() + 1);
            if self.fault == Fault::SharedId {
                let first = all[0].id.clone();
                all[1].id.clone_from(&first);
            }
            if self.fault == Fault::Wavers && self.asked.get() % 2 == 1 {
                all.reverse();
            }
            if self.fault == Fault::DropsStored {
                all.pop();
            }
            Ok(all)
        })
    }

    fn column_of<'a>(&self, columns: &'a [Column], value: &str) -> Option<&'a Column> {
        if self.fault == Fault::Misplaces {
            return columns.last();
        }
        let found = columns.iter().find(|c| c.values.iter().any(|v| v == value));
        if self.fault == Fault::CatchesAll {
            return found.or_else(|| columns.first());
        }
        found
    }
}

impl ColumnFixture for Listed {
    fn source(&self) -> &dyn ColumnSource {
        self
    }
    fn case(&self) -> &ColumnCase {
        &self.case
    }
}

/// One wrong behaviour and the row that must catch it.
struct Wrong(&'static str, Fault, RuleId);

macro_rules! mutant_of {
    ($fixture:ty) => {
        impl Mutant<$fixture> for Wrong {
            fn id(&self) -> MutantId {
                MutantId::new(self.0)
            }
            fn must_fail(&self) -> Vec<RuleId> {
                vec![self.2]
            }
            fn apply(&self, fixture: &mut $fixture) -> Applied {
                fixture.fault = self.1;
                Applied::Yes
            }
        }
    };
}
mutant_of!(Tasks);
mutant_of!(Listed);

fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Waking::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the doubles never wait"),
    }
}

#[test]
fn the_fake_card_source_conforms_and_every_row_can_fail() {
    let report = now(run(&CardSuite, &mut Tasks::new(), &Options::default()));
    assert!(
        report.is_conformant() && report.skipped.is_empty(),
        "{report:?}"
    );
    let mutants: Vec<Box<dyn Mutant<Tasks>>> = vec![
        Box::new(Wrong("wrong-key", Fault::WrongKey, c::KEY)),
        Box::new(Wrong("serves-nothing", Fault::ServesNothing, c::SERVES)),
        Box::new(Wrong("reads-anyway", Fault::ReadsAnyway, c::REFUSES)),
        Box::new(Wrong("gives-twice", Fault::GivesTwice, c::PAGES)),
        Box::new(Wrong("foreign-card", Fault::ForeignCard, c::OWN_KIND)),
        Box::new(Wrong("gives-unasked", Fault::GivesUnasked, c::UNASKED)),
        Box::new(Wrong("gives-all", Fault::GivesEverything, c::ONLY_ASKED)),
        Box::new(Wrong("shows-strangers", Fault::ShowsStrangers, c::HIDDEN)),
    ];
    let fresh = || Box::new(Tasks::new());
    let proof = now(prove(&CardSuite, &fresh, &mutants, &Options::default()));
    assert!(proof.is_proven(), "{proof:?}");
}

#[test]
fn the_fake_column_source_conforms_and_every_row_can_fail() {
    let report = now(run(&ColumnSuite, &mut Listed::new(), &Options::default()));
    assert!(
        report.is_conformant() && report.skipped.is_empty(),
        "{report:?}"
    );
    let mutants: Vec<Box<dyn Mutant<Listed>>> = vec![
        Box::new(Wrong("shared-id", Fault::SharedId, k::IDS)),
        Box::new(Wrong("wavers", Fault::Wavers, k::STABLE)),
        Box::new(Wrong("misplaces", Fault::Misplaces, k::PLACES)),
        Box::new(Wrong("catches-all", Fault::CatchesAll, k::UNLISTED)),
        Box::new(Wrong("drops-stored", Fault::DropsStored, k::STORED)),
    ];
    let fresh = || Box::new(Listed::new());
    let proof = now(prove(&ColumnSuite, &fresh, &mutants, &Options::default()));
    assert!(proof.is_proven(), "{proof:?}");
}
