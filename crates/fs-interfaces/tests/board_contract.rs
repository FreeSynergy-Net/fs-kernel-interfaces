//! The contract `board`: both ports are usable as `dyn` in the one registry (keyed), and a source with a filter survives the wire.
//!
//! Pattern: none (test).

use fs_kernel_interfaces::object::{CheckedName, KindName};
use std::future::Future;
use std::pin::pin;
use std::task::{Context as Poll, Poll as State, Waker};

use fs_kernel_interfaces::board::{
    Card, CardAsk, CardPage, CardSource, Column, ColumnAsk, ColumnSource, Source,
};
use fs_kernel_interfaces::board_capnp::source;
use fs_kernel_interfaces::module::{Actor, Caller, Context, Refusal};
use fs_kernel_interfaces::object::{Keyed, ObjectRef, Registry, Reply};
use fs_kernel_types::BasicValue;

/// The kind `word`, checked.
fn kn(word: &str) -> KindName {
    KindName::parse(word).expect("a kind name")
}

/// A column source that answers with the stored columns.
struct Stored;

impl Keyed for Stored {
    fn key(&self) -> &'static str {
        "list"
    }
}

impl ColumnSource for Stored {
    fn columns<'a>(&'a self, ask: ColumnAsk<'a>) -> Reply<'a, Vec<Column>> {
        Box::pin(async move { Ok(ask.stored.to_vec()) })
    }

    fn column_of<'a>(&self, columns: &'a [Column], value: &str) -> Option<&'a Column> {
        columns.iter().find(|c| c.values.iter().any(|v| v == value))
    }
}

/// A card source without cards.
struct NoCards;

impl Keyed for NoCards {
    fn key(&self) -> &'static str {
        "Task"
    }
}

impl CardSource for NoCards {
    fn serves(&self, source: &Source) -> Result<(), Refusal> {
        if source.by == "progress" {
            Ok(())
        } else {
            Err(Refusal::forbidden("unknown-by"))
        }
    }

    fn cards<'a>(&'a self, ask: CardAsk<'a>) -> Reply<'a, CardPage> {
        Box::pin(async move {
            let one = Card::new(ObjectRef::new(kn(&ask.source.kind), "1"), "");
            Ok(CardPage::new(vec![one], ask.cursor))
        })
    }
}

fn someone() -> Context {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    let person = fs_kernel_types::PersonRef {
        id: fs_kernel_types::Reference::parse("https://example.net/people/ada").unwrap(),
        art: fs_kernel_types::PersonArt::Person,
        abzug: None,
    };
    Context::from_connection(caller, Actor::Person, person)
}

fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Poll::from_waker(Waker::noop())) {
        State::Ready(value) => value,
        State::Pending => panic!("the doubles never wait"),
    }
}

#[test]
fn both_ports_are_found_by_their_key() {
    let mut columns: Registry<dyn ColumnSource> = Registry::new();
    columns.register(Box::new(Stored)).unwrap();
    let mut cards: Registry<dyn CardSource> = Registry::new();
    cards.register(Box::new(NoCards)).unwrap();
    assert!(cards.get("Task").is_some() && cards.get("task").is_none());

    let mut done = Column::new("done", "Done");
    done.values.push("completed".into());
    let all = [Column::new("todo", "To do"), done];
    let list = columns.get("list").unwrap();
    assert_eq!(list.column_of(&all, "completed").unwrap().id, "done");
    assert!(list.column_of(&all, "unknown").is_none());

    let who = someone();
    let sources = [Source::new("Task", "progress")];
    let answered = now(list.columns(ColumnAsk::new(&who, &sources, &all))).unwrap();
    assert_eq!(answered, all);
    let task = cards.get("Task").unwrap();
    assert!(task.serves(&sources[0]).is_ok());
    assert!(task.serves(&Source::new("Task", "colour")).is_err());
    let page = now(task.cards(CardAsk::new(&who, &sources[0]))).unwrap();
    assert_eq!(page.cards[0].object, ObjectRef::new(kn("Task"), "1"));
}

#[test]
fn a_source_with_a_nested_filter_survives_the_wire() {
    let mut message = capnp::message::Builder::new_default();
    {
        let mut source = message.init_root::<source::Builder<'_>>();
        source.set_kind("Task");
        source.set_by("progress");
        let mut filter = source.init_filter();
        filter.set_kind("not");
        let mut leaf = filter.init_parts(1).get(0);
        leaf.set_kind("task.label");
        let mut arg = leaf.init_args(1).get(0);
        arg.set_path("label");
        arg.set_text("home");
    }
    let source = message.get_root_as_reader::<source::Reader<'_>>().unwrap();
    assert!(source.has_filter());
    let leaf = source.get_filter().unwrap().get_parts().unwrap().get(0);
    assert_eq!(leaf.get_kind().unwrap(), "task.label");
    assert_eq!(leaf.get_args().unwrap().get(0).get_text().unwrap(), "home");
}
