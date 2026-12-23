//! The build tools over MCP against a fake port: what is listed, what a run returns and what the seat may not do.
//! Pattern: none (tests).

#![allow(clippy::needless_pass_by_value, clippy::similar_names)]

mod support;

use std::cell::RefCell;
use std::time::Duration;

use capnp_compiler::mcpgen::rt::Off;
use fs_kernel_mcp::serve::build::{
    BUILD_TOOLS, BuildCalls, BuildPort, Permit, PortError, RunReport, RunSummary, catalog,
};
use fs_kernel_mcp::serve::{DenyAll, Server, StartError, Started};
use futures::executor::block_on;
use serde_json::{Value, json};
use support::serve::{bot_seat, info, keyed, meta, request};

#[derive(Default)]
struct FakePort {
    asked: RefCell<Vec<String>>,
}

fn summary(run: &str, state: &str) -> RunSummary {
    RunSummary {
        run: run.into(),
        state: state.into(),
        what: "check".into(),
        repo: "fs-kernel-types".into(),
        asked_by: "seat".into(),
        errors: 1,
        warnings: 2,
    }
}

impl BuildPort for &FakePort {
    fn ask(
        &self,
        repo: &str,
        what: &str,
        packages: &[String],
        by: &str,
        priority: u8,
    ) -> Result<RunSummary, PortError> {
        self.asked
            .borrow_mut()
            .push(format!("{repo} {what} {packages:?} {priority} {by}"));
        Ok(summary("run-1", "waiting"))
    }
    fn result(&self, run: &str, wait: Duration) -> Result<RunReport, PortError> {
        if run != "run-1" {
            return Err(PortError::UnknownRun);
        }
        self.asked
            .borrow_mut()
            .push(format!("result wait {}", wait.as_secs()));
        Ok(RunReport {
            summary: summary("run-1", "failed"),
            over: true,
            answer: "errors=1 warnings=2\n\nerror: boom\n".into(),
        })
    }
    fn list(&self) -> Result<Vec<RunSummary>, PortError> {
        Ok(vec![
            summary("run-1", "failed"),
            summary("run-2", "waiting"),
        ])
    }
}

/// The folder the test seat may build in: a folder of the test target directory, the same on every system.
fn root() -> std::path::PathBuf {
    let root = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("seat-root");
    std::fs::create_dir_all(root.join("repo")).unwrap();
    root.canonicalize().unwrap()
}

/// A repo folder below the root of the seat.
fn repo() -> String {
    root().join("repo").to_string_lossy().into_owned()
}

fn server(port: &FakePort) -> Server<BuildCalls<&FakePort>> {
    let mut permit = Permit::builder().unwrap();
    permit.repo_root = root();
    let calls = BuildCalls::new(port, permit, bot_seat());
    Server::new(calls, BUILD_TOOLS, &catalog(), &Started, info())
        .expect("starts")
        .with_access(keyed(), Box::new(DenyAll))
}

fn ask(s: &Server<BuildCalls<&FakePort>>, line: &str) -> Value {
    serde_json::from_str(&block_on(s.handle_line(line)).expect("an answer")).unwrap()
}

fn call(s: &Server<BuildCalls<&FakePort>>, name: &str, arguments: Value) -> Value {
    ask(
        s,
        &request(
            1,
            "tools/call",
            json!({"_meta": meta(None), "name": name, "arguments": arguments}),
        ),
    )
}

#[test]
fn the_three_tools_are_listed_and_the_switch_off_lists_none() {
    let port = FakePort::default();
    assert_eq!(
        server(&port).tool_names(),
        ["build.run", "build.result", "build.list"]
    );
    let calls = BuildCalls::new(&port, Permit::builder().unwrap(), bot_seat());
    let off = Server::new(calls, BUILD_TOOLS, &catalog(), &Off, info());
    assert!(matches!(off, Err(StartError::SwitchOff)));
}

#[test]
fn a_run_returns_at_once_with_its_id_and_the_result_comes_in_one_answer() {
    let port = FakePort::default();
    let srv = server(&port);
    let answer = call(
        &srv,
        "build.run",
        json!({"repo": repo(), "what": "check", "packages": ["fs-kernel-types"]}),
    );
    assert_eq!(
        answer["result"]["structuredContent"]["run"], "run-1",
        "{answer}"
    );
    let result = call(
        &srv,
        "build.result",
        json!({"run": "run-1", "waitSeconds": 5}),
    );
    let content = &result["result"]["structuredContent"];
    assert_eq!(
        (content["over"].as_bool(), content["errors"].as_u64()),
        (Some(true), Some(1)),
        "{result}"
    );
    assert!(content["answer"].as_str().unwrap().contains("error: boom"));
    assert_eq!(port.asked.borrow()[1], "result wait 5");
    // who asked is the seat, never the key of the connection
    assert!(
        port.asked.borrow()[0].ends_with("seat.ai.builder"),
        "{:?}",
        port.asked.borrow()[0]
    );
    assert!(!port.asked.borrow()[0].contains("test-bot"));
    let listing = call(&srv, "build.list", json!({}));
    assert_eq!(
        listing["result"]["structuredContent"]["runs"]
            .as_array()
            .map(Vec::len),
        Some(2),
        "{listing}"
    );
}

#[test]
fn the_seat_cannot_build_outside_its_folder_or_ask_for_a_denied_kind() {
    let port = FakePort::default();
    let srv = server(&port);
    let outside = root().parent().unwrap().to_string_lossy().into_owned();
    let walks_out = format!("{}/../..", repo());
    for args in [
        json!({"repo": outside, "what": "check"}),
        json!({"repo": walks_out, "what": "check"}),
        json!({"repo": repo(), "what": "clean"}),
        json!({"repo": repo(), "what": "publish"}),
    ] {
        let answer = call(&srv, "build.run", args.clone());
        assert_eq!(answer["result"]["isError"], true, "{args}: {answer}");
    }
    assert!(port.asked.borrow().is_empty(), "nothing reached the queue");
}

#[cfg(unix)]
#[test]
fn a_symlink_that_walks_out_of_the_folder_is_refused() {
    let port = FakePort::default();
    let srv = server(&port);
    let link = root().join(format!("out-{}", std::process::id()));
    let _ = std::fs::remove_file(&link);
    // a link INSIDE the root that points OUT of it
    std::os::unix::fs::symlink(env!("CARGO_MANIFEST_DIR"), &link).unwrap();
    let answer = call(
        &srv,
        "build.run",
        json!({"repo": link.to_str().unwrap(), "what": "check"}),
    );
    std::fs::remove_file(&link).unwrap();
    assert_eq!(answer["result"]["isError"], true, "{answer}");
    assert!(port.asked.borrow().is_empty(), "nothing reached the queue");
}

#[test]
fn a_wait_longer_than_the_permit_is_cut_to_the_permit() {
    let port = FakePort::default();
    let srv = server(&port);
    call(
        &srv,
        "build.result",
        json!({"run": "run-1", "waitSeconds": 999_999}),
    );
    assert_eq!(port.asked.borrow()[0], "result wait 600");
}

#[test]
fn an_unknown_run_is_a_tool_error_not_a_crash() {
    let port = FakePort::default();
    let answer = call(&server(&port), "build.result", json!({"run": "nope"}));
    assert_eq!(answer["result"]["isError"], true, "{answer}");
}
