//! Shared worlds of the board kit tests.
//!
//! Pattern: Test data builder.
#![allow(dead_code, clippy::missing_panics_doc, clippy::must_use_candidate)]

use fs_kernel_interfaces::board::conformance::{
    CardFixture, CardWorld, ColumnFixture, ColumnWorld,
};
use fs_kernel_interfaces::board::fake::Row;
use fs_kernel_interfaces::board::{CardSource, Column, ColumnSource, Source};
use fs_kernel_interfaces::module::{Actor, Caller, Context};
use fs_kernel_interfaces::object::{CheckedName, KindName, ObjectRef};
use fs_kernel_types::BasicValue;
use std::future::Future;
use std::pin::pin;
use std::task::{Context as Poll, Poll as State, Waker};

pub fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Poll::from_waker(Waker::noop())) {
        State::Ready(value) => value,
        State::Pending => panic!("the doubles never wait"),
    }
}

pub fn person(name: &str) -> fs_kernel_types::PersonRef {
    fs_kernel_types::PersonRef {
        id: fs_kernel_types::Reference::parse(&format!("https://example.net/people/{name}"))
            .unwrap(),
        art: fs_kernel_types::PersonArt::Person,
        abzug: None,
    }
}

pub fn ada() -> Context {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    Context::from_connection(caller, Actor::Person, person("ada"))
}

pub fn obj(id: &str) -> ObjectRef {
    ObjectRef::new(KindName::parse("Task").unwrap(), id)
}

/// Three cards ada sees, one only bob sees.
pub fn rows() -> Vec<Row> {
    let row = |id: &str, value: &str, seen_by: Vec<fs_kernel_types::Reference>| Row {
        object: obj(id),
        value: value.into(),
        title: format!("title {id}"),
        seen_by,
    };
    vec![
        row("t1", "open", Vec::new()),
        row("h1", "open", vec![person("bob").id]),
        row("t2", "doing", vec![person("ada").id]),
        row("t3", "completed", Vec::new()),
    ]
}

pub struct CardsFx<S>(pub S);

impl<S: CardSource> CardsFx<S> {
    pub fn new(s: S) -> Self {
        Self(s)
    }
}

impl<S: CardSource> CardFixture for CardsFx<S> {
    fn source(&self) -> &dyn CardSource {
        &self.0
    }
    fn world(&self) -> CardWorld {
        CardWorld {
            source: Source::new("Task", "progress"),
            who: ada(),
            visible: vec![
                (obj("t1"), "open".into()),
                (obj("t2"), "doing".into()),
                (obj("t3"), "completed".into()),
            ],
            hidden: vec![obj("h1")],
            refused: Source::new("Task", "zzconf-no-such-field"),
        }
    }
}

pub struct ColumnsFx<S>(pub S);

impl<S: ColumnSource> ColumnsFx<S> {
    pub fn new(s: S) -> Self {
        Self(s)
    }
}

pub fn stored() -> Vec<Column> {
    let mut todo = Column::new("todo", "To do");
    todo.values = vec!["open".into(), "new".into()];
    todo.limit = 5;
    let mut doing = Column::new("doing", "Doing");
    doing.values = vec!["doing".into(), "new".into()];
    let mut done = Column::new("done", "Done");
    done.values = vec!["completed".into()];
    vec![todo, doing, done, Column::new("later", "Later")]
}

impl<S: ColumnSource> ColumnFixture for ColumnsFx<S> {
    fn source(&self) -> &dyn ColumnSource {
        &self.0
    }
    fn world(&self) -> ColumnWorld {
        ColumnWorld {
            who: ada(),
            sources: vec![Source::new("Task", "progress")],
            stored: stored(),
            expected: stored(),
        }
    }
}
