//! `sandbox wait` and `sandbox create --wait`, run as the built binary
//! against a mock v3 API.
//!
//! Hand-written and .fernignore-protected (the `tests/` entry).

mod sandbox_stream_support;

use std::time::Duration;

use sandbox_stream_support::*;
use serde_json::{json, Value};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn one(status: &str) -> Value {
    json!([{"replica": 0, "status": status}])
}

fn failed(reason: &str) -> Value {
    json!([{"replica": 0, "status": "failed", "failure_reason": reason}])
}

fn train(status: &str, instances: Value) -> Value {
    sandbox(ID, "train", status, instances)
}

/// A sandbox `ID`, also named `train`, whose reads answer `reads` in turn,
/// repeating the last; and a create route answering it `creating`.
async fn server(reads: Vec<Value>) -> MockServer {
    let server = MockServer::start().await;
    let answers: Vec<ResponseTemplate> = reads
        .into_iter()
        .map(|r| ResponseTemplate::new(200).set_body_json(r))
        .collect();
    let sequence = std::sync::Arc::new(Sequence::new(answers));
    for name in [ID, "train"] {
        let sequence = sequence.clone();
        Mock::given(method("GET"))
            .and(path(format!("/v3/sandboxes/{name}")))
            .respond_with(move |r: &wiremock::Request| wiremock::Respond::respond(&*sequence, r))
            .mount(&server)
            .await;
    }
    Mock::given(method("POST"))
        .and(path("/v3/sandboxes"))
        .respond_with(ResponseTemplate::new(201).set_body_json(train("creating", json!(null))))
        .mount(&server)
        .await;
    server
}

async fn gets(server: &MockServer) -> usize {
    server
        .received_requests()
        .await
        .unwrap_or_default()
        .iter()
        .filter(|r| r.method.as_str() == "GET")
        .count()
}

async fn posts(server: &MockServer) -> Vec<wiremock::Request> {
    requests_to(server, "POST", "/v3/sandboxes").await
}

const BODY: &str = r#"{"name": "train", "image": "i", "gpu": "h200:1", "spot": {}}"#;

#[tokio::test]
async fn wait_prints_the_sandbox_once_it_runs() {
    let server = server(vec![
        train("active", one("starting")),
        train("active", running()),
    ])
    .await;
    let run = Run::new(&server);
    let out = run.run(&["sandbox", "wait", "train"]);
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(0), "{err}");
    let printed: Value = serde_json::from_str(&stdout(&out)).expect("JSON on stdout");
    assert_eq!(printed["id"], ID);
    assert_eq!(printed["instances"][0]["status"], "running");
    assert!(
        err.contains("train is active (replica 0 starting)."),
        "{err}"
    );
    assert!(err.contains("`train` is running, after "), "{err}");
    // The name is read once, then the id.
    assert_eq!(
        requests_to(&server, "GET", "/v3/sandboxes/train")
            .await
            .len(),
        1
    );
    for r in server.received_requests().await.unwrap() {
        assert!(r.headers.get("x-hedra-spec-version").is_some());
    }
}

#[tokio::test]
async fn wait_past_its_timeout_exits_13_and_leaves_the_sandbox() {
    let server = server(vec![train("active", one("starting"))]).await;
    let run = Run::new(&server);
    let out = run.run(&["sandbox", "wait", ID, "--timeout", "1"]);
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(13), "{err}");
    let line = class_line(&err).unwrap_or_default();
    assert!(
        line.starts_with(&format!(
            "hedra-cli: Not ready or stopped (13): `{ID}` is still starting after "
        )),
        "{err}"
    );
    assert!(
        line.contains(&format!("`hedra-cli sandbox wait {ID}`")),
        "{err}"
    );
    assert!(stdout(&out).is_empty());
    assert!(posts(&server).await.is_empty());
    assert!(
        requests_to(&server, "POST", &format!("/v3/sandboxes/{ID}/stop"))
            .await
            .is_empty()
    );
}

/// Ended as the API ends a sandbox whose only instance failed.
fn ended_with(reason: &str) -> Value {
    let mut ended = train("ended", failed(reason));
    ended["end_reason"] = json!("instance_failed");
    ended
}

#[tokio::test]
async fn each_terminal_state_exits_with_its_class() {
    let mut ended = train("ended", failed("preempted"));
    ended["end_reason"] = json!("preempted");
    for (last, code, says) in [
        (
            train("active", failed("no_capacity")),
            14,
            "failed to start: no_capacity.",
        ),
        (
            train("active", failed("preempted")),
            13,
            "failed to start: preempted.",
        ),
        (ended, 13, "stopped before it was ready: preempted."),
        (
            ended_with("no_capacity"),
            14,
            "stopped before it was ready: instance_failed (no_capacity).",
        ),
        (
            ended_with("quota_exceeded"),
            16,
            "stopped before it was ready: instance_failed (quota_exceeded).",
        ),
    ] {
        let server = server(vec![train("active", one("starting")), last]).await;
        let run = Run::new(&server);
        let out = run.run(&["sandbox", "wait", ID, "--timeout", "30"]);
        let err = stderr(&out);
        assert_eq!(out.status.code(), Some(code), "{err}");
        assert!(err.contains(says), "{says}: {err}");
    }
}

/// With a machine format, the failure is the JSON envelope on stderr.
#[tokio::test]
async fn a_failed_wait_writes_json_on_stderr_with_a_machine_format() {
    let server = server(vec![train("active", failed("no_capacity"))]).await;
    let run = Run::new(&server);
    let out = run.run(&["sandbox", "wait", ID, "--format", "json"]);
    assert_eq!(out.status.code(), Some(14));
    let err = stderr(&out);
    let last = err.lines().last().unwrap_or_default();
    let error: Value = serde_json::from_str(last).expect("JSON on stderr's last line");
    assert!(
        error["error"]["message"]
            .as_str()
            .unwrap()
            .contains("no_capacity"),
        "{error}"
    );
    assert!(stdout(&out).is_empty());
}

#[cfg(unix)]
#[tokio::test]
async fn ctrl_c_ends_the_wait_with_130_and_leaves_the_sandbox() {
    let server = server(vec![train("active", one("starting"))]).await;
    let run = Run::new(&server);
    let child = run.spawn(&["sandbox", "wait", ID]);
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while gets(&server).await == 0 && std::time::Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    signal(&child, libc::SIGINT);
    let out = wait(child, Duration::from_secs(10));
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(130), "{err}");
    assert!(
        err.contains(&format!("Interrupted while waiting for `{ID}` to run.")),
        "{err}"
    );
    assert!(server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .all(|r| r.method.as_str() == "GET"));
}

#[tokio::test]
async fn create_wait_sends_the_body_then_prints_the_running_sandbox() {
    let server = server(vec![
        train("active", one("starting")),
        train("active", running()),
    ])
    .await;
    let run = Run::new(&server);
    let out = run.run(&["sandbox", "create", "--json", BODY, "--wait"]);
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(0), "{err}");
    let printed: Value = serde_json::from_str(&stdout(&out)).expect("JSON on stdout");
    assert_eq!(printed["instances"][0]["status"], "running");
    let sent = posts(&server).await;
    assert_eq!(sent.len(), 1);
    let body: Value = serde_json::from_slice(&sent[0].body).unwrap();
    assert_eq!(body, serde_json::from_str::<Value>(BODY).unwrap());
    let key = sent[0]
        .headers
        .get("idempotency-key")
        .unwrap()
        .to_str()
        .unwrap();
    assert_eq!(key.len(), 32);
    assert!(err.contains("Creating `train`."), "{err}");
    assert!(err.contains("`train` is running, after "), "{err}");
}

#[tokio::test]
async fn create_wait_takes_its_key_and_body_from_stdin() {
    let server = server(vec![train("active", running())]).await;
    let run = Run::new(&server);
    let mut cmd = run.command(&[
        "sandbox",
        "create",
        "--json",
        "-",
        "--wait",
        "--idempotency-key",
        "k-1",
    ]);
    cmd.stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    use std::io::Write;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(BODY.as_bytes())
        .unwrap();
    let out = wait(child, Duration::from_secs(20));
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let sent = posts(&server).await;
    assert_eq!(sent[0].headers.get("idempotency-key").unwrap(), "k-1");
}

#[tokio::test]
async fn create_wait_with_no_capacity_exits_14_naming_it() {
    let server = server(vec![
        train("active", one("starting")),
        train("active", failed("no_capacity")),
    ])
    .await;
    let run = Run::new(&server);
    let out = run.run(&["sandbox", "create", "--json", BODY, "--wait"]);
    let err = stderr(&out);
    assert_eq!(out.status.code(), Some(14), "{err}");
    assert!(err.contains("no_capacity"), "{err}");
    assert!(stdout(&out).is_empty());
}

/// Without `--wait` the generated create runs as before: one POST, the
/// answer printed, nothing read.
#[tokio::test]
async fn create_without_wait_is_the_generated_create() {
    let server = server(vec![train("active", running())]).await;
    let run = Run::new(&server);
    let out = run.run(&["sandbox", "create", "--name", "train", "--image", "i"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let printed: Value = serde_json::from_str(&stdout(&out)).expect("JSON on stdout");
    assert_eq!(printed["status"], "creating");
    assert_eq!(posts(&server).await.len(), 1);
    assert_eq!(gets(&server).await, 0);
}

#[tokio::test]
async fn create_refuses_what_wait_cannot_send_before_any_request() {
    let server = server(vec![train("active", running())]).await;
    let run = Run::new(&server);
    for (args, code) in [
        (
            vec![
                "sandbox", "create", "--name", "train", "--image", "i", "--wait",
            ],
            19,
        ),
        (
            vec!["sandbox", "create", "--json", BODY, "--timeout", "5m"],
            3,
        ),
        (
            vec![
                "sandbox",
                "create",
                "--json",
                BODY,
                "--wait",
                "--timeout",
                "8d",
            ],
            19,
        ),
        (vec!["sandbox", "create", "--json", "[]", "--wait"], 19),
    ] {
        let out = run.run(&args);
        assert_eq!(out.status.code(), Some(code), "{args:?}: {}", stderr(&out));
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

/// The root's own flags before `sandbox` still reach the `--wait` create.
#[tokio::test]
async fn create_wait_takes_root_flags_before_the_group() {
    let server = server(vec![train("active", running())]).await;
    let run = Run::new(&server);
    for root in [
        &["--human", "--debug"][..],
        &["--format", "json", "--spec-version", "3.26.9"],
        &["--query", "id", "-q"],
    ] {
        let args: Vec<&str> = root
            .iter()
            .copied()
            .chain(["sandbox", "create", "--json", BODY, "--wait", "--dry-run"])
            .collect();
        let out = run.run(&args);
        assert_eq!(out.status.code(), Some(0), "{args:?}: {}", stderr(&out));
        assert!(
            stderr(&out).contains("Sent no request (--dry-run)."),
            "{args:?}"
        );
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[test]
fn create_help_lists_wait_and_every_generated_flag() {
    let help = |args: &[&str]| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_hedra-cli"))
            .args(args)
            .env("NO_COLOR", "1")
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let with = help(&["sandbox", "create", "--help"]);
    for flag in [
        "--wait",
        "--timeout <DURATION>",
        "--json <JSON|->",
        "--name <STRING|null>",
        "--spot",
    ] {
        assert!(with.contains(flag), "{flag}: {with}");
    }
    let via_help = help(&["help", "sandbox", "create"]);
    assert!(via_help.contains("--wait"), "{via_help}");
    let wait = help(&["sandbox", "wait", "--help"]);
    assert!(
        wait.contains("sandbox create --json <BODY> --wait"),
        "{wait}"
    );
    assert!(wait.contains("--timeout <DURATION>"), "{wait}");
}
