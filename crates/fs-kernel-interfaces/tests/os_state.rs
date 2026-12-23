//! The rows of `package.state` against a good and a bad backend.
//!
//! Pattern: Test double.
#![cfg(all(feature = "conformance", feature = "fake"))]

use std::task::{Context as Waking, Poll, Waker};

use fs_kernel_interfaces::module::{Actor, Applied, Caller, Context, Refusal, kinds};
use fs_kernel_interfaces::object::{
    CheckedName, Command, CommandKey, Keyed, KindName, OsBackend, Reply, Stamped, StateCase,
    check_package_state, check_state_unaskable,
};
use fs_kernel_interfaces::owner::fake::sample;
use fs_kernel_os::{Host, PACKAGE_STATE, Presence};
use fs_kernel_types::Utc;

/// `true`: keeps the rules. `false`: calls everything absent and takes arguments.
struct Backend(bool);

impl Keyed for Backend {
    fn key(&self) -> &'static str {
        "test"
    }
}

impl OsBackend for Backend {
    fn fits(&self, _: &Host) -> bool {
        true
    }

    fn serves(&self, key: &str) -> bool {
        key == PACKAGE_STATE
    }

    fn run<'a>(&'a self, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            let what = &sent.command().what;
            if self.0 && !what.args.is_empty() {
                return Err(Refusal::saying(&kinds::INVALID, "unknown-argument"));
            }
            let there = self.0 && what.record.as_deref() == Some("there");
            let mut reply = Applied::default();
            reply.text = if there {
                Presence::present("1.0.0").reply()
            } else {
                Presence::Absent.reply()
            };
            Ok(reply)
        })
    }
}

fn ask(command: Command) -> Stamped {
    let caller = Caller::Connection(fs_kernel_os::link::Caller::made_up("1000", None));
    let who = Context::from_connection(caller, Actor::Person, sample());
    command.stamped_by_connection(who, Utc::from_millis(0))
}

fn now<T>(work: impl Future<Output = T>) -> T {
    let mut work = std::pin::pin!(work);
    match work.as_mut().poll(&mut Waking::from_waker(Waker::noop())) {
        Poll::Ready(done) => done,
        Poll::Pending => unreachable!("the double answers at once"),
    }
}

#[test]
fn the_rows_pass_a_good_backend_and_name_a_bad_one() {
    let on = |name: &str| {
        Command::new(
            KindName::parse("Package").expect("a kind name"),
            "Question",
            &CommandKey::parse(PACKAGE_STATE).expect("a command key"),
        )
        .on(name)
    };
    let (absent, there) = (ask(on("nothing")), ask(on("there")));
    let argued = ask(on("there").arg("version", "1.0.0"));
    let case = || StateCase::new(&absent, &there, "1.0.0", &argued);
    assert_eq!(
        now(check_package_state(&Backend(true), case())),
        [] as [&str; 0]
    );
    assert_eq!(now(check_package_state(&Backend(false), case())).len(), 2);
    assert_eq!(now(check_state_unaskable(&Backend(false), &there)).len(), 1);
}

#[test]
fn only_the_exact_words_are_read() {
    let read = |text: &str| {
        let mut reply = Applied::default();
        reply.text = text.into();
        Presence::from_text(&reply.text)
    };
    assert_eq!(read("absent"), Presence::Absent);
    assert_eq!(read("present 2.4"), Presence::present("2.4"));
    for other in [
        "",
        "Absent",
        "absent ",
        "present",
        "present ",
        "present a b",
        "no",
    ] {
        assert_eq!(read(other), Presence::Unknown, "{other}");
    }
}
