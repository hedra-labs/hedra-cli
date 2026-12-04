// SPDX-License-Identifier: Apache-2.0

//! Hand-owned `--format table` views for responses the generic renderer
//! mangles.
//!
//! This file is yours to edit — it is listed in `.fernignore`, which is
//! load-bearing rather than decorative: the generator never emits this
//! path, so the entry is the only thing stopping regeneration from
//! *deleting* the file.
//!
//! ## The problem
//!
//! `formatter::format_table_page` hands every object to `extract_items`, a
//! heuristic written for list envelopes (`{"data": [...], "next_cursor":
//! ...}`). It returns the first non-empty array it finds and the renderer
//! then prints *only* that array, discarding every sibling field. Because
//! `serde_json` is compiled without `preserve_order`, its `Map` is a
//! `BTreeMap`, so "first" means "alphabetically first".
//!
//! Eight response schemas are single resources that happen to carry an
//! array, and every one of them loses data:
//!
//! | operation                     | renders only   | drops                |
//! |-------------------------------|----------------|----------------------|
//! | `jobs get`                    | `logs`         | 10 fields            |
//! | `jobs get-status`             | `logs`         | 5 fields             |
//! | `keys create` / `keys rotate` | `scopes`       | 7 fields, incl. the  |
//! |                               |                | `credential` secret  |
//! | `billing get-usage`           | `data`         | 6 fields             |
//! | `webhooks redeliver`          | `redeliveries` | 13 fields            |
//! | `log-drains create-log-drain` | `header_names` | 15 fields            |
//! | `sandbox get` / `sandbox      | `command`      | 16 fields            |
//! | create` / `sandbox stop`      |                |                      |
//!
//! `jobs stream` fails differently. It is not hijacked — it really is a
//! list — but the list is the whole SSE run buffered into one array
//! (`--format table` is a captured call, so the executor buffers instead
//! of streaming), and it interleaves `status` frames with `log` frames.
//! The renderer unions two unrelated schemas into one header, leaving
//! most of every row empty and the status progression lost among the log
//! rows.
//!
//! ## The fix
//!
//! Three layers, each applied as `transform_response` hooks registered from
//! `custom.rs` and — like `reshape_model_list_table` — only when the
//! resolved output format is `Table`. JSON/YAML/CSV/JSONL output is
//! therefore byte-identical to before, so scripts are unaffected.
//!
//! 1. [`dehijack`] rewrites arrays so `extract_items` cannot grab them,
//!    which restores every dropped field. It deliberately leaves genuine
//!    list envelopes alone so `keys list` and friends keep their table.
//! 2. [`jobs`] additionally reshapes the job envelopes for human reading:
//!    humanised cost and duration, the error envelope surfaced, and
//!    follow-up commands after a submit.
//! 3. [`job_stream`] drops the `log` frames from a buffered `jobs stream`
//!    and renders the surviving `status` frames the way `jobs get-status`
//!    renders one. `--format json`, `--format raw` and `jobs logs` are
//!    untouched, so no way of reading the log is taken away.
//! 4. [`sandbox_list`] cuts each `sandbox ls` row to the columns a person
//!    scans for: the generic renderer flattens every field of a sandbox,
//!    its instances, billing and command included, into a row some 300
//!    columns wide.
//!
//! ## Known limitations
//!
//! Field *order* is alphabetical and cannot be changed from here — the
//! renderer walks a `BTreeMap`. Semantic ordering would require
//! hand-owning `src/formatter.rs`, which stays generator-owned by choice.
//!
//! `--query` runs on the reshaped value, not the documented response: the
//! hooks run before `emit` applies the query. So with `--format table`,
//! `sandbox get --query 'command[0]'` prints `null` where `--format json`
//! prints `"python"`, and the same holds for every group these hooks cover.
//! Use `--format json` with `--query`.

use fern_cli_sdk::error::CliError;
use serde_json::{Map, Value};

// ── Hook entry points ───────────────────────────────────────────────

/// `transform_response` hook for `["jobs", "*"]`.
///
/// One registration covers `get`, `get-status`, `stream`, `submit` and
/// all ~80 generated `submit-<model>` leaves; the operation is selected
/// from the path rather than by registering a pattern per command.
/// Operations the generic renderer already handles correctly (`list`,
/// `list-job-logs`) pass through untouched.
pub(crate) async fn jobs(value: Value, path: Vec<String>) -> Result<Value, CliError> {
    let op = path.get(1).map(String::as_str).unwrap_or_default();
    Ok(match op {
        "get" => job_result(&value),
        "get-status" => job_status(&value),
        "stream" => job_stream(&value),
        // `submit` plus every `submit-<model>` variant.
        _ if op.starts_with("submit") => job_submit(&value),
        _ => value,
    })
}

/// `transform_response` hook for the non-job resources whose single-object
/// responses are hijacked by an array field.
pub(crate) async fn defuse_arrays(value: Value, _: Vec<String>) -> Result<Value, CliError> {
    Ok(dehijack(value))
}

/// `transform_response` hook for `["sandbox", "*"]`, after the
/// de-hijacker: a single sandbox's `spot`, an object with no fields yet,
/// reads `true`.
pub(crate) async fn sandbox_spot(value: Value, _: Vec<String>) -> Result<Value, CliError> {
    Ok(spot_flag(value))
}

/// `transform_response` hook for `["sandbox", "gpus"]`.
pub(crate) async fn sandbox_gpus(value: Value, _: Vec<String>) -> Result<Value, CliError> {
    Ok(gpu_rows(value))
}

/// `transform_response` hook for `["sandbox", "ls"]`.
pub(crate) async fn sandbox_list(value: Value, _: Vec<String>) -> Result<Value, CliError> {
    Ok(sandbox_rows(value))
}

// ── Layer 1: generic de-hijacking ───────────────────────────────────

/// Rewrite `value` so `extract_items` cannot mistake it for a list.
///
/// Genuine list envelopes are returned unchanged — their array table is
/// the correct rendering and the whole point of the heuristic.
pub(crate) fn dehijack(value: Value) -> Value {
    match value {
        Value::Object(ref obj) if is_list_envelope(obj) => value,
        other => defuse(other),
    }
}

/// True when `obj` looks like a paginated list envelope: exactly one array
/// field, and every other field is pagination metadata.
///
/// Deliberately strict. Misjudging a list as a single resource only costs
/// prettiness (rows render as indexed keys); misjudging a single resource
/// as a list costs data, which is the bug being fixed.
fn is_list_envelope(obj: &Map<String, Value>) -> bool {
    let mut arrays = obj.iter().filter(|(_, v)| v.is_array());
    let Some((array_key, _)) = arrays.next() else {
        return false;
    };
    if arrays.next().is_some() {
        return false;
    }
    obj.keys().all(|key| {
        key == array_key
            || matches!(
                key.as_str(),
                "next_cursor" | "nextPageToken" | "cursor" | "has_more" | "kind"
            )
    })
}

/// Recursively replace arrays with values `extract_items` ignores.
///
/// Arrays of scalars collapse to a joined string, which is what
/// `value_to_cell` would have rendered anyway. Arrays of objects become
/// objects keyed by a 1-based index, so the renderer's own object
/// flattening turns them into `field.1.subfield` rows instead of a single
/// unreadable JSON blob.
fn defuse(value: Value) -> Value {
    match value {
        Value::Array(items) => {
            if items
                .iter()
                .all(|item| !item.is_object() && !item.is_array())
            {
                Value::String(items.iter().map(scalar_cell).collect::<Vec<_>>().join(", "))
            } else {
                let width = index_width(items.len());
                Value::Object(
                    items
                        .into_iter()
                        .enumerate()
                        .map(|(i, item)| (format!("{:0width$}", i + 1), defuse(item)))
                        .collect(),
                )
            }
        }
        Value::Object(obj) => Value::Object(
            obj.into_iter()
                .map(|(key, val)| (key, defuse(val)))
                .collect(),
        ),
        other => other,
    }
}

// ── Layer 2: job views ──────────────────────────────────────────────

/// `jobs get` — the result envelope.
fn job_result(value: &Value) -> Value {
    let Some(job) = value.as_object() else {
        return value.clone();
    };
    let mut out = Map::new();
    put(&mut out, "job", job.get("job_id"));
    put(&mut out, "status", job.get("status"));
    out.insert("model".into(), Value::String(model_label(job)));

    if let Some(cost) = job.get("cost").and_then(Value::as_f64) {
        let currency = job.get("currency").and_then(Value::as_str).unwrap_or("");
        out.insert(
            "cost".into(),
            Value::String(format!("{cost:.2} {currency}").trim_end().to_string()),
        );
    }
    if let Some(ms) = job
        .get("metrics")
        .and_then(Value::as_object)
        .and_then(|m| m.get("processing_time_ms"))
        .and_then(Value::as_i64)
    {
        out.insert("elapsed".into(), Value::String(duration(ms)));
    }
    if let Some(prompt) = job.get("prompt").and_then(Value::as_str) {
        out.insert("prompt".into(), Value::String(one_line(prompt, 96)));
    }

    if let Some(err) = job.get("error").and_then(Value::as_object) {
        let code = err.get("code").and_then(Value::as_str).unwrap_or("ERROR");
        let message = err.get("message").and_then(Value::as_str).unwrap_or("");
        out.insert("error".into(), Value::String(format!("{code}: {message}")));
        if err.get("retryable").and_then(Value::as_bool) == Some(true) {
            let after = err
                .get("retry_after")
                .and_then(Value::as_i64)
                .map(|s| format!(" (after {s}s)"))
                .unwrap_or_default();
            out.insert("error.retry".into(), Value::String(format!("yes{after}")));
        }
        if let Some(param) = err.get("param").and_then(Value::as_str) {
            out.insert("error.param".into(), Value::String(param.to_string()));
        }
        let details = err
            .get("details")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let width = index_width(details.len());
        for (i, detail) in details.iter().enumerate() {
            out.insert(
                format!("error.detail.{:0width$}", i + 1),
                Value::String(field_error(detail)),
            );
        }
    }

    insert_outputs(&mut out, job.get("outputs").and_then(Value::as_array));
    insert_logs(&mut out, job.get("logs").and_then(Value::as_array));
    Value::Object(out)
}

/// `jobs get-status` — the lightweight poll envelope.
fn job_status(value: &Value) -> Value {
    let Some(job) = value.as_object() else {
        return value.clone();
    };
    let mut out = Map::new();
    put(&mut out, "job", job.get("job_id"));
    put(&mut out, "status", job.get("status"));
    if let Some(fraction) = job.get("progress").and_then(Value::as_f64) {
        out.insert(
            "progress".into(),
            Value::String(format!("{:.0}%", fraction * 100.0)),
        );
    }
    if let Some(eta) = job.get("estimated_completion_at").and_then(Value::as_str) {
        out.insert("eta".into(), Value::String(instant(eta)));
    }
    insert_logs(&mut out, job.get("logs").and_then(Value::as_array));
    Value::Object(out)
}

/// `jobs stream` — the buffered list of SSE frames.
///
/// In every format a table can be rendered from, `jobs stream` does not
/// actually stream. `binding.rs` sets `capture_output` for anything that
/// is not `--format raw` or `--format http`, and the executor answers a
/// captured call with `buffer_streaming_response`, so the whole run
/// arrives here as one value: a JSON array of frame payloads, or a bare
/// object when a single frame arrived. Live frame-at-a-time output is
/// `--format raw`, which is emitted inside the executor and never
/// reaches a hook.
///
/// That array interleaves two unrelated schemas — `status` frames
/// (`StatusResponse`) and `log` frames (`JobLogItem`) — and the renderer
/// unions their columns, so two thirds of every row is empty padding and
/// the status progression, the only reason to watch a job, is buried in
/// it. The `event:` name that told the two apart is gone by the time the
/// payloads are buffered, so [`is_log_frame`] tells them apart by shape.
///
/// Log rows are dropped and the survivors go through [`job_status`], so
/// a streamed status row and a `jobs get-status` row are the same row.
/// No data is lost: `--format json` and `--format raw` still carry every
/// frame, and `hedra-cli jobs logs --job-id <id>` serves the same rows
/// from their own endpoint.
fn job_stream(value: &Value) -> Value {
    let Some(frames) = value.as_array() else {
        // A one-frame stream is unwrapped to a bare object upstream, and
        // an empty one is `null`.
        return match value {
            Value::Object(_) if !is_log_frame(value) => job_status(value),
            other => other.clone(),
        };
    };
    let kept: Vec<Value> = frames
        .iter()
        .filter(|frame| !is_log_frame(frame))
        .map(job_status)
        .collect();
    // Never trade a populated response for an empty screen. A conforming
    // stream opens with a `status` snapshot and ends with another, so
    // this only fires if the server stopped sending them — and showing
    // the log rows we meant to hide beats showing nothing at all.
    if kept.is_empty() {
        return value.clone();
    }
    Value::Array(kept)
}

/// True when `frame` is a `JobLogItem` rather than a `StatusResponse`.
///
/// The two schemas are disjoint in their required fields: a log row
/// carries `level`, `event` and `message`, a status frame carries
/// `job_id` and `status`. The test is deliberately on the log side —
/// anything not positively identified as a log row survives, so an
/// unrecognised future frame type is shown rather than swallowed.
fn is_log_frame(frame: &Value) -> bool {
    frame.as_object().is_some_and(|o| {
        ["level", "event", "message"]
            .iter()
            .all(|key| o.contains_key(*key))
    })
}

/// `jobs submit` and every `jobs submit-<model>` — the 202 acknowledgement.
///
/// The two URL fields are server paths (`/v3/jobs/{id}/status`), which are
/// not actionable from a shell. They are replaced by the CLI commands that
/// do the same thing.
fn job_submit(value: &Value) -> Value {
    let Some(job) = value.as_object() else {
        return value.clone();
    };
    let mut out = Map::new();
    put(&mut out, "job", job.get("job_id"));
    put(&mut out, "status", job.get("status"));
    put(&mut out, "model", job.get("model"));
    if let Some(eta) = job.get("estimated_completion_at").and_then(Value::as_str) {
        out.insert("eta".into(), Value::String(instant(eta)));
    }
    if let Some(id) = job.get("job_id").and_then(Value::as_str) {
        // `--job-id` is a flag, not a positional: the spec declares the
        // path parameter and the generator renders every parameter as a
        // flag. `hedra-cli jobs get job_...` fails with "unexpected
        // argument", so a hint that omits the flag is not runnable.
        out.insert(
            "next".into(),
            Value::String(format!("hedra-cli jobs get --job-id {id}")),
        );
        out.insert(
            "watch".into(),
            Value::String(format!("hedra-cli jobs stream --job-id {id}")),
        );
    }
    Value::Object(out)
}

// ── Layer 3: the sandbox list ───────────────────────────────────────

/// `sandbox ls` — each sandbox as `id`, `name`, `status`, `gpu`,
/// `created_at`, who created it (`created_by`) and its billing's
/// `usd_per_hour`.
///
/// Every row carries every column, null where the server sent nothing, so a
/// page in which no sandbox has a field still shows its column, empty. The
/// renderer orders the columns alphabetically (see the module docs). An
/// empty list with no further page becomes an empty array, which the
/// renderer prints as `(empty)` rather than the envelope's two keys. `get`,
/// `create` and `stop` keep the full single-sandbox view, and `--format
/// json` keeps every field.
fn sandbox_rows(mut value: Value) -> Value {
    let last_page = value.get("next_cursor").is_none_or(Value::is_null);
    let Some(Value::Array(sandboxes)) = value.get_mut("data") else {
        return value;
    };
    if sandboxes.is_empty() && last_page {
        return Value::Array(Vec::new());
    }
    for sandbox in sandboxes.iter_mut() {
        let Some(fields) = sandbox.as_object() else {
            continue;
        };
        let mut row = Map::new();
        for key in ["id", "name", "status", "gpu"] {
            let cell = fields.get(key).cloned().unwrap_or(Value::Null);
            row.insert(key.to_string(), cell);
        }
        // A spot sandbox is marked in its `gpu` cell: a column of its own
        // would stand empty in every list without one.
        if fields.get("spot").is_some_and(Value::is_object) {
            if let Some(Value::String(gpu)) = row.get_mut("gpu") {
                gpu.push_str(" (spot)");
            }
        }
        let created = match fields.get("created_at") {
            Some(Value::String(at)) => Value::String(instant(at)),
            _ => Value::Null,
        };
        row.insert("created_at".into(), created);
        let creator = creator_label(fields.get("created_by"));
        row.insert("created_by".into(), Value::String(creator));
        let price = fields
            .get("billing")
            .and_then(|b| b.get("usd_per_hour"))
            .cloned()
            .unwrap_or(Value::Null);
        row.insert("usd_per_hour".into(), price);
        *sandbox = Value::Object(row);
    }
    value
}

/// A single sandbox (`get`, `create`, `stop`) with its `spot` object as
/// `true`: the object has no fields yet, and the renderer shows an empty
/// object as nothing. A null or absent `spot`, a list and anything else pass
/// through.
fn spot_flag(mut value: Value) -> Value {
    if let Some(spot) = value.get_mut("spot").filter(|s| s.is_object()) {
        if spot.as_object().is_some_and(Map::is_empty) {
            *spot = Value::Bool(true);
        }
    }
    value
}

/// `sandbox gpus` — each model's `spot` entry as two columns beside its
/// on-demand ones, `spot_usd_per_gpu_hour` and `spot_available`, in place of
/// the five the renderer would flatten the entry into. A model with no spot
/// entry shows both empty. A list with no spot entry at all, which is what a
/// workspace without spot gets (`spot: null` on every row), shows neither
/// column, and `--format json` keeps the whole entry.
fn gpu_rows(mut value: Value) -> Value {
    let Some(Value::Array(rows)) = value.get_mut("data") else {
        return value;
    };
    if !rows
        .iter()
        .any(|row| row.get("spot").is_some_and(Value::is_object))
    {
        for row in rows.iter_mut() {
            if let Some(fields) = row.as_object_mut() {
                if fields.get("spot").is_some_and(Value::is_null) {
                    fields.remove("spot");
                }
            }
        }
        return value;
    }
    for row in rows.iter_mut() {
        let Some(fields) = row.as_object_mut() else {
            continue;
        };
        let spot = fields.remove("spot").unwrap_or(Value::Null);
        for key in ["usd_per_gpu_hour", "available"] {
            let cell = spot.get(key).cloned().unwrap_or(Value::Null);
            fields.insert(format!("spot_{key}"), cell);
        }
    }
    value
}

/// Who created a sandbox, from its `created_by` (`{email, name, kind}`):
/// the email, else the name, else `service key` for the workspace's service
/// key, else `—`, which also stands for a missing or null `created_by`, as
/// a server from before the field sends, and for a creator whose account
/// was deleted.
fn creator_label(created_by: Option<&Value>) -> String {
    let Some(Value::Object(creator)) = created_by else {
        return "—".to_string();
    };
    let text = |key: &str| {
        creator
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    if let Some(label) = text("email").or_else(|| text("name")) {
        return label;
    }
    match creator.get("kind").and_then(Value::as_str) {
        Some("service") => "service key".to_string(),
        _ => "—".to_string(),
    }
}

// ── Job field helpers ───────────────────────────────────────────────

/// `model` plus the quality level, when the model offers one.
fn model_label(job: &Map<String, Value>) -> String {
    let model = job.get("model").and_then(Value::as_str).unwrap_or_default();
    match job.get("quality").and_then(Value::as_str) {
        Some(quality) => format!("{model}  ({quality})"),
        None => model.to_string(),
    }
}

/// Emit one `outputs.N` row per output, with the asset id and the full
/// download URL on their own rows.
///
/// The URL is deliberately **not** truncated: a presigned URL that cannot
/// be copied is worse than one that wraps.
fn insert_outputs(out: &mut Map<String, Value>, outputs: Option<&Vec<Value>>) {
    let Some(outputs) = outputs.filter(|o| !o.is_empty()) else {
        return;
    };
    let width = index_width(outputs.len());
    let rows: Vec<[String; 3]> = outputs
        .iter()
        .map(|item| {
            let o = item.as_object();
            let get = |k: &str| o.and_then(|o| o.get(k));
            let dimensions = match (
                get("width").and_then(Value::as_i64),
                get("height").and_then(Value::as_i64),
            ) {
                (Some(w), Some(h)) => format!("{w}x{h}"),
                _ => String::new(),
            };
            let length = get("duration_ms")
                .and_then(Value::as_i64)
                .map(duration)
                .unwrap_or_default();
            [
                get("content_type")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                dimensions,
                length,
            ]
        })
        .collect();
    let widths = column_widths(&rows);

    for (i, item) in outputs.iter().enumerate() {
        let key = format!("outputs.{:0width$}", i + 1);
        // Nothing follows this row, so the padding is trimmed away.
        out.insert(
            key.clone(),
            Value::String(pad(&rows[i], &widths).trim_end().to_string()),
        );
        let o = item.as_object();
        if let Some(asset) = o.and_then(|o| o.get("asset_id")).and_then(Value::as_str) {
            out.insert(format!("{key}.asset"), Value::String(asset.to_string()));
        }
        let url = o
            .and_then(|o| o.get("url"))
            .and_then(Value::as_str)
            .unwrap_or("(expired)");
        out.insert(format!("{key}.url"), Value::String(url.to_string()));
    }
}

/// Emit one `logs.N` row per lifecycle event, pre-aligned into columns.
fn insert_logs(out: &mut Map<String, Value>, logs: Option<&Vec<Value>>) {
    let Some(logs) = logs.filter(|l| !l.is_empty()) else {
        return;
    };
    let width = index_width(logs.len());
    let rows: Vec<[String; 3]> = logs
        .iter()
        .map(|item| {
            let o = item.as_object();
            let get = |k: &str| o.and_then(|o| o.get(k)).and_then(Value::as_str);
            [
                get("timestamp").map(clock).unwrap_or_default(),
                get("level").unwrap_or_default().to_string(),
                get("event").unwrap_or_default().to_string(),
            ]
        })
        .collect();
    let widths = column_widths(&rows);

    for (i, item) in logs.iter().enumerate() {
        let message = item
            .as_object()
            .and_then(|o| o.get("message"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        out.insert(
            format!("logs.{:0width$}", i + 1),
            Value::String(format!(
                "{}  {}",
                pad(&rows[i], &widths),
                one_line(message, 72)
            )),
        );
    }
}

// ── Formatting primitives ───────────────────────────────────────────

/// Copy `source` into `out` under `key` when present.
fn put(out: &mut Map<String, Value>, key: &str, source: Option<&Value>) {
    if let Some(value) = source.filter(|v| !v.is_null()) {
        out.insert(key.to_string(), value.clone());
    }
}

/// Digits needed to index `len` items, so `logs.02` sorts before `logs.10`.
///
/// The renderer sorts keys as strings, so indices must be zero-padded to a
/// fixed width or the tenth row lands between the first and the second.
fn index_width(len: usize) -> usize {
    len.to_string().len()
}

/// Widest value in each column.
fn column_widths<const N: usize>(rows: &[[String; N]]) -> [usize; N] {
    let mut widths = [0usize; N];
    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            widths[i] = widths[i].max(cell.chars().count());
        }
    }
    widths
}

/// Pad every cell to its column width and join with two spaces.
///
/// The last column is padded too, because callers append a further column
/// to the result (a log's message). Callers for whom the padded row *is*
/// the final value trim it themselves — trimming here would silently
/// unalign whatever gets appended.
fn pad<const N: usize>(row: &[String; N], widths: &[usize; N]) -> String {
    row.iter()
        .enumerate()
        .map(|(i, cell)| {
            let fill = widths[i].saturating_sub(cell.chars().count());
            format!("{cell}{}", " ".repeat(fill))
        })
        .collect::<Vec<_>>()
        .join("  ")
}

/// Humanise a millisecond duration.
fn duration(ms: i64) -> String {
    if ms < 0 {
        return String::new();
    }
    let seconds = ms as f64 / 1000.0;
    if seconds < 60.0 {
        return format!("{seconds:.1}s");
    }
    let total = seconds.round() as i64;
    let (minutes, seconds) = (total / 60, total % 60);
    if minutes < 60 {
        format!("{minutes}m {seconds}s")
    } else {
        format!("{}h {}m", minutes / 60, minutes % 60)
    }
}

/// `2026-08-20T18:42:11.482913Z` → `2026-08-20 18:42:11 UTC`.
///
/// The API serves UTC instants. There is no timezone library in the build
/// graph (`chrono` is a lockfile-only dependency), so the instant is shown
/// as served and explicitly labelled rather than left silently ambiguous.
fn instant(timestamp: &str) -> String {
    let trimmed: String = timestamp.chars().take(19).collect();
    if trimmed.chars().count() < 19 {
        return timestamp.to_string();
    }
    let zulu = timestamp.ends_with('Z') || timestamp.contains("+00:00");
    format!(
        "{}{}",
        trimmed.replace('T', " "),
        if zulu { " UTC" } else { "" }
    )
}

/// `2026-08-20T18:40:02.113Z` → `18:40:02Z`, the time of day alone.
fn clock(timestamp: &str) -> String {
    let time: String = timestamp.chars().skip(11).take(8).collect();
    if time.chars().count() < 8 {
        return timestamp.to_string();
    }
    let suffix = if timestamp.ends_with('Z') || timestamp.contains("+00:00") {
        "Z"
    } else {
        ""
    };
    format!("{time}{suffix}")
}

/// Collapse whitespace onto one line and clip to `limit` characters.
///
/// The key/value renderer writes one line per field, so an embedded
/// newline would break the column alignment of every following row.
fn one_line(text: &str, limit: usize) -> String {
    let squeezed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if squeezed.chars().count() <= limit {
        return squeezed;
    }
    let clipped: String = squeezed.chars().take(limit.saturating_sub(1)).collect();
    format!("{clipped}…")
}

/// Render one `FieldError` as `param: message`.
fn field_error(detail: &Value) -> String {
    let o = detail.as_object();
    let get = |k: &str| o.and_then(|o| o.get(k)).and_then(Value::as_str);
    match (get("param"), get("message")) {
        (Some(param), Some(message)) => format!("{param}: {message}"),
        (None, Some(message)) => message.to_string(),
        _ => scalar_cell(detail),
    }
}

/// Render a scalar the way the generic renderer's `value_to_cell` would.
fn scalar_cell(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fern_cli_sdk::formatter::{format_value, OutputFormat};
    use serde_json::json;

    /// Render through the real table formatter, which is what the user
    /// actually sees. Asserting on the reshaped `Value` alone would not
    /// catch the `BTreeMap` key ordering that motivated the zero-padded
    /// indices.
    fn render(value: &Value) -> String {
        format_value(value, &OutputFormat::Table)
    }

    fn field(rendered: &str, key: &str) -> Option<String> {
        rendered.lines().find_map(|line| {
            let (found, rest) = line.split_once("  ")?;
            (found.trim_end() == key).then(|| rest.trim().to_string())
        })
    }

    fn completed_job() -> Value {
        json!({
            "job_id": "job_01JQ8ZK",
            "model": "kling-26-pro",
            "quality": "pro",
            "status": "COMPLETED",
            "prompt": "A slow dolly-in on an astronaut cat",
            "outputs": [{
                "status": "COMPLETED",
                "asset_id": "asset_01JQ8ZM",
                "url": "https://storage.hedra.com/out.mp4?sig=abc",
                "content_type": "video/mp4",
                "width": 1920, "height": 1080, "duration_ms": 5000, "fps": 24
            }],
            "metrics": { "processing_time_ms": 84213 },
            "error": null,
            "logs": [
                {"id": 1, "timestamp": "2026-08-20T18:40:02.113Z", "level": "INFO",
                 "event": "queued", "message": "Job accepted and queued",
                 "source": "hedra", "data": {}},
                {"id": 2, "timestamp": "2026-08-20T18:41:46.327Z", "level": "INFO",
                 "event": "completed", "message": "Generation completed",
                 "source": "hedra", "data": {"outputs": 1}}
            ],
            "cost": 0.42,
            "currency": "USD"
        })
    }

    // ── The bug being fixed ─────────────────────────────────────────

    #[test]
    fn untransformed_job_result_renders_only_its_logs() {
        // Guards the premise: without the hook the renderer picks `logs`
        // (alphabetically first non-empty array) and drops everything
        // else. If this ever fails, the generic renderer was fixed
        // upstream and this module can be reconsidered.
        let rendered = render(&completed_job());
        assert!(rendered.contains("Job accepted and queued"));
        assert!(!rendered.contains("job_01JQ8ZK"));
        assert!(!rendered.contains("COMPLETED"));
        assert!(!rendered.contains("storage.hedra.com"));
    }

    #[test]
    fn job_result_keeps_every_field_the_renderer_dropped() {
        let rendered = render(&job_result(&completed_job()));
        assert_eq!(field(&rendered, "job").as_deref(), Some("job_01JQ8ZK"));
        assert_eq!(field(&rendered, "status").as_deref(), Some("COMPLETED"));
        assert_eq!(
            field(&rendered, "model").as_deref(),
            Some("kling-26-pro  (pro)")
        );
        assert_eq!(field(&rendered, "cost").as_deref(), Some("0.42 USD"));
        assert_eq!(field(&rendered, "elapsed").as_deref(), Some("1m 24s"));
        assert_eq!(
            field(&rendered, "prompt").as_deref(),
            Some("A slow dolly-in on an astronaut cat")
        );
        // Logs survive too — the fix adds fields, it does not trade one
        // set of dropped data for another.
        assert!(rendered.contains("Job accepted and queued"));
        assert!(rendered.contains("Generation completed"));
    }

    #[test]
    fn output_url_is_never_truncated() {
        // A presigned URL that cannot be copied is worse than one that
        // wraps, so the URL gets its own untruncated row.
        let rendered = render(&job_result(&completed_job()));
        assert_eq!(
            field(&rendered, "outputs.1.url").as_deref(),
            Some("https://storage.hedra.com/out.mp4?sig=abc")
        );
        assert_eq!(
            field(&rendered, "outputs.1.asset").as_deref(),
            Some("asset_01JQ8ZM")
        );
        assert_eq!(
            field(&rendered, "outputs.1").as_deref(),
            Some("video/mp4  1920x1080  5.0s")
        );
    }

    #[test]
    fn expired_output_says_so_rather_than_vanishing() {
        let mut job = completed_job();
        job["outputs"][0]["url"] = Value::Null;
        let rendered = render(&job_result(&job));
        assert_eq!(
            field(&rendered, "outputs.1.url").as_deref(),
            Some("(expired)")
        );
    }

    // ── Failure is the case that mattered most ──────────────────────

    #[test]
    fn failed_job_surfaces_the_error_envelope() {
        let mut job = completed_job();
        job["status"] = json!("FAILED");
        job["outputs"] = json!([]);
        job["metrics"] = Value::Null;
        job["error"] = json!({
            "code": "PROVIDER_ERROR",
            "message": "Upstream model returned 503 after 3 attempts",
            "retryable": true,
            "retry_after": 30,
            "param": "input.duration",
            "details": [
                {"param": "input.duration", "message": "must be <= 10"},
                {"param": "input.fps", "message": "unsupported value"}
            ]
        });
        let rendered = render(&job_result(&job));
        assert_eq!(field(&rendered, "status").as_deref(), Some("FAILED"));
        assert_eq!(
            field(&rendered, "error").as_deref(),
            Some("PROVIDER_ERROR: Upstream model returned 503 after 3 attempts")
        );
        assert_eq!(
            field(&rendered, "error.retry").as_deref(),
            Some("yes (after 30s)")
        );
        assert_eq!(
            field(&rendered, "error.param").as_deref(),
            Some("input.duration")
        );
        assert_eq!(
            field(&rendered, "error.detail.1").as_deref(),
            Some("input.duration: must be <= 10")
        );
        assert_eq!(
            field(&rendered, "error.detail.2").as_deref(),
            Some("input.fps: unsupported value")
        );
    }

    #[test]
    fn queued_job_omits_fields_it_has_no_value_for() {
        let mut job = completed_job();
        job["status"] = json!("IN_QUEUE");
        job["outputs"] = json!([]);
        job["metrics"] = Value::Null;
        job["cost"] = Value::Null;
        job["currency"] = Value::Null;
        let rendered = render(&job_result(&job));
        assert_eq!(field(&rendered, "status").as_deref(), Some("IN_QUEUE"));
        // Absent rather than blank: an empty `cost` row reads as "free".
        assert!(field(&rendered, "cost").is_none());
        assert!(field(&rendered, "elapsed").is_none());
        assert!(field(&rendered, "outputs.1").is_none());
    }

    #[test]
    fn job_without_logs_still_renders_the_summary() {
        let mut job = completed_job();
        job.as_object_mut().unwrap().remove("logs");
        let rendered = render(&job_result(&job));
        assert_eq!(field(&rendered, "job").as_deref(), Some("job_01JQ8ZK"));
        assert_eq!(
            field(&rendered, "outputs.1.asset").as_deref(),
            Some("asset_01JQ8ZM")
        );
    }

    #[test]
    fn log_messages_line_up_in_a_column() {
        // Regression: `pad` used to trim its own trailing whitespace,
        // which stripped the padding off the last column it produced —
        // so the appended message started at a different offset on every
        // row, in exactly the rows whose event names differed in length.
        let mut job = completed_job();
        job["logs"] = json!([
            {"id": 1, "timestamp": "2026-08-20T18:40:02.113Z", "level": "INFO",
             "event": "queued", "message": "first", "source": "hedra", "data": {}},
            {"id": 2, "timestamp": "2026-08-20T18:41:46.327Z", "level": "ERROR",
             "event": "completed", "message": "second", "source": "hedra", "data": {}}
        ]);
        let rendered = render(&job_result(&job));
        let offsets: Vec<usize> = ["first", "second"]
            .iter()
            .map(|needle| {
                let line = rendered
                    .lines()
                    .find(|l| l.contains(needle))
                    .expect("message row present");
                line.find(needle).unwrap()
            })
            .collect();
        assert_eq!(
            offsets[0], offsets[1],
            "messages start at different columns:\n{rendered}"
        );
    }

    // ── Key ordering ────────────────────────────────────────────────

    #[test]
    fn tenth_log_sorts_after_the_second() {
        // The renderer sorts keys as strings, so unpadded indices would
        // order 1, 10, 11, 2, ... — the events would read out of sequence.
        let logs: Vec<Value> = (1..=12)
            .map(|i| {
                json!({
                    "id": i,
                    "timestamp": format!("2026-08-20T18:{:02}:00.000Z", 40 + i),
                    "level": "INFO", "event": "progress",
                    "message": format!("step {i}"), "source": "hedra", "data": {}
                })
            })
            .collect();
        let mut job = completed_job();
        job["logs"] = Value::Array(logs);

        let rendered = render(&job_result(&job));
        let order: Vec<usize> = rendered
            .lines()
            .filter_map(|l| l.split_once("  "))
            .filter_map(|(k, _)| k.trim_end().strip_prefix("logs.")?.parse().ok())
            .collect();
        assert_eq!(order, (1..=12).collect::<Vec<usize>>());
    }

    // ── Submit ──────────────────────────────────────────────────────

    #[test]
    fn submit_replaces_server_paths_with_runnable_commands() {
        let ack = json!({
            "job_id": "job_01JQ8ZK",
            "model": "kling-26-pro",
            "status": "IN_QUEUE",
            "status_url": "/v3/jobs/job_01JQ8ZK/status",
            "result_url": "/v3/jobs/job_01JQ8ZK",
            "estimated_completion_at": "2026-08-20T18:42:11.482913Z"
        });
        let rendered = render(&job_submit(&ack));
        assert_eq!(
            field(&rendered, "next").as_deref(),
            Some("hedra-cli jobs get --job-id job_01JQ8ZK")
        );
        assert_eq!(
            field(&rendered, "watch").as_deref(),
            Some("hedra-cli jobs stream --job-id job_01JQ8ZK")
        );
        assert_eq!(
            field(&rendered, "eta").as_deref(),
            Some("2026-08-20 18:42:11 UTC")
        );
        // The bare server paths are gone — they were not runnable.
        assert!(!rendered.contains("/v3/jobs"));
    }

    #[test]
    fn submit_without_an_estimate_omits_the_eta() {
        let ack = json!({
            "job_id": "job_01JQ8ZK", "model": "flux-dev", "status": "IN_QUEUE",
            "status_url": "/v3/jobs/job_01JQ8ZK/status",
            "result_url": "/v3/jobs/job_01JQ8ZK",
            "estimated_completion_at": Value::Null
        });
        let rendered = render(&job_submit(&ack));
        assert!(field(&rendered, "eta").is_none());
        assert_eq!(field(&rendered, "model").as_deref(), Some("flux-dev"));
    }

    // ── Status ──────────────────────────────────────────────────────

    #[test]
    fn status_renders_progress_as_a_percentage() {
        // The API sends a 0..1 fraction, which reads as a rounding error
        // when printed raw.
        let status = json!({
            "job_id": "job_01JQ8ZK",
            "status": "IN_PROGRESS",
            "progress": 0.5,
            "estimated_completion_at": "2026-08-20T18:42:11Z",
            "logs": [{"id": 1, "timestamp": "2026-08-20T18:40:02.113Z",
                      "level": "INFO", "event": "started",
                      "message": "Generation started", "source": "hedra", "data": {}}]
        });
        let rendered = render(&job_status(&status));
        assert_eq!(field(&rendered, "progress").as_deref(), Some("50%"));
        assert_eq!(field(&rendered, "status").as_deref(), Some("IN_PROGRESS"));
        assert!(rendered.contains("Generation started"));
    }

    // ── Stream ────────────────────────────────────────────────────

    /// What the executor hands the hook for `jobs stream`: the whole SSE
    /// run buffered into one array, `status` frames interleaved with
    /// `log` frames, the `event:` names already discarded.
    fn buffered_stream() -> Value {
        json!([
            {"job_id": "job_01JQ8ZK", "status": "QUEUED", "progress": Value::Null},
            {"id": 1, "timestamp": "2026-08-20T18:40:02.113Z", "level": "INFO",
             "event": "queued", "message": "Job accepted and queued",
             "source": "hedra", "data": {}},
            {"job_id": "job_01JQ8ZK", "status": "IN_PROGRESS", "progress": 0.25},
            {"id": 2, "timestamp": "2026-08-20T18:40:59.004Z", "level": "WARNING",
             "event": "retry", "message": "Transient upstream error, retrying",
             "source": "worker", "data": {"attempt": 2}},
            {"job_id": "job_01JQ8ZK", "status": "COMPLETED", "progress": 1.0}
        ])
    }

    #[test]
    fn untransformed_stream_unions_two_schemas_into_one_header() {
        // Guards the premise. Without the hook the renderer builds one
        // header out of `StatusResponse` and `JobLogItem` together, so
        // every row carries the other schema's columns as empty padding.
        let rendered = render(&buffered_stream());
        let header = rendered.lines().next().unwrap();
        for column in ["job_id", "status", "progress", "level", "message", "source"] {
            assert!(
                header.contains(column),
                "premise changed: {column} missing from {header:?}"
            );
        }
    }

    #[test]
    fn stream_drops_the_log_frames() {
        let rendered = render(&job_stream(&buffered_stream()));
        assert!(!rendered.contains("Job accepted and queued"), "{rendered}");
        assert!(
            !rendered.contains("Transient upstream error, retrying"),
            "{rendered}"
        );
        let header = rendered.lines().next().unwrap();
        for column in ["level", "message", "source"] {
            assert!(
                !header.contains(column),
                "{column} column survived: {header:?}"
            );
        }
    }

    #[test]
    fn stream_keeps_every_status_frame_in_arrival_order() {
        // Array *rows* keep their order (only object keys are sorted), so
        // the progression is the one thing the table can show honestly.
        let rendered = render(&job_stream(&buffered_stream()));
        let queued = rendered.find("QUEUED").expect("QUEUED missing");
        let running = rendered.find("IN_PROGRESS").expect("IN_PROGRESS missing");
        let done = rendered.find("COMPLETED").expect("COMPLETED missing");
        assert!(queued < running && running < done, "{rendered}");
    }

    #[test]
    fn streamed_status_rows_render_like_get_status() {
        // Same schema, same view — a streamed row and a polled row must
        // not drift into two renderings of one `StatusResponse`.
        let rendered = render(&job_stream(&buffered_stream()));
        let header = rendered.lines().next().unwrap();
        assert!(header.contains("job"), "{header:?}");
        assert!(header.contains("progress"), "{header:?}");
        assert!(
            rendered.contains("25%"),
            "progress not humanised: {rendered}"
        );
    }

    #[test]
    fn a_single_frame_stream_is_still_a_status_view() {
        // `buffer_streaming_response` unwraps a lone event to a bare
        // object rather than a one-element array.
        let lone = json!({"job_id": "job_01JQ8ZK", "status": "COMPLETED", "progress": 1.0});
        let rendered = render(&job_stream(&lone));
        assert_eq!(field(&rendered, "status").as_deref(), Some("COMPLETED"));
        assert_eq!(field(&rendered, "progress").as_deref(), Some("100%"));
    }

    #[test]
    fn a_log_only_stream_is_shown_rather_than_blanked() {
        // Unreachable against a conforming server, which always opens
        // with a status snapshot. If one ever stops, the user sees the
        // frames that did arrive instead of an empty screen.
        let logs_only = json!([
            {"id": 1, "timestamp": "2026-08-20T18:40:02.113Z", "level": "INFO",
             "event": "queued", "message": "Job accepted and queued",
             "source": "hedra", "data": {}}
        ]);
        assert_eq!(job_stream(&logs_only), logs_only);
    }

    #[test]
    fn an_empty_stream_stays_empty() {
        assert_eq!(job_stream(&Value::Null), Value::Null);
    }

    #[test]
    fn an_unrecognised_frame_type_is_not_swallowed() {
        // The filter tests for a log row, not against a status row, so a
        // frame type the API adds later still reaches the user.
        let future = json!([
            {"job_id": "job_01JQ8ZK", "status": "IN_PROGRESS", "progress": 0.5},
            {"job_id": "job_01JQ8ZK", "heartbeat_at": "2026-08-20T18:41:00Z"}
        ]);
        assert_eq!(job_stream(&future).as_array().map(Vec::len), Some(2));
    }

    #[tokio::test]
    async fn stream_takes_the_stream_view_through_the_hook() {
        let path = vec!["jobs".to_string(), "stream".to_string()];
        let out = jobs(buffered_stream(), path).await.unwrap();
        assert_eq!(out.as_array().map(Vec::len), Some(3), "{out}");
    }

    // ── Pass-through ────────────────────────────────────────────────

    #[tokio::test]
    async fn jobs_list_is_left_to_the_generic_renderer() {
        let list = json!({
            "data": [{"job_id": "job_a", "model": "flux-dev", "status": "COMPLETED",
                      "created_at": "2026-08-20T18:40:02.113Z"}],
            "next_cursor": Value::Null
        });
        let path = vec!["jobs".to_string(), "list".to_string()];
        assert_eq!(jobs(list.clone(), path).await.unwrap(), list);
    }

    #[tokio::test]
    async fn every_submit_model_variant_takes_the_submit_view() {
        let ack = json!({
            "job_id": "job_01JQ8ZK", "model": "gpt-image-2", "status": "IN_QUEUE",
            "status_url": "/v3/jobs/job_01JQ8ZK/status",
            "result_url": "/v3/jobs/job_01JQ8ZK"
        });
        for op in ["submit", "submit-gpt-image-2", "submit-kling-26-pro"] {
            let path = vec!["jobs".to_string(), op.to_string()];
            let out = jobs(ack.clone(), path).await.unwrap();
            assert_eq!(
                out.get("next").and_then(Value::as_str),
                Some("hedra-cli jobs get --job-id job_01JQ8ZK"),
                "{op} did not take the submit view"
            );
        }
    }

    // ── Layer 1: de-hijacking ───────────────────────────────────────

    #[test]
    fn keys_create_stops_dropping_the_credential() {
        // The worst instance of the bug: `scopes` sorts first, so the one
        // field that can never be retrieved again was the one discarded.
        let created = json!({
            "key_id": "key_01JQ8ZK",
            "credential": "key_01JQ8ZK:sk-live-9f2c",
            "kind": "secret",
            "name": "ci",
            "scopes": ["jobs:write", "jobs:read"],
            "workspace_id": "ws_01JQ8ZK",
            "expires_at": Value::Null,
            "created_at": "2026-08-20T18:40:02.113Z"
        });
        assert!(!render(&created).contains("sk-live-9f2c"));

        let rendered = render(&dehijack(created));
        assert_eq!(
            field(&rendered, "credential").as_deref(),
            Some("key_01JQ8ZK:sk-live-9f2c")
        );
        // Scalar arrays read better joined than as indexed rows.
        assert_eq!(
            field(&rendered, "scopes").as_deref(),
            Some("jobs:write, jobs:read")
        );
    }

    #[test]
    fn arrays_of_objects_become_indexed_rows() {
        let redelivery = json!({
            "job_id": "job_a",
            "status": "delivered",
            "attempts": 3,
            "webhook_url": "https://example.test/hook",
            "redeliveries": [
                {"attempt": 1, "response_status": 500},
                {"attempt": 2, "response_status": 200}
            ]
        });
        let rendered = render(&dehijack(redelivery));
        assert_eq!(
            field(&rendered, "webhook_url").as_deref(),
            Some("https://example.test/hook")
        );
        assert_eq!(
            field(&rendered, "redeliveries.1.attempt").as_deref(),
            Some("1")
        );
        assert_eq!(
            field(&rendered, "redeliveries.2.response_status").as_deref(),
            Some("200")
        );
    }

    #[test]
    fn genuine_list_envelopes_are_left_alone() {
        // `keys list` is the shape the heuristic was written for; its
        // array table is correct and must survive.
        let list = json!({
            "data": [{"key_id": "key_a", "name": "ci"}],
            "next_cursor": Value::Null
        });
        assert_eq!(dehijack(list.clone()), list);
    }

    #[test]
    fn a_single_resource_with_a_data_array_is_not_a_list() {
        // `billing get-usage` carries a `data` array *and* six summary
        // fields, so it is not a list envelope however much it looks like
        // one at a glance.
        let usage = json!({
            "start": "2026-08-01", "end": "2026-08-20", "group_by": "model",
            "total_jobs": 412, "total_spent": 93.4, "currency": "USD",
            "data": [{"model": "flux-dev", "jobs": 12, "spent": 1.2}]
        });
        assert!(!render(&usage).contains("93.4"));

        let rendered = render(&dehijack(usage));
        assert_eq!(field(&rendered, "total_spent").as_deref(), Some("93.4"));
        assert_eq!(field(&rendered, "total_jobs").as_deref(), Some("412"));
        assert_eq!(
            field(&rendered, "data.1.model").as_deref(),
            Some("flux-dev")
        );
    }

    #[test]
    fn empty_arrays_do_not_produce_phantom_rows() {
        let drain = json!({
            "id": "ld_01", "name": "siem", "enabled": true,
            "header_names": [], "batch_size": 100
        });
        let rendered = render(&dehijack(drain));
        assert_eq!(field(&rendered, "name").as_deref(), Some("siem"));
        assert_eq!(field(&rendered, "batch_size").as_deref(), Some("100"));
    }

    // ── Primitives ──────────────────────────────────────────────────

    #[test]
    fn durations_scale_with_magnitude() {
        assert_eq!(duration(0), "0.0s");
        assert_eq!(duration(5000), "5.0s");
        assert_eq!(duration(59_900), "59.9s");
        assert_eq!(duration(84_213), "1m 24s");
        assert_eq!(duration(3_600_000), "1h 0m");
        assert_eq!(duration(7_265_000), "2h 1m");
    }

    #[test]
    fn timestamps_are_labelled_not_silently_ambiguous() {
        assert_eq!(
            instant("2026-08-20T18:42:11.482913Z"),
            "2026-08-20 18:42:11 UTC"
        );
        assert_eq!(
            instant("2026-08-20T18:42:11+00:00"),
            "2026-08-20 18:42:11 UTC"
        );
        // An offset we cannot convert is passed through rather than
        // mislabelled as UTC.
        assert_eq!(instant("2026-08-20T18:42:11+02:00"), "2026-08-20 18:42:11");
        assert_eq!(instant("garbage"), "garbage");
        assert_eq!(clock("2026-08-20T18:40:02.113Z"), "18:40:02Z");
        assert_eq!(clock("nope"), "nope");
    }

    #[test]
    fn multiline_text_is_flattened_so_alignment_survives() {
        // A prompt with a newline would otherwise start a row the
        // renderer never padded, shifting every column after it.
        let flattened = one_line("first line\nsecond\tline", 96);
        assert_eq!(flattened, "first line second line");
        assert!(!flattened.contains('\n'));
        assert_eq!(one_line("abcdef", 4), "abc…");
    }

    #[test]
    fn multibyte_text_clips_on_char_boundaries() {
        // Byte-slicing "日本語テキスト" here would panic.
        assert_eq!(one_line("日本語テキスト", 4), "日本語…");
    }

    // ── The sandbox list ────────────────────────────────────────────

    fn listed_sandbox() -> Value {
        json!({
            "id": "sandbox_3f2504e0-4f89-41d3-9a0c-0305e82c3301",
            "name": "train", "gpu": "rtx4090:1", "gpu_model": "rtx4090", "replicas": 1,
            "status": "active", "end_reason": null,
            "created_at": "2026-11-03T12:00:00.123456Z", "started_at": null,
            "env_keys": ["HF_TOKEN"], "command": ["python", "train.py"],
            "instances": [{"replica": 0, "status": "running"}], "url": null,
            "billing": {"usd_per_hour": 1.0, "paid_usd": 0.75, "settled": false},
        })
    }

    #[test]
    fn sandbox_ls_shows_one_narrow_row_per_sandbox() {
        let list = json!({"data": [listed_sandbox()], "next_cursor": null});
        let rendered = render(&sandbox_rows(dehijack(list)));
        let mut lines = rendered.lines();
        let header: Vec<&str> = lines.next().unwrap().split_whitespace().collect();
        assert_eq!(
            header,
            [
                "created_at",
                "created_by",
                "gpu",
                "id",
                "name",
                "status",
                "usd_per_hour"
            ]
        );
        let _ = lines.next();
        let row: Vec<&str> = lines
            .next()
            .unwrap()
            .split("  ")
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .collect();
        assert_eq!(
            row,
            [
                "2026-11-03 12:00:00 UTC",
                "—",
                "rtx4090:1",
                "sandbox_3f2504e0-4f89-41d3-9a0c-0305e82c3301",
                "train",
                "active",
                "1.0"
            ]
        );
        assert_eq!(lines.next(), None);
        assert!(!rendered.contains("HF_TOKEN") && !rendered.contains("paid_usd"));
    }

    #[test]
    fn sandbox_ls_marks_a_spot_sandbox_in_its_gpu_cell() {
        let mut spot = listed_sandbox();
        spot["spot"] = json!({});
        let mut on_demand = listed_sandbox();
        on_demand["spot"] = Value::Null;
        let rows = sandbox_rows(json!({"data": [spot, on_demand, listed_sandbox()],
                                       "next_cursor": null}));
        assert_eq!(rows["data"][0]["gpu"], "rtx4090:1 (spot)");
        assert_eq!(rows["data"][1]["gpu"], "rtx4090:1");
        assert_eq!(rows["data"][2]["gpu"], "rtx4090:1");
        assert!(rows["data"][0].get("spot").is_none());
    }

    #[test]
    fn a_single_spot_sandbox_reads_spot_true() {
        let mut sandbox = listed_sandbox();
        sandbox["spot"] = json!({});
        assert_eq!(spot_flag(sandbox.clone())["spot"], true);
        let rendered = render(&spot_flag(dehijack(sandbox.clone())));
        assert_eq!(field(&rendered, "spot").as_deref(), Some("true"));
        sandbox["spot"] = Value::Null;
        assert_eq!(spot_flag(sandbox.clone()), sandbox);
        // A later API's options stay as they came.
        sandbox["spot"] = json!({"max_usd_per_gpu_hour": 3.0});
        assert_eq!(spot_flag(sandbox.clone()), sandbox);
        assert_eq!(spot_flag(listed_sandbox()), listed_sandbox());
    }

    #[test]
    fn sandbox_gpus_shows_the_spot_price_and_availability_beside_on_demand() {
        let list = json!({"data": [
            {"gpu_model": "b300", "usd_per_gpu_hour": 8.25, "available": false,
             "spot": {"usd_per_gpu_hour": 4.125, "available": true, "gpu_counts": [1],
                      "internet": false, "secrets_supported": true}},
            {"gpu_model": "h100", "usd_per_gpu_hour": 2.5, "available": true, "spot": null},
        ]});
        let rows = gpu_rows(list);
        assert_eq!(
            rows["data"][0],
            json!({"gpu_model": "b300", "usd_per_gpu_hour": 8.25, "available": false,
                   "spot_usd_per_gpu_hour": 4.125, "spot_available": true})
        );
        assert_eq!(
            rows["data"][1],
            json!({"gpu_model": "h100", "usd_per_gpu_hour": 2.5, "available": true,
                   "spot_usd_per_gpu_hour": null, "spot_available": null})
        );
        let rendered = render(&rows);
        assert!(rendered.contains("spot_usd_per_gpu_hour"), "{rendered}");
        assert!(rendered.contains("4.125"), "{rendered}");
    }

    #[test]
    fn sandbox_gpus_from_an_api_without_spot_passes_through() {
        let list = json!({"data": [
            {"gpu_model": "h100", "usd_per_gpu_hour": 2.5, "available": true},
        ]});
        assert_eq!(gpu_rows(list.clone()), list);
    }

    #[test]
    fn sandbox_gpus_for_a_workspace_without_spot_shows_no_spot_columns() {
        let list = json!({"data": [
            {"gpu_model": "h100", "usd_per_gpu_hour": 2.5, "available": true, "spot": null},
            {"gpu_model": "b300", "usd_per_gpu_hour": 8.25, "available": false, "spot": null},
        ]});
        let rows = gpu_rows(list);
        assert_eq!(
            rows["data"],
            json!([
                {"gpu_model": "h100", "usd_per_gpu_hour": 2.5, "available": true},
                {"gpu_model": "b300", "usd_per_gpu_hour": 8.25, "available": false},
            ])
        );
        assert!(!render(&rows).contains("spot"));
    }

    #[test]
    fn sandbox_ls_keeps_every_column_when_fields_are_missing_or_null() {
        let bare = json!({"id": "sandbox_1", "name": "a", "created_at": null, "billing": null});
        let list = json!({"data": [bare], "next_cursor": null});
        let rows = sandbox_rows(list);
        assert_eq!(
            rows["data"][0],
            json!({"id": "sandbox_1", "name": "a", "status": null, "gpu": null,
                   "created_at": null, "created_by": "—", "usd_per_hour": null})
        );
        let header = render(&rows).lines().next().unwrap().to_string();
        assert_eq!(
            header.split_whitespace().collect::<Vec<_>>(),
            [
                "created_at",
                "created_by",
                "gpu",
                "id",
                "name",
                "status",
                "usd_per_hour"
            ]
        );
    }

    #[test]
    fn an_empty_sandbox_list_and_other_shapes_pass_through() {
        let empty = json!({"data": [], "next_cursor": null});
        assert_eq!(render(&sandbox_rows(dehijack(empty))), "(empty)\n");
        let more = json!({"data": [], "next_cursor": "c1"});
        assert_eq!(sandbox_rows(more.clone()), more);
        let single = listed_sandbox();
        assert_eq!(sandbox_rows(single.clone()), single);
    }

    #[test]
    fn sandbox_ls_names_each_creator() {
        let creators = [
            json!({"email": "ada@example.com", "name": "Ada Lovelace", "kind": "personal"}),
            json!({"email": null, "name": "Grace Hopper", "kind": "personal"}),
            json!({"email": null, "name": null, "kind": "service"}),
            json!({"email": null, "name": null, "kind": "personal"}),
            Value::Null,
        ];
        let mut sandboxes: Vec<Value> = creators
            .iter()
            .map(|creator| {
                let mut sandbox = listed_sandbox();
                sandbox["created_by"] = creator.clone();
                sandbox
            })
            .collect();
        // A server from before `created_by` sends no such field.
        sandboxes.push(listed_sandbox());
        let rows = sandbox_rows(json!({"data": sandboxes, "next_cursor": null}));
        let labels: Vec<&str> = rows["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["created_by"].as_str().unwrap())
            .collect();
        assert_eq!(
            labels,
            [
                "ada@example.com",
                "Grace Hopper",
                "service key",
                "—",
                "—",
                "—"
            ]
        );
    }
}
