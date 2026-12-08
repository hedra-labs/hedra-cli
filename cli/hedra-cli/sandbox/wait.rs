//! `wait`, and `create --wait`: a wait for every replica of a sandbox to
//! run, which leaves the sandbox as it is whatever the wait comes to.

use std::time::Duration;

use fern_cli_sdk::formatter::OutputPipeline;
use tokio::time::Instant;

use super::api::{Answer, Api};
use super::error::{Class, Failure};
use super::lifecycle::{self, Created, Timing};
use super::names::Target;
use super::render;
use super::stream::{self, NextSig, Sig};

/// `--timeout`'s default: the pool's 15-minute scheduling limit, after
/// which a sandbox still waiting for a machine fails `no_capacity`, and 5
/// minutes for that failure to be written and read.
pub(crate) const DEFAULT_TIMEOUT: Duration = Duration::from_secs(20 * 60);
/// The longest `--timeout`.
const MAX_TIMEOUT: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// Parses `--timeout`: whole seconds, or a number with `s`, `m`, `h` or
/// `d`, up to 7 days. 0 reads the sandbox once.
pub(crate) fn parse_timeout(raw: &str) -> Result<Duration, Failure> {
    let seconds =
        render::parse_duration(raw).map_err(|e| Failure::rejected(format!("--timeout: {e}.")))?;
    let timeout = Duration::from_secs(seconds.max(0) as u64);
    if timeout > MAX_TIMEOUT {
        return Err(Failure::rejected(format!(
            "--timeout {raw} is longer than 7 days."
        )));
    }
    Ok(timeout)
}

/// The request body `create --wait` sends: `--json` as given, which has to
/// be an object naming the sandbox.
pub(crate) fn create_body(raw: &str) -> Result<(serde_json::Value, String), Failure> {
    let body: serde_json::Value = serde_json::from_str(raw)
        .map_err(|e| Failure::rejected(format!("--json is not JSON: {e}.")))?;
    let name = match body.get("name") {
        Some(serde_json::Value::String(name)) => name.clone(),
        _ if !body.is_object() => {
            return Err(Failure::rejected(
                "--json has to be a JSON object, the request body.",
            ))
        }
        _ => {
            return Err(Failure::rejected(
                "--json has no `name`, which the create needs.",
            ))
        }
    };
    Ok((body, name))
}

/// `wait`: waits for `target` and prints the sandbox it ran as, or the
/// failure. Returns the exit code.
pub(crate) async fn run(
    api: &Api,
    target: &Target,
    timeout: Duration,
    json_errors: bool,
    pipeline: &OutputPipeline,
) -> i32 {
    stream::ignore_sigpipe();
    let mut signals = stream::Signals::new();
    let outcome = wait(
        api,
        target.as_str(),
        target.as_str(),
        &timing(timeout),
        &mut signals,
        &mut |line| stream::note(line),
    )
    .await;
    finish(outcome, json_errors, pipeline).await
}

/// `create --wait`: creates the sandbox `body` asks for under `key`, then
/// waits for it as `wait` does.
pub(crate) async fn run_create(
    api: &Api,
    body: &serde_json::Value,
    name: &str,
    key: &str,
    timeout: Duration,
    json_errors: bool,
    pipeline: &OutputPipeline,
) -> i32 {
    stream::ignore_sigpipe();
    let mut signals = stream::Signals::new();
    let outcome = create_and_wait(
        api,
        body,
        name,
        key,
        &timing(timeout),
        &mut signals,
        &mut |line| stream::note(line),
    )
    .await;
    finish(outcome, json_errors, pipeline).await
}

fn timing(timeout: Duration) -> Timing {
    Timing {
        ready_budget: timeout,
        ..Timing::default()
    }
}

async fn finish(
    outcome: Result<Answer, Failure>,
    json_errors: bool,
    pipeline: &OutputPipeline,
) -> i32 {
    match outcome {
        Ok(answer) => render::print(answer.raw, pipeline, json_errors).await,
        Err(f) => {
            f.say(json_errors).await;
            f.class.code()
        }
    }
}

/// Waits for `id`, a name or an id, until every replica runs, the sandbox
/// cannot get there, the budget passes or a signal comes. Each change goes
/// to `say`.
pub(crate) async fn wait(
    api: &Api,
    id: &str,
    name: &str,
    timing: &Timing,
    signals: &mut impl NextSig,
    say: &mut dyn FnMut(&str),
) -> Result<Answer, Failure> {
    let resolved = std::sync::Mutex::new(id.to_string());
    let waited = lifecycle::wait_running(api, id, name, Instant::now(), timing, &resolved, say);
    let sig = tokio::select! {
        outcome = waited => return outcome,
        sig = signals.next_sig() => sig,
    };
    let id = resolved.into_inner().unwrap_or_else(|e| e.into_inner());
    Err(stopped_waiting(sig, &id, name))
}

/// Creates the sandbox, retrying as `shell --image` does under one key,
/// then [`wait`]s for it. A signal during the create ends it at once: the
/// sandbox may exist, and the line says how to find it.
pub(crate) async fn create_and_wait(
    api: &Api,
    body: &serde_json::Value,
    name: &str,
    key: &str,
    timing: &Timing,
    signals: &mut impl NextSig,
    say: &mut dyn FnMut(&str),
) -> Result<Answer, Failure> {
    say(&format!("Creating `{name}`."));
    let created = lifecycle::create_json(api, body, name, key, timing);
    let sandbox = tokio::select! {
        created = created => match created {
            Created::Sandbox(s) => s,
            Created::Refused(f) => return Err(f),
            Created::Unknown(f) => return Err(f.then(same_key(key))),
        },
        sig = signals.next_sig() => {
            return Err(Failure::new(
                sig.class(),
                format!("Stopped before Hedra answered the create of `{name}`."),
            )
            .then(lifecycle::may_exist(name))
            .then(same_key(key)))
        }
    };
    say(&format!(
        "Created `{}` ({}); waiting for it to run.",
        sandbox.name, sandbox.id
    ));
    wait(api, &sandbox.id, &sandbox.name, timing, signals, say).await
}

/// How to settle a create whose outcome is unknown: the same request under
/// the same key answers the sandbox it made, if it made one, and waits.
fn same_key(key: &str) -> String {
    format!(
        "To wait for it without creating a second, run the same `sandbox create --wait` \
         with `--idempotency-key {key}`."
    )
}

/// A wait a signal ended: the sandbox is left as it is.
fn stopped_waiting(sig: Sig, id: &str, name: &str) -> Failure {
    let class = sig.class();
    let what = match class {
        Class::Interrupted => "Interrupted",
        Class::Terminated => "Terminated",
        _ => "Hung up",
    };
    Failure::new(class, format!("{what} while waiting for `{name}` to run."))
        .then(lifecycle::still_starting(id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

    const ID: &str = "sandbox_3f2504e0-4f89-41d3-9a0c-0305e82c3301";

    fn sandbox(status: &str, instances: serde_json::Value) -> serde_json::Value {
        json!({
            "id": ID, "name": "train", "gpu": "h200:1", "gpu_model": "h200",
            "replicas": 1, "status": status, "created_at": "2026-12-07T12:00:00Z",
            "env_keys": [], "instances": instances,
            "billing": {"usd_per_hour": 2.5, "paid_usd": 0.0, "settled": false},
        })
    }

    fn one(status: &str) -> serde_json::Value {
        json!([{"replica": 0, "status": status}])
    }

    fn ok(body: serde_json::Value) -> ResponseTemplate {
        ResponseTemplate::new(200).set_body_json(body)
    }

    fn short(budget: Duration) -> Timing {
        Timing {
            create_loop: Duration::from_secs(2),
            create_attempt: Duration::from_millis(500),
            ready_budget: budget,
            fast_poll: Duration::from_millis(50),
            slow_poll: Duration::from_millis(50),
            elapsed_every: Duration::from_secs(60),
            ..Timing::default()
        }
    }

    /// Answers each of `answers` once, in order, then the last from then on.
    struct InOrder(std::sync::Mutex<std::collections::VecDeque<ResponseTemplate>>);

    impl Respond for InOrder {
        fn respond(&self, _: &Request) -> ResponseTemplate {
            let mut answers = self.0.lock().unwrap();
            if answers.len() > 1 {
                answers.pop_front().unwrap()
            } else {
                answers.front().cloned().unwrap()
            }
        }
    }

    async fn reads(server: &MockServer, at: &str, answers: Vec<ResponseTemplate>) {
        Mock::given(method("GET"))
            .and(path(format!("/sandboxes/{at}")))
            .respond_with(InOrder(std::sync::Mutex::new(answers.into())))
            .mount(server)
            .await;
    }

    async fn gets(server: &MockServer) -> Vec<String> {
        server
            .received_requests()
            .await
            .unwrap()
            .into_iter()
            .filter(|r| r.method.as_str() == "GET")
            .map(|r| r.url.path().to_string())
            .collect()
    }

    /// Never signals.
    struct Quiet;

    impl NextSig for Quiet {
        async fn next_sig(&mut self) -> Sig {
            std::future::pending().await
        }
    }

    /// Signals `sig` after `after`.
    struct After(Duration, Sig);

    impl NextSig for After {
        async fn next_sig(&mut self) -> Sig {
            tokio::time::sleep(self.0).await;
            self.1
        }
    }

    async fn wait_for(server: &MockServer, at: &str, budget: Duration) -> Result<Answer, Failure> {
        let api = Api::for_tests(&server.uri());
        wait(&api, at, at, &short(budget), &mut Quiet, &mut |_| {}).await
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn ends_once_every_replica_runs_and_none_is_restarting() {
        let server = MockServer::start().await;
        let mut two = sandbox(
            "active",
            json!([{"replica": 0, "status": "running"}, {"replica": 1, "status": "starting"}]),
        );
        two["replicas"] = json!(2);
        let mut restarting = two.clone();
        restarting["instances"] = json!([{"replica": 0, "status": "running"},
                   {"replica": 1, "status": "running", "restarting": true}]);
        let mut running = two.clone();
        running["instances"] =
            json!([{"replica": 0, "status": "running"}, {"replica": 1, "status": "running"}]);
        reads(
            &server,
            ID,
            vec![
                ok(sandbox("creating", json!(null))),
                ok(two),
                ok(restarting),
                ok(running),
            ],
        )
        .await;
        let answer = wait_for(&server, ID, Duration::from_secs(10))
            .await
            .unwrap();
        assert_eq!(answer.raw["instances"][1]["status"], "running");
        assert_eq!(gets(&server).await.len(), 4);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn the_timeout_says_the_sandbox_is_left_running_and_how_to_stop_it() {
        let server = MockServer::start().await;
        reads(&server, ID, vec![ok(sandbox("active", one("starting")))]).await;
        let started = Instant::now();
        let f = wait_for(&server, ID, Duration::from_millis(500))
            .await
            .err()
            .unwrap();
        assert!(started.elapsed() < Duration::from_secs(2));
        assert_eq!(f.class, Class::NotReady);
        assert!(
            f.message
                .starts_with(&format!("`{ID}` is still starting after ")),
            "{}",
            f.message
        );
        assert!(
            f.message
                .contains(&format!("`hedra-cli sandbox wait {ID}`")),
            "{}",
            f.message
        );
        assert!(
            f.message
                .contains(&format!("`hedra-cli sandbox stop --sandbox {ID}`")),
            "{}",
            f.message
        );
    }

    /// A read that hangs past the deadline is cut short, so the wait ends
    /// near its timeout and not a whole attempt later.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_hanging_read_does_not_hold_the_wait_past_its_timeout() {
        let server = MockServer::start().await;
        reads(
            &server,
            ID,
            vec![ok(sandbox("active", one("starting"))).set_delay(Duration::from_secs(30))],
        )
        .await;
        let started = Instant::now();
        let f = wait_for(&server, ID, Duration::from_millis(500))
            .await
            .err()
            .unwrap();
        assert_eq!(f.class, Class::Unavailable);
        assert!(f.message.contains("(no answer in time)"), "{}", f.message);
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "{:?}",
            started.elapsed()
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_timeout_of_zero_reads_once() {
        let server = MockServer::start().await;
        reads(&server, ID, vec![ok(sandbox("active", one("running")))]).await;
        wait_for(&server, ID, Duration::ZERO).await.unwrap();
        let server = MockServer::start().await;
        reads(&server, ID, vec![ok(sandbox("active", one("starting")))]).await;
        let f = wait_for(&server, ID, Duration::ZERO).await.err().unwrap();
        assert_eq!(f.class, Class::NotReady);
        assert_eq!(gets(&server).await.len(), 1);
    }

    /// Each way a sandbox can end before it runs exits non-zero at once,
    /// with its class and the API's reason.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_terminal_state_mid_wait_ends_it_with_the_reason() {
        let ended = |reason: &str, instance_reason: &str| {
            let mut s = sandbox(
                "ended",
                json!([{"replica": 0, "status": "failed", "failure_reason": instance_reason}]),
            );
            s["end_reason"] = json!(reason);
            s
        };
        let failed_instance = |reason: &str| {
            sandbox(
                "active",
                json!([{"replica": 0, "status": "failed",
                                                       "failure_reason": reason}]),
            )
        };
        for (last, class, says) in [
            (
                failed_instance("no_capacity"),
                Class::NoCapacity,
                "Replica 0 of `train` failed to start: no_capacity. No `h200:1` is free",
            ),
            (
                failed_instance("preempted"),
                Class::NotReady,
                "Replica 0 of `train` failed to start: preempted.",
            ),
            (
                ended("preempted", "preempted"),
                Class::NotReady,
                "`train` stopped before it was ready: preempted.",
            ),
            (
                ended("caller_stopped", "start_failed"),
                Class::NotReady,
                "`train` stopped before it was ready: caller_stopped.",
            ),
            (
                sandbox("stopping", one("running")),
                Class::NotReady,
                "`train` stopped before it was ready",
            ),
            (
                sandbox("failed", json!(null)),
                Class::NotReady,
                "`train` failed before any instance was created",
            ),
            (
                sandbox("active", one("stopped")),
                Class::NotReady,
                "`train`'s instance stopped before it was ready.",
            ),
        ] {
            let server = MockServer::start().await;
            reads(
                &server,
                ID,
                vec![ok(sandbox("active", one("starting"))), ok(last)],
            )
            .await;
            let api = Api::for_tests(&server.uri());
            let started = Instant::now();
            let f = wait(
                &api,
                ID,
                "train",
                &short(Duration::from_secs(30)),
                &mut Quiet,
                &mut |_| {},
            )
            .await
            .err()
            .unwrap();
            assert_eq!(f.class, class, "{says}: {}", f.message);
            assert!(f.message.starts_with(says), "{says}: {}", f.message);
            assert!(started.elapsed() < Duration::from_secs(5));
        }
    }

    /// 502s with a proxy's HTML, 503s, 429s and 500s are ridden out; the
    /// wait ends when the sandbox runs.
    #[tokio::test(flavor = "multi_thread")]
    async fn transient_errors_during_the_wait_are_ridden_out() {
        let server = MockServer::start().await;
        let envelope = |status: u16, code: &str| {
            ResponseTemplate::new(status).set_body_json(json!({
                "error": {"code": code, "message": "m", "retry_after": 0}
            }))
        };
        reads(
            &server,
            ID,
            vec![
                ok(sandbox("active", one("starting"))),
                ResponseTemplate::new(502).set_body_string("<html>bad gateway</html>"),
                envelope(503, "UNAVAILABLE"),
                envelope(429, "RATE_LIMITED"),
                envelope(500, "INTERNAL"),
                ok(sandbox("active", one("running"))),
            ],
        )
        .await;
        let api = Api::for_tests(&server.uri());
        let timing = Timing {
            ready_budget: Duration::from_secs(60),
            ..short(Duration::ZERO)
        };
        let mut lines = Vec::new();
        let mut say = |l: &str| lines.push(l.to_string());
        let mut quiet = Quiet;
        let answer = wait(&api, ID, "train", &timing, &mut quiet, &mut say);
        let answer = tokio::time::timeout(Duration::from_secs(20), answer)
            .await
            .expect("the wait ended")
            .unwrap();
        assert_eq!(answer.raw["instances"][0]["status"], "running");
        assert_eq!(gets(&server).await.len(), 6);
        assert!(
            lines.last().unwrap().starts_with("`train` is running"),
            "{lines:?}"
        );
    }

    /// One replica failing while another runs leaves a sandbox that is
    /// still billed, so the line names the stop; a quota failure is Limit.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_failed_replica_of_a_running_sandbox_names_the_stop() {
        for (reason, class) in [
            ("image_pull_failed", Class::NotReady),
            ("no_capacity", Class::NoCapacity),
            ("quota_exceeded", Class::Limit),
        ] {
            let server = MockServer::start().await;
            let mut two = sandbox(
                "active",
                json!([{"replica": 0, "status": "running"},
                       {"replica": 1, "status": "failed", "failure_reason": reason}]),
            );
            two["replicas"] = json!(2);
            reads(&server, ID, vec![ok(two)]).await;
            let f = wait_for(&server, ID, Duration::from_secs(10))
                .await
                .err()
                .unwrap();
            assert_eq!(f.class, class, "{reason}");
            assert!(
                f.message.ends_with(&format!(
                    "stop it with `hedra-cli sandbox stop --sandbox {ID}`."
                )),
                "{reason}: {}",
                f.message
            );
        }
        // An ended sandbox has nothing left to stop.
        let server = MockServer::start().await;
        let mut ended = sandbox("ended", one("stopped"));
        ended["end_reason"] = json!("caller_stopped");
        reads(&server, ID, vec![ok(ended)]).await;
        let f = wait_for(&server, ID, Duration::from_secs(10))
            .await
            .err()
            .unwrap();
        assert!(!f.message.contains("sandbox stop"), "{}", f.message);
    }

    /// A 429's `retry_after` is cut to the time left, so it cannot hold the
    /// wait past its timeout.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_429s_retry_after_does_not_outlast_the_timeout() {
        let server = MockServer::start().await;
        reads(
            &server,
            ID,
            vec![
                ok(sandbox("active", one("starting"))),
                ResponseTemplate::new(429).set_body_json(json!({
                    "error": {"code": "RATE_LIMITED", "message": "m", "retry_after": 30}
                })),
            ],
        )
        .await;
        let started = Instant::now();
        let f = wait_for(&server, ID, Duration::from_millis(500))
            .await
            .err()
            .unwrap();
        assert_eq!(f.class, Class::NotReady);
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "{:?}",
            started.elapsed()
        );
    }

    /// Ctrl-C during a wait on a name names the id the reads resolved, which
    /// a later sandbox given the same name cannot take.
    #[tokio::test(flavor = "multi_thread")]
    async fn ctrl_c_during_a_wait_on_a_name_names_the_id() {
        let server = MockServer::start().await;
        reads(
            &server,
            "train",
            vec![ok(sandbox("active", one("starting")))],
        )
        .await;
        reads(&server, ID, vec![ok(sandbox("active", one("starting")))]).await;
        let api = Api::for_tests(&server.uri());
        let f = wait(
            &api,
            "train",
            "train",
            &short(Duration::from_secs(30)),
            &mut After(Duration::from_millis(300), Sig::Term),
            &mut |_| {},
        )
        .await
        .err()
        .unwrap();
        assert_eq!(f.class, Class::Terminated);
        assert!(
            f.message
                .contains(&format!("`hedra-cli sandbox stop --sandbox {ID}`")),
            "{}",
            f.message
        );
    }

    /// A wait whose reads never answered does not claim the sandbox is
    /// still starting: its state is unknown, and the line names the cause.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_wait_that_never_read_the_sandbox_is_unavailable() {
        let server = MockServer::start().await;
        reads(
            &server,
            ID,
            vec![ResponseTemplate::new(503).set_body_json(json!({
                "error": {"code": "UNAVAILABLE", "message": "Try again.", "retry_after": 0}
            }))],
        )
        .await;
        let f = wait_for(&server, ID, Duration::from_millis(300))
            .await
            .err()
            .unwrap();
        assert_eq!(f.class, Class::Unavailable);
        assert!(
            f.message.starts_with(&format!(
                "Could not read `{ID}` in 0s (HTTP 503: Try again.)."
            )),
            "{}",
            f.message
        );
        assert!(gets(&server).await.len() > 1);
    }

    /// Once a read answered, a later outage keeps the state it saw.
    #[tokio::test(flavor = "multi_thread")]
    async fn an_outage_after_a_read_keeps_the_state_it_saw() {
        let server = MockServer::start().await;
        reads(
            &server,
            ID,
            vec![
                ok(sandbox("active", one("starting"))),
                ResponseTemplate::new(502).set_body_string("bad gateway"),
            ],
        )
        .await;
        let f = wait_for(&server, ID, Duration::from_millis(300))
            .await
            .err()
            .unwrap();
        assert_eq!(f.class, Class::NotReady);
    }

    /// A read hedra-cli cannot parse ends the wait at once, non-zero, so a
    /// wait can never poll on without seeing the sandbox's state.
    #[tokio::test(flavor = "multi_thread")]
    async fn an_answer_that_cannot_be_read_ends_the_wait_at_once() {
        let server = MockServer::start().await;
        reads(
            &server,
            ID,
            vec![ResponseTemplate::new(200).set_body_string("{\"id\": \"sandbox_x\"\n")],
        )
        .await;
        let started = Instant::now();
        let f = wait_for(&server, ID, Duration::from_secs(30))
            .await
            .err()
            .unwrap();
        assert_eq!(f.class, Class::Internal);
        assert!(started.elapsed() < Duration::from_secs(2));
        assert_eq!(gets(&server).await.len(), 1);
    }

    /// JSON strings holding escapes, a control character among them, and a
    /// status this build does not know all read as the API sent them: the
    /// wait keeps going on the unknown status and ends on `running`.
    #[tokio::test(flavor = "multi_thread")]
    async fn escapes_and_unknown_statuses_in_an_answer_are_read_as_sent() {
        let server = MockServer::start().await;
        let mut odd = sandbox("active", json!([{"replica": 0, "status": "pulling_image"}]));
        odd["image"] = json!("ghcr.io/x/y:latest\n\t\u{1b}[31m\\n");
        odd["command"] = json!(["sh", "-c", "echo \"a\\nb\"\n"]);
        let mut running = odd.clone();
        running["instances"] = one("running");
        reads(&server, ID, vec![ok(odd), ok(running)]).await;
        let answer = wait_for(&server, ID, Duration::from_secs(10))
            .await
            .unwrap();
        assert_eq!(answer.raw["command"][2], "echo \"a\\nb\"\n");
    }

    /// A name is read once; every later read asks for the id it answered.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_name_is_resolved_once_then_read_by_id() {
        let server = MockServer::start().await;
        reads(
            &server,
            "train",
            vec![ok(sandbox("active", one("starting")))],
        )
        .await;
        reads(&server, ID, vec![ok(sandbox("active", one("running")))]).await;
        wait_for(&server, "train", Duration::from_secs(10))
            .await
            .unwrap();
        assert_eq!(
            gets(&server).await,
            ["/sandboxes/train".to_string(), format!("/sandboxes/{ID}")]
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_missing_sandbox_is_not_found() {
        let server = MockServer::start().await;
        reads(
            &server,
            ID,
            vec![ResponseTemplate::new(404).set_body_json(json!({
                "error": {"code": "NOT_FOUND", "message": "Sandbox not found."}
            }))],
        )
        .await;
        let f = wait_for(&server, ID, Duration::from_secs(10))
            .await
            .err()
            .unwrap();
        assert_eq!(f.class, Class::NotFound);
        assert_eq!(gets(&server).await.len(), 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn ctrl_c_ends_the_wait_and_leaves_the_sandbox() {
        let server = MockServer::start().await;
        reads(&server, ID, vec![ok(sandbox("active", one("starting")))]).await;
        let api = Api::for_tests(&server.uri());
        let f = wait(
            &api,
            ID,
            "train",
            &short(Duration::from_secs(30)),
            &mut After(Duration::from_millis(200), Sig::Int),
            &mut |_| {},
        )
        .await
        .err()
        .unwrap();
        assert_eq!(f.class, Class::Interrupted);
        assert!(
            f.message
                .starts_with("Interrupted while waiting for `train` to run."),
            "{}",
            f.message
        );
        assert!(
            f.message.contains("sandbox stop --sandbox"),
            "{}",
            f.message
        );
        assert!(server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .all(|r| r.method.as_str() == "GET"));
    }

    async fn created_server(reads_after: Vec<ResponseTemplate>) -> MockServer {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/sandboxes"))
            .respond_with(
                ResponseTemplate::new(201).set_body_json(sandbox("creating", json!(null))),
            )
            .mount(&server)
            .await;
        reads(&server, ID, reads_after).await;
        server
    }

    fn body() -> serde_json::Value {
        json!({"name": "train", "image": "i", "gpu": "h200:1", "spot": {},
               "x_field_this_build_does_not_know": 1})
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn create_sends_the_body_as_given_under_one_key_then_waits() {
        let server = created_server(vec![
            ok(sandbox("active", one("starting"))),
            ok(sandbox("active", one("running"))),
        ])
        .await;
        let api = Api::for_tests(&server.uri());
        let mut lines = Vec::new();
        let answer = create_and_wait(
            &api,
            &body(),
            "train",
            "key-1",
            &short(Duration::from_secs(10)),
            &mut Quiet,
            &mut |l| lines.push(l.to_string()),
        )
        .await
        .unwrap();
        assert_eq!(answer.raw["instances"][0]["status"], "running");
        let posts: Vec<Request> = server
            .received_requests()
            .await
            .unwrap()
            .into_iter()
            .filter(|r| r.method.as_str() == "POST")
            .collect();
        assert_eq!(posts.len(), 1);
        let sent: serde_json::Value = serde_json::from_slice(&posts[0].body).unwrap();
        assert_eq!(sent, body());
        assert_eq!(posts[0].headers.get("idempotency-key").unwrap(), "key-1");
        assert_eq!(lines[0], "Creating `train`.");
        assert_eq!(
            lines[1],
            format!("Created `train` ({ID}); waiting for it to run.")
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn create_then_no_capacity_exits_14() {
        let server = created_server(vec![
            ok(sandbox("active", one("starting"))),
            ok(sandbox(
                "active",
                json!([{"replica": 0, "status": "failed", "failure_reason": "no_capacity"}]),
            )),
        ])
        .await;
        let api = Api::for_tests(&server.uri());
        let f = create_and_wait(
            &api,
            &body(),
            "train",
            "k",
            &short(Duration::from_secs(10)),
            &mut Quiet,
            &mut |_| {},
        )
        .await
        .err()
        .unwrap();
        assert_eq!(f.class.code(), 14);
        assert!(f.message.contains("no_capacity"), "{}", f.message);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_refused_create_does_not_wait() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/sandboxes"))
            .respond_with(ResponseTemplate::new(402).set_body_json(json!({
                "error": {"code": "INSUFFICIENT_BALANCE", "message": "m"}
            })))
            .mount(&server)
            .await;
        let api = Api::for_tests(&server.uri());
        let f = create_and_wait(
            &api,
            &body(),
            "train",
            "k",
            &short(Duration::from_secs(10)),
            &mut Quiet,
            &mut |_| {},
        )
        .await
        .err()
        .unwrap();
        assert_eq!(f.class, Class::Payment);
        assert!(gets(&server).await.is_empty());
    }

    /// A create still unanswered at the end of its retries may have made
    /// the sandbox: the line names the key that settles it on a rerun.
    #[tokio::test(flavor = "multi_thread")]
    async fn an_unsettled_create_names_its_key() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/sandboxes"))
            .respond_with(ResponseTemplate::new(503).set_body_json(json!({
                "error": {"code": "UNAVAILABLE", "message": "m", "retry_after": 0}
            })))
            .mount(&server)
            .await;
        let api = Api::for_tests(&server.uri());
        let f = create_and_wait(
            &api,
            &body(),
            "train",
            "key-9",
            &short(Duration::from_secs(10)),
            &mut Quiet,
            &mut |_| {},
        )
        .await
        .err()
        .unwrap();
        assert_eq!(f.class, Class::Unavailable);
        assert!(f.message.contains("It may exist"), "{}", f.message);
        assert!(
            f.message.ends_with("with `--idempotency-key key-9`."),
            "{}",
            f.message
        );
        assert!(gets(&server).await.is_empty());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn ctrl_c_during_the_create_says_the_sandbox_may_exist() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/sandboxes"))
            .respond_with(
                ResponseTemplate::new(201)
                    .set_body_json(sandbox("creating", json!(null)))
                    .set_delay(Duration::from_secs(30)),
            )
            .mount(&server)
            .await;
        let api = Api::for_tests(&server.uri());
        let f = create_and_wait(
            &api,
            &body(),
            "train",
            "k",
            &short(Duration::from_secs(10)),
            &mut After(Duration::from_millis(200), Sig::Int),
            &mut |_| {},
        )
        .await
        .err()
        .unwrap();
        assert_eq!(f.class, Class::Interrupted);
        assert!(f.message.contains("It may exist"), "{}", f.message);
        assert!(f.message.contains("--idempotency-key k`"), "{}", f.message);
    }

    #[test]
    fn timeouts_parse_and_are_bounded() {
        assert_eq!(parse_timeout("90").unwrap(), Duration::from_secs(90));
        assert_eq!(parse_timeout("15m").unwrap(), Duration::from_secs(900));
        assert_eq!(parse_timeout("0").unwrap(), Duration::ZERO);
        assert_eq!(parse_timeout("7d").unwrap(), MAX_TIMEOUT);
        for bad in ["8d", "-1", "1.5m", "m", "", "99999999999999999999d"] {
            assert_eq!(
                parse_timeout(bad).unwrap_err().class,
                Class::Rejected,
                "{bad}"
            );
        }
    }

    #[test]
    fn the_body_is_a_json_object_with_a_name() {
        let (body, name) = create_body(r#"{"name": "train", "image": "i"}"#).unwrap();
        assert_eq!(name, "train");
        assert_eq!(body["image"], "i");
        for bad in ["", "[]", "\"train\"", "{}", r#"{"name": 1}"#, "{"] {
            assert_eq!(
                create_body(bad).unwrap_err().class,
                Class::Rejected,
                "{bad}"
            );
        }
    }
}
