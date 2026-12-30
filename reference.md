# Hedra API v3 CLI Reference

Full command reference for `hedra-cli`.

## Commands

- [`hedra-cli billing`](#hedra-cli-billing)
- [`hedra-cli files`](#hedra-cli-files)
- [`hedra-cli jobs`](#hedra-cli-jobs)
- [`hedra-cli keys`](#hedra-cli-keys)
- [`hedra-cli log-drains`](#hedra-cli-log-drains)
- [`hedra-cli models`](#hedra-cli-models)
- [`hedra-cli run-a-model`](#hedra-cli-run-a-model)
- [`hedra-cli sandbox`](#hedra-cli-sandbox)
- [`hedra-cli sandbox env`](#hedra-cli-sandbox-env)
- [`hedra-cli sandbox secrets`](#hedra-cli-sandbox-secrets)
- [`hedra-cli tokens`](#hedra-cli-tokens)
- [`hedra-cli webhooks`](#hedra-cli-webhooks)

---

### `hedra-cli billing`

#### `hedra-cli billing get-balance`

Get Balance

`GET /balance`

#### `hedra-cli billing get-usage`

Get Usage

`GET /usage`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--start` | `string` | No | Window start (inclusive, ISO-8601); defaults to 7 days before `end`. Bounds job and sandbox creation time. |
| `--end` | `string` | No | Window end (exclusive, ISO-8601); defaults to now. The window is capped at 90 days. |
| `--group-by` | `UsageGroupBy` | No | One summary row (`total`), one per UTC day (`day`), or one per model (`model`). |
| `--members` | `boolean` | No | With `true`, the default, the spend of everyone in the workspace the credential bills, the one `GET /v3/balance` reports, whoever submitted the job or created the sandbox, and `members` breaks it down per member, naming each by email and name; with `false`, only your own spend, in every workspace. Any credential holding `usage:read` may pass either. |

#### `hedra-cli billing list-discounts`

The negotiated discounts the workspace the key bills is charged under
now. `POST /v3/models/{model}/estimate` and every charge for these models
already reflect them; `GET /v3/models` shows list prices.

`GET /discounts`

#### `hedra-cli billing list-transactions`

Every movement of the API wallet's balance, newest first: funds added,
jobs charged, charges refunded, and corrections. Chat requests are summed
into one `llm_usage` row per model per UTC day. A GPU sandbox's charges
and refunds are summed into one `sandbox_usage` row. Scoped to the workspace the
credential bills, the same one `GET /v3/balance` reports, so an
`llm_usage` row sums every member's requests.

`GET /transactions`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `integer` | No | Maximum items per page. |
| `--cursor` | `string` | No | Opaque cursor from the previous page's `next_cursor`; omit for the first page. |

---

### `hedra-cli files`

#### `hedra-cli files upload`

Store a file and return a short-lived URL to pass in a model's `input`.

Free, and available on an empty API wallet — funding is enforced when you
submit a generation, not when you upload its inputs. `GET /v3/balance`
reports what the wallet holds.

Returns 402 while uploads are paused, which happens when your recent
requests were all refused for insufficient funds. Adding funds to the API
wallet resumes them.

`POST /files`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `hedra-cli jobs`

#### `hedra-cli jobs delete`

Delete a finished job's outputs, prompt and logs.

Afterwards `GET /v3/jobs/{job_id}` reports each output `EXPIRED`, with no
prompt and no logs, and `GET /v3/jobs` still lists the job with its model,
status, `created_at` and cost. An accepted delete also cancels any
undelivered webhook for the job (and its redeliver option), even if a later
purge step returns 503. Another job whose output this job read by
`asset_id` is unchanged. Deleting a job again returns 204. Any member of
the job's workspace can delete it, whoever submitted it; another
member's job outside your credential's workspace returns 404.

Returns 409 `ALREADY_IN_PROGRESS` while the job, or another job that reads
this job's output or one of its uploaded inputs by `asset_id`, is
`IN_QUEUE` or `IN_PROGRESS`; 400 `INVALID_ARGUMENT` for a voice clone job;
and 503 `UNAVAILABLE` when Hedra could not finish deleting the job. Retry
the request to finish it.

`DELETE /jobs/{job_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--job-id` | `string` | Yes | The job's id (`job_<uuid>`). |

#### `hedra-cli jobs get`

Get Job

`GET /jobs/{job_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--job-id` | `string` | Yes | The job's id (`job_<uuid>`). |

#### `hedra-cli jobs get-status`

Get Job Status

`GET /jobs/{job_id}/status`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--job-id` | `string` | Yes | The job's id (`job_<uuid>`). |
| `--logs-after` | `string` | No | Tail this job's lifecycle events incrementally: returns only events newer than this cursor, plus `logs_next_cursor` to send on the next poll. Pass `start` to begin from the job's first event. Omit it and the response carries no events at all — the default polling shape is unchanged. |

#### `hedra-cli jobs list`

Every job in your workspace, whoever submitted it, or with
`members=false` only yours, each with its `created_by`, newest first.
Each `POST /v3/chat/completions` request is a job too, whose id is the
completion's `id`. A chat job has no outputs, and it sends no
`job.completed` or `job.failed` webhook. Any member can read a
teammate's job by id, and delete it.

`GET /jobs`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `integer` | No | Maximum items per page. |
| `--cursor` | `string` | No | Opaque cursor from the previous page's `next_cursor`; omit for the first page. |
| `--members` | `boolean` | No | With `true`, the default, every job in your workspace, whoever submitted it; with `false`, only the jobs you submitted. Any member of the workspace may pass either. |

#### `hedra-cli jobs list-job-logs`

List Job Logs

`GET /jobs/{job_id}/logs`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--job-id` | `string` | Yes | The job's id (`job_<uuid>`). |
| `--limit` | `integer` | No | Maximum items per page. |
| `--cursor` | `string` | No | Opaque cursor from the previous page's `next_cursor`; omit for the first page. |

#### `hedra-cli jobs stream`

Stream Job

`GET /jobs/{job_id}/stream`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--job-id` | `string` | Yes | The job's id (`job_<uuid>`). |
| `--last-event-id` | `string` | No | Resume after this event id — the standard SSE reconnect header; browsers' EventSource sends it automatically. |

#### `hedra-cli jobs submit`

Runs any model in the catalog by its public id, with `input` passed through untyped — the same call the typed operations below make, minus the compile-time schema.

Reach for it when the model is not known ahead of time: a client generated before a model shipped can still run it, and an id read from `GET /v3/models` at runtime needs no regeneration. Prefer the typed operation whenever your client already has one — `input` here is validated against the same published schema (`GET /v3/models/{model}`), so a bad field is a `400` at submit rather than an error before the call.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/{model}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--model` | `string` | Yes | The model's public id (`GET /v3/models`). |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-elevenlabs-audio-isolation`

Strip background noise from a recording, keeping the speech.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/elevenlabs-audio-isolation`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-elevenlabs-english-sts-v2`

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/elevenlabs-english-sts-v2`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-elevenlabs-flash-multilingual-v2`

The low-latency voice across 30+ languages, for interactive and high-volume speech.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/elevenlabs-flash-multilingual-v2`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-elevenlabs-flash-v2`

The low-latency English voice, for interactive speech.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/elevenlabs-flash-v2`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-elevenlabs-multilingual-sts-v2`

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/elevenlabs-multilingual-sts-v2`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-elevenlabs-multilingual-v2`

Steady, natural narration across 30+ languages, for finished voiceover.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/elevenlabs-multilingual-v2`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-elevenlabs-music`

Full tracks from a written brief, with optional lyrics placed across the length you ask for.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/elevenlabs-music`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-elevenlabs-sound-effects`

One-off sound effects from a written description, loopable on request.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/elevenlabs-sound-effects`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-elevenlabs-v3`

Expressive speech with emotional range and delivery cues.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/elevenlabs-v3`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-elevenlabs-v4`

Speech in 90+ languages with expressive delivery and audio tags.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/elevenlabs-v4`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-elevenlabs-voice-clone`

Use an audio clip to create a new Voice.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/elevenlabs-voice-clone`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-flux-11-pro`

Premium color depth and clarity when you want campaign-ready art that feels handcrafted.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/flux-11-pro`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-flux-11-ultra`

The big-canvas choice for ultra-high-res images and flagship visuals.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/flux-11-ultra`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-flux-3`

Set a still in motion, with native audio.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/flux-3`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-flux-3-image`

Black Forest Labs' flagship image model: renders from a prompt or edits and combines up to ten images, with accurate text. Each resolution is an area at any aspect ratio: 768px that of a 768x768 image, 1K about 1 megapixel, 1.5K about 2, 2K about 4 and 4K about 16.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/flux-3-image`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-flux-3-image-klein`

The fast, low-cost FLUX.3 image model, built for editing: renders from a prompt or edits and combines up to ten images. Each resolution is an area at any aspect ratio: 768px that of a 768x768 image, 1K about 1 megapixel, 1.5K about 2, 2K about 4 and 4K about 16.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/flux-3-image-klein`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-flux-3-video-upscaler-creative`

Super-resolution that adds detail as it enlarges, for soft or low-resolution footage.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/flux-3-video-upscaler-creative`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-flux-3-video-upscaler-precise`

Super-resolution that reproduces the source faithfully, for footage whose detail should not change.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/flux-3-video-upscaler-precise`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-flux-dev`

Fast and light for quick concepts or high-volume social posts on a budget.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/flux-dev`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-flux-kontext`

Reference-image support for character, brand, or style consistency.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/flux-kontext`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-flux-kontext-max` `[DEPRECATED]`

Deprecated: run `flux-kontext` with `input.quality` `max` instead.

Highest-fidelity reference-image support for complex, multi-element scenes and perfectly matched branded visuals.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/flux-kontext-max`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-flux-kontext-pro` `[DEPRECATED]`

Deprecated: run `flux-kontext` with `input.quality` `pro` instead.

Reference-image support for character, brand, or style consistency.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/flux-kontext-pro`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-flux2`

The everyday Flux.2 tier — style transfer and sequential edits that hold together across passes.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/flux2`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-flux2-flex` `[DEPRECATED]`

Deprecated: run `flux2` with `input.quality` `flex` instead.

The tunable Flux.2 tier — trade denoising steps against speed per generation.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/flux2-flex`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-flux2-klein-9b`

The lean Flux.2 tier — quick, inexpensive stills for concepting and high-volume work.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/flux2-klein-9b`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-flux2-max` `[DEPRECATED]`

Deprecated: run `flux2` with `input.quality` `max` instead.

The top Flux.2 tier, for realism and precision in final deliverables.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/flux2-max`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-flux2-pro` `[DEPRECATED]`

Deprecated: run `flux2` with `input.quality` `pro` instead.

The everyday Flux.2 tier — style transfer and sequential edits that hold together across passes.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/flux2-pro`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-gemini-omni-flash`

Gemini's fast multimodal video model — cinematic clips with native audio from a prompt, a keyframe, or reference images.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/gemini-omni-flash`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-gemini-omni-flash-11`

Gemini's fast multimodal video model — cinematic clips with native audio, from a prompt, a keyframe pair, or reference images, up to 4K.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/gemini-omni-flash-11`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-gemini-omni-flash-12`

Gemini's fast multimodal video model — cinematic clips of up to 15 seconds with native audio, from a prompt, a keyframe pair, or reference images, up to 4K.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/gemini-omni-flash-12`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-gpt-image-15`

Reads a long, specific brief closely — the choice when the prompt carries the detail.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/gpt-image-15`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-gpt-image-2`

OpenAI's balanced tier; moderate cost and fidelity, ideal for iterative refinement and everyday generation.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/gpt-image-2`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-gpt-image-2-5-flare`

OpenAI's GPT Image 2.5 Flare; automatically selects rendering quality for the prompt.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/gpt-image-2.5-flare`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-gpt-image-2-5-sunburst`

OpenAI's GPT Image 2.5 Sunburst; automatically selects rendering quality for the prompt.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/gpt-image-2.5-sunburst`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-gpt-image-2-6-flare`

OpenAI's GPT Image 2.6 Flare with high rendering quality.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/gpt-image-2.6-flare`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-gpt-image-2-6-sunburst`

OpenAI's GPT Image 2.6 Sunburst with high rendering quality.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/gpt-image-2.6-sunburst`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-grok-imagine`

Grok's take on a prompt — punchy, irreverent stills, in everything from ultrawide to tall.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/grok-imagine`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-grok-imagine-20`

xAI's current Grok Imagine — the same irreverence at higher fidelity, from a prompt or from up to three source images.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/grok-imagine-20`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-happy-horse`

Open-weight video from a prompt, from a first frame, or from up to nine reference images you direct by name as character1..character9.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/happy-horse`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-happy-wan`

Generate up to 45 seconds of video with optional sound. Guide the shot with a first or last frame, both frames, or a mix of image, video and audio references.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/happy-wan`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-happy-wan-prime`

Generate up to 45 seconds of video with optional sound. Guide the shot with a first or last frame, both frames, or a mix of image, video and audio references.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/happy-wan-prime`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-hedra-avatar`

Hosted video inference from a starting image and audio, with outputs up to 10 minutes.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/hedra-avatar`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-hedra-character-3`

Deprecated. Use Hedra Avatar (hedra-avatar) for new integrations.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/hedra-character-3`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-heygen-photo-avatar-4`

Turn a clear portrait and driving audio into a talking avatar.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/heygen-photo-avatar-4`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-hidream-o1-image`

HiDream.ai's open-weights HiDream-O1-Image (8B): one pixel-native model that generates, edits, and personalizes without a VAE or a separate text encoder.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/hidream-o1-image`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-ideogram-v4`

Ideogram V4 renders poster-ready text and layout; the quality parameter picks turbo, balanced (the default) or quality, which sets both the render effort and the price.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/ideogram-v4`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-ideogram-v4-5`

Ideogram 4.5 renders accurate typography for posters, logos and designs, and edits an image from a prompt, keeping its size and the pixels the edit leaves alone; the quality parameter picks low, medium (the default) or high, which sets both the render effort and the price.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/ideogram-v4-5`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-kling-25-turbo`

Fast, high-quality video generation.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/kling-25-turbo`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-kling-26-motion-control`

Transfer movements from a reference video to any character image. Cost-effective mode for motion transfer, perfect for portraits and simple animations.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/kling-26-motion-control`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-kling-26-pro`

Cinematic visuals, fluid motion, and native audio generation.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/kling-26-pro`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-kling-ai-avatar-v2`

Create avatar videos with realistic humans, animals, cartoons, or stylized characters from an image and audio input.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/kling-ai-avatar-v2`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-kling-o1`

Generate from a single image with text-driven style and scene guidance.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/kling-o1`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-kling-o3`

Clips up to 15 seconds with native audio.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/kling-o3`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-kling-o3-edit`

Edit videos using natural language.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/kling-o3-edit`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-kling-o3-reference`

Input a reference video and preserve motion and camera style.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/kling-o3-reference`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-kling-v3`

Ultra-high-definition storyboards with native audio.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/kling-v3`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-kling-v3-motion-control`

Animate a character image to match the motion of a reference video. Standard tier for cost-effective generation.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/kling-v3-motion-control`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-kling-v4`

Clips up to 30 seconds with native audio, at up to 4K.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/kling-v4`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-kling-v4-edit`

Edit videos up to 30 seconds using natural language.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/kling-v4-edit`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-kling-v4-flash`

Fast 720p clips up to 20 seconds with native audio.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/kling-v4-flash`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-kling-v4-flash-edit`

Fast 720p edits of videos up to 20 seconds.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/kling-v4-flash-edit`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-kling-v45-preview`

Generate up to 45 seconds from text or keyframes. Choose 480p for drafts or 1080p for full resolution.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/kling-v45-preview`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-krea-2`

Krea 2 renders in whatever style you hand it — pass reference images and it takes on their palette, lighting and texture in a new scene. The smaller of the two, strongest on illustration, anime and painting.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/krea-2`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-krea-3`

Krea 3 generates an image of about 4 megapixels from a prompt alone or by editing one to four images.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/krea-3`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-ltx-2-3`

Animate a start frame up to 4K, optionally toward an end frame, with native audio.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/ltx-2-3`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-ltx-2-5`

Clips up to 20 seconds with synchronized native audio, from a prompt, a start frame, or a start and end frame, or cut to a supplied audio track — on the quick path.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/ltx-2-5`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-luma-ray-32`

Cinematic motion with deliberate camera control, from a prompt.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/luma-ray-32`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-magi-2`

Magi 2 video with native audio at 1080p, up to 30 seconds in one shot — from a text prompt, from a first frame with an optional last frame, or from reference images that keep subjects consistent

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/magi-2`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-mai-image-2-5`

Microsoft AI's MAI-Image-2.5: photorealistic generation and editing with strong in-image typography and design-ready output.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/mai-image-2-5`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-minimax-h3`

One model for every starting point — a prompt, a keyframe pair, or reference images that keep a subject consistent.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/minimax-h3`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-minimax-h3-max`

MiniMax H3 Max video generation from text, keyframes, or reference assets.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/minimax-h3-max`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-minimax-h3-max-camera-controls`

Orbit, tilt, and dolly a camera through a single image along a path you key-frame in 3D.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/minimax-h3-max-camera-controls`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-minimax-h3-max-turbo`

MiniMax H3 Max Turbo — the same text and keyframe inputs, served faster and at half the price.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/minimax-h3-max-turbo`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-minimax-h3-ultra`

MiniMax H3 Ultra video generation from text, keyframes, or reference images.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/minimax-h3-ultra`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-minimax-hailuo-02`

Everyday 1080p video with natural movement.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/minimax-hailuo-02`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-minimax-hailuo-23`

Everyday 1080p video with natural movement.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/minimax-hailuo-23`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-minimax-speech-25-hd-preview`

The high-fidelity tier — closest voice likeness, across 40+ languages.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/minimax-speech-25-hd-preview`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-minimax-speech-25-turbo-preview`

The value tier — natural English delivery across 40+ languages, at a lower rate.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/minimax-speech-25-turbo-preview`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-muse-image`

Meta's Muse Image: an agentic image model that plans before it renders, with faithful instruction-following, accurate in-image text, and edits that change only what you ask.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/muse-image`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-muse-video-2`

Meta video with native sound at 720p for 4 to 30 seconds. Use a start frame or references named @Image1, @Audio1 and @Video1. For synchronized speech, end the prompt on a separate line with: Copy the audio from @Audio1 as is.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/muse-video-2`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-nano-banana`

Reference-guided stills that hold a character or product across a set.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/nano-banana`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-nano-banana-2`

Multi-subject stills up to 4K — hand it several references and it keeps each one recognizable.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/nano-banana-2`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-nano-banana-2-1`

Nano Banana 2 with cleaner text and layouts, and characters that stay consistent across references, up to 4K.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/nano-banana-2.1`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-nano-banana-3`

Google's latest Gemini image model for precise creative control, multi-reference edits, typography, and output up to 8K.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/nano-banana-3`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-nano-banana-pro`

The reasoning-heavy tier — dense prompts, mixed references, and style transfer up to 4K.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/nano-banana-pro`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-omnihuman-15`

Creates vivid, emotional character videos driven entirely by your audio.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/omnihuman-15`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-omnihuman-20`

Performs your audio's tone and emotion in one take of up to five minutes.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/omnihuman-20`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-pixverse-v6`

Animate a still into a stylized 1080p clip up to 15 seconds, with native audio.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/pixverse-v6`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-qwen-image-2`

Alibaba's Qwen-Image-2.0, tuned for speed. Native 2K output with professional in-image text rendering, for rapid iteration.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/qwen-image-2`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-qwen-image-2-1`

Alibaba's Qwen-Image-2.1: text-rich posters and layouts, identity-preserving edits, and composition from up to ten reference images.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/qwen-image-2-1`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-recraft-v3`

Vector-clean graphics and crisp logos on demand.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/recraft-v3`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-sana`

Lightning-fast and cheap for simple product shots or everyday content.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/sana`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-seedance-20`

Reference-driven video up to 4K with native audio — hold a look across shots with reference images, clips, or audio.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/seedance-20`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-seedance-20-mini` `[DEPRECATED]`

Deprecated: run `seedance-20` with `input.quality` `mini` instead.

The lightest Seedance tier — short reference-driven clips at 480p and 720p.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/seedance-20-mini`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-seedance-25`

Reference-driven video up to 30 seconds at 1080p, with native audio.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/seedance-25`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-seedream-40`

Quick, reference-aware stills for professional work on a tight turnaround.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/seedream-40`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-seedream-45`

Finer detail and steadier composition than 4.0, with support for several references at once.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/seedream-45`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-seedream-50-lite`

Sharp 2K and 4K stills from a prompt, or edits and blends of source images, at the light tier's price.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/seedream-50-lite`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-seedream-50-pro`

The top Seedream tier — layer-separable output, precise edits to a source image, and strong multilingual in-image text, up to 2K.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/seedream-50-pro`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-seedream-55`

Stills at 1.5K or 2K from a prompt, or edits and blends of source images.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/seedream-55`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-topaz-image-upscaler`

Use the powerful and accurate Topaz image enhancer to upscale and enhance your images.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/topaz-image-upscaler`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-topaz-image-upscaler-transparency`

Upscale a logo, sticker, or cutout 4x with its transparency intact. Returns PNG.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/topaz-image-upscaler-transparency`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-topaz-image-upscaler-wonder`

Generative upscaling with realistic detail, precise text, and clean graphics — Topaz's highest-quality image upscaler.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/topaz-image-upscaler-wonder`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-topaz-video-upscaler`

Precision upscaling that cleans compression and noise while staying faithful to the source.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/topaz-video-upscaler`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-topaz-video-upscaler-hyperion-2-5`

Convert SDR video to 10-bit HDR with richer highlights, color, and tonal separation. The output keeps the source resolution.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/topaz-video-upscaler-hyperion-2-5`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-topaz-video-upscaler-starlight-fast`

Faster generative diffusion upscaling at half the cost of Starlight Precise.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/topaz-video-upscaler-starlight-fast`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-topaz-video-upscaler-starlight-hq`

Generative diffusion upscaling balancing detail and sharpness for medium-to-high quality sources.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/topaz-video-upscaler-starlight-hq`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-topaz-video-upscaler-starlight-precise`

Generative diffusion upscaling for AI-generated and archival video with realistic faces, textures, and text.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/topaz-video-upscaler-starlight-precise`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-veed-fabric-10`

Talking video with natural lip-sync and expressive animation.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/veed-fabric-10`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-veed-fabric-20`

Lip-synced talking video from an image and up to five minutes of speech.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/veed-fabric-20`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-veed-fabric-h3`

Lip-synced talking video from an image and up to 14 seconds of speech, with a prompt that directs emotion, gestures and the camera.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/veed-fabric-h3`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-veed-video-background-removal`

Remove a video's background and return transparent WebM.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/veed-video-background-removal`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-veo-3`

Hollywood-grade, cinematic video straight from text—your go-to for hero campaigns.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/veo-3`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-veo-31`

For unparalleled detail and nuance, perfect for when your vision requires the best possible quality.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/veo-31`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-vidu-q3`

The longest clips in the catalog — up to 16 seconds with native dialogue and sound, from a text prompt, from a start frame, or between a start and end frame

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/vidu-q3`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-vidu-q3-reference`

Keep up to four subjects consistent across a clip from reference images.

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/vidu-q3-reference`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-wan-2-7`

Wan 2.7 video with native audio — from a text prompt, from a first frame with an optional last frame, or from reference images that keep subjects consistent

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/wan-2-7`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli jobs submit-wan-3-0`

Wan 3.0 video with native audio, up to 30 seconds in one shot — from a text prompt, from a first frame with an optional last frame, or from reference images that keep subjects consistent

Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.

`POST /models/wan-3-0`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `hedra-cli keys`

#### `hedra-cli keys list`

List visible API keys for a workspace (metadata only).

Workspace-bound API keys are restricted to their own workspace and receive
403 if a different `workspace_id` is requested.

`GET /keys`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workspace-id` | `string` | No | List keys of this workspace; omitted means the authenticating credential's workspace. Workspace-bound API keys may only list keys in their own workspace (other workspace IDs return 403). |

#### `hedra-cli keys revoke`

Revoke a key, so it no longer authenticates.

Revoking a key also disables the webhook endpoint and the log drains the
key last changed: each reads `enabled: false` until you enable it again.
Re-enable a log drain with a PATCH that sends your own `url`, `headers` and
`secret` with `enabled: true`: the revoked key may have set all three, and
reads never return the header values or the secret. Re-enable the
webhook endpoint with a PUT whose `url` you choose, because the stored
`url` may be the one the revoked key set.

Workspace-bound API keys may only revoke keys bound to their own workspace;
attempting to revoke a key in another workspace or an unbound personal key
returns 404.

`DELETE /keys/{key_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--key-id` | `string` | Yes | The key's public identifier. |

---

### `hedra-cli log-drains`

#### `hedra-cli log-drains create-log-drain`

Create Log Drain

`POST /log-drains`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli log-drains delete-log-drain`

Delete Log Drain

`DELETE /log-drains/{drain_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--drain-id` | `string` | Yes | The drain's id (`drain_<uuid>`). |

#### `hedra-cli log-drains get-log-drain`

Get Log Drain

`GET /log-drains/{drain_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--drain-id` | `string` | Yes | The drain's id (`drain_<uuid>`). |

#### `hedra-cli log-drains list-log-drains`

List Log Drains

`GET /log-drains`

#### `hedra-cli log-drains test-log-drain`

Test Log Drain

`POST /log-drains/{drain_id}/test`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--drain-id` | `string` | Yes | The drain's id (`drain_<uuid>`). |

#### `hedra-cli log-drains update-log-drain`

Update Log Drain

`PATCH /log-drains/{drain_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--drain-id` | `string` | Yes | The drain's id (`drain_<uuid>`). |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `hedra-cli models`

#### `hedra-cli models estimate`

Return what `POST /v3/models/{model}` would charge for this `input`.

Validates `input` against the model's input schema and returns the price in
US dollars. Creates no job, charges nothing, and does not check the wallet
balance. The response includes no completion time: a job's
`estimated_completion_at` appears on the submit response, on
`GET /v3/jobs/{job_id}/status`, and on `GET /v3/jobs/{job_id}/stream`.

`POST /models/{model}/estimate`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--model` | `string` | Yes | The model's public id (`GET /v3/models`). |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli models get`

Get Model

`GET /models/{model}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--model` | `string` | Yes | The model's public id (`GET /v3/models`). |

#### `hedra-cli models get-openapi`

A standalone one-operation OpenAPI spec for this model's submit call.

`GET /models/{model}/openapi.json`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--model` | `string` | Yes | The model's public id (`GET /v3/models`). |

#### `hedra-cli models list`

List Models

`GET /models`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--modality` | `string` | No | Only models with this modality, matching `modality` on each returned model. |

#### `hedra-cli models list-model-jobs`

Every job for this model in your workspace, whoever submitted it, or
with `members=false` only yours, each with its `created_by`, newest
first.

`GET /models/{model}/jobs`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--model` | `string` | Yes | The model's public id (`GET /v3/models`). |
| `--limit` | `integer` | No | Maximum items per page. |
| `--cursor` | `string` | No | Opaque cursor from the previous page's `next_cursor`; omit for the first page. |
| `--members` | `boolean` | No | With `true`, the default, every job for this model in your workspace, whoever submitted it; with `false`, only the jobs you submitted. Any member of the workspace may pass either. |

#### `hedra-cli models list-voices`

Voices this model accepts — the shared library, plus the caller's own cloned voices when the request carries credentials.

`GET /models/{model}/voices`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--model` | `string` | Yes | The model's public id (`GET /v3/models`). |

#### `hedra-cli models search-voices`

The voices this model accepts, ranked against a description — the whole shared library, including the voices the listing does not return.

`GET /models/{model}/voices/search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--model` | `string` | Yes | The model's public id (`GET /v3/models`). |
| `--q` | `string` | Yes | What the voice should sound like, in plain words — "warm british narrator", "energetic young announcer". Matched against the whole library for this model's provider, not just the voices `GET /v3/models/{model}/voices` returns. |
| `--limit` | `integer` | No | Maximum voices to return. Applies to the whole response. |
| `--gender` | `string` | No | Only voices curated with this gender. |
| `--language` | `string` | No | Only voices curated for this language, as an ISO 639-1 two-letter code (`en`, `es`, `fr`). |

---

### `hedra-cli run-a-model`

#### `hedra-cli run-a-model messages-create`

Anthropic-compatible Messages API. Set the base URL of an Anthropic SDK or of Claude Code to the v3 base URL followed by `/anthropic`, and send an API key in `x-api-key` or `Authorization: Bearer`. Each request runs as a chat completion, and is charged, limited and recorded as one. The route serves client tools, and answers a tool of any other type with a 400. Each image the model does not accept becomes a text note in its place: every image on a model without image input, and on any other model the oldest images beyond the model's `max_images_per_request`. `output_config.effort` becomes chat's `reasoning_effort`, and `thinking` of type `disabled` becomes `reasoning_effort: none`, whatever `output_config.effort` says. `output_config.format` becomes chat's `response_format`, so the answer's `text` block holds JSON that matches the schema. Beside tools, a request with `output_config.format` must set `tool_choice` to `any`, `tool` or `none`, and gets a 400 under `auto`. The route accepts `thinking.budget_tokens`, `cache_control` and `context_management`, and they have no effect. The model's reasoning comes back as `thinking` blocks with an empty `signature`. Errors are those of `POST /chat/completions` in Anthropic's error body: the body's `type` is `error`, `error.type` is Anthropic's error type for the status, and `error` keeps the v3 error fields. The 400 for a value that chat rejects names the chat field, such as `reasoning_effort` or `messages[3].content`, under the message or `tool_result` block the caller sent. With `stream: true` the response is `text/event-stream` in the Messages event format, ending with `message_stop`, or with an `error` event for a failure after streaming has begun.

`POST /anthropic/v1/messages`

#### `hedra-cli run-a-model responses-create`

OpenAI-compatible Responses API. Each request runs as a chat completion, and is charged, limited and recorded as one. Each request must send the whole conversation in `input`: `store: true`, a `previous_response_id`, a `conversation` or an `item_reference` input item gets a 400 that says so. A request without `max_output_tokens` is bounded at 32,768 output tokens, or the model's lower limit. Function and namespace tools are served, and `web_search` tools are ignored. Each image the model does not accept becomes a text note in its place: every image on a model without image input, and on any other model the oldest images beyond the model's `max_images_per_request`. `text.format` becomes chat's `response_format`. Beside tools under `tool_choice` `auto`, the route instead offers a `json_schema` format's schema to the model as one more function, `final_answer`, and sets `tool_choice` to `required`, so the model can call tools before it answers; the route returns a call to `final_answer` as the answer message, with `phase` `final_answer`, and leaves out any text the model writes, because openai-python's `responses.parse` parses every message as the answer. The route accepts `text.verbosity` and `service_tier` and ignores them. Errors are those of `POST /chat/completions`, and the 400 for a value that chat rejects names the chat field, such as `max_tokens` or `messages[3].content`. With `stream: true` the response is `text/event-stream` in the Responses event format, ending with `response.completed` or `response.incomplete`, or with `response.failed` for a failure after streaming has begun.

`POST /responses`

---

### `hedra-cli sandbox`

#### `hedra-cli sandbox capacity-reservation`

Your workspace's capacity reservation: when it ends, whether it is in
force now, and for each GPU model it covers, the GPUs reserved for your
workspace, how many of them are free, and how many your
capacity-reservation sandboxes hold. Needs `sandboxes:read` and no other
scope. 404 "Your workspace has no capacity reservation." when it has none,
including when sandboxes are not available to it. 503 `UNAVAILABLE` when
your reserved GPUs cannot be read right now; retry.

`GET /sandboxes/capacity-reservation`

#### `hedra-cli sandbox create`

Start one instance per replica. A `lease` sandbox pays its first lease
from the API wallet before any instance is created, and runs until you
stop it, its command exits, the wallet cannot pay a lease, or its end
time passes, which `ttl_seconds` sets and `PATCH /v3/sandboxes/{sandbox}`
moves. A `capacity_reservation` sandbox pays no lease and ignores
`ttl_seconds`: it runs until you stop it with
`POST /v3/sandboxes/{sandbox}/stop`, its command exits, or the
workspace's capacity reservation ends. 404 while sandboxes are not
enabled for your workspace.

`POST /sandboxes`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli sandbox events`

The lifecycle events of one instance: `replica`'s running one, else
the one that ended last.

`GET /sandboxes/{sandbox}/events`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sandbox` | `string` | Yes | The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id. |
| `--replica` | `integer` | No | The instance's replica number, from 0. |

#### `hedra-cli sandbox get`

One sandbox in your workspace, whoever created it, with its instances
and its charge so far.

`GET /sandboxes/{sandbox}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sandbox` | `string` | Yes | The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id. |
| `--wait-seconds` | `string` | No | Optional long-poll duration in seconds (0 to 30) to wait for a starting sandbox to transition before answering. |

#### `hedra-cli sandbox gpu-prices`

Every GPU model with a list price, each with one offer per pricing
class, `on_demand` and `spot` only, at list price before any workspace
discount, then the preview models, which have no price and cannot be created yet. Needs no
credentials. `GET /sandboxes/gpus` answers your workspace's own prices and
the GPUs free right now. 404 when sandboxes are not available.

`GET /sandboxes/gpu-prices`

#### `hedra-cli sandbox gpus`

Every GPU model your workspace can run, at its price after your
discount. With self-serve enabled, the first list initializes your sandbox
account without starting a sandbox or charging for GPU usage. Setup can
return a retryable 503; a later list retries unfinished setup. 404 when
sandboxes are disabled or your workspace is ineligible.

`GET /sandboxes/gpus`

#### `hedra-cli sandbox ls`

Every sandbox in your workspace, whoever created it, or with
`members=false` only yours, each with its `created_by`, newest first,
without `instances` and `started_at`: the creating, active and stopping
ones, or every one with `all=true`. A cursor resumes only under the
`name`, `all` and `members` filters it was issued with.

`GET /sandboxes`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `integer` | No | Maximum items per page. |
| `--cursor` | `string` | No | Opaque cursor from the previous page's `next_cursor`; omit for the first page. |
| `--name` | `string` | No | Only sandboxes with exactly this name. A name is unique among one creator's creating, active and stopping sandboxes, so without `all=true` the page holds at most one per creator. |
| `--all` | `boolean` | No | With `true`, sandboxes in every status; with `false`, the default, only creating, active and stopping sandboxes. |
| `--members` | `boolean` | No | With `true`, the default, every sandbox in your workspace, whoever created it; with `false`, only the sandboxes you created. Any member of the workspace may pass either. |

#### `hedra-cli sandbox pause`

Pause one running replica of a sandbox with no GPU: its memory, its
disk and its processes are kept. Its instance's `pause_requested_at` is
set from this answer until the pause ends, and `paused` reads `true`
once the platform takes the pause, normally within seconds of this
answer. While paused, its compute is not billed and its disk is, at the
paused rate `billing.usd_per_hour` shows, and neither its end time nor
its `stop_after_inactive_seconds` counts, from this pause to its resume;
`ttl_ends_at` reads null while it is paused, and a resume sets it to the
resume plus the ttl last set (`ttl_seconds` from the create, or the time
from a `PATCH` of `ttl_ends_at` to the end it set).
A pause the platform does not take is
abandoned after at most 70 minutes; the sandbox runs meanwhile, billed
as running up to its `ttl_ends_at` and not past it, and its end time
stays where it was. Only a sandbox created while pause was available
can be paused; one created without pause support, and one whose `ttl_ends_at` has passed, answer HTTP 400 `FAILED_PRECONDITION`.
`POST /v3/sandboxes/{sandbox}/resume` resumes it; so does a
request to its `url` and a session with `sandbox:write` or
`sandbox:exec`, which a session request without `scopes` mints for a
key holding `sandboxes:write` or `sandboxes:exec`, so a client built
before `scopes` existed resumes a paused sandbox when it reads its logs.
`GET .../logs` and a session with `sandbox:read` alone do not resume
it. A paused sandbox still stops at its lease's end if the wallet cannot
pay one lease at the compute rate, and stops when you stop it. A
workspace may pause 25 sandboxes at once and then one every 7.2 seconds;
past that the pause answers HTTP 429 with `Retry-After`. A sandbox with
a GPU cannot be paused; stop it instead. Pausing a replica whose pause
is already asked for changes nothing. Any sandbox in your workspace,
whoever created it.

`POST /sandboxes/{sandbox}/pause`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sandbox` | `string` | Yes | The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id. |
| `--replica` | `integer` | No | The instance's replica number, from 0. |

#### `hedra-cli sandbox quota`

How many more GPUs your workspace's sandboxes can hold under its GPU
quota. With self-serve enabled, the first read initializes your sandbox
account, as the GPU list does. 404 when sandboxes are disabled or your
workspace is ineligible.

`GET /sandboxes/quota`

#### `hedra-cli sandbox restart`

Restart one running replica's instance in place: its command starts
again in a new container, which prefers the machine it ran on; when that
machine is full it waits for capacity, and can fail `no_capacity`. For
billing mode `lease`, the time until the new container runs is billed,
and the sandbox keeps its lease and its `ttl_seconds`. For billing mode
`capacity_reservation`, usage charges stay zero and the sandbox keeps
its capacity reservation deadline. The other replicas keep running.
Answers the sandbox; read it again to follow the restart, during which the
replica's `restarting` is true. Restarting a replica that is already
restarting changes nothing. Any sandbox in your workspace, whoever created
it.

`POST /sandboxes/{sandbox}/restart`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sandbox` | `string` | Yes | The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id. |
| `--replica` | `integer` | No | The instance's replica number, from 0. |

#### `hedra-cli sandbox resume`

Resume one paused replica where it was paused, or end a pause not yet
taken. Available whenever the sandbox is, even while pause is not. After
a pause the platform took, `ttl_ends_at` becomes the resume plus the ttl
last set (`ttl_seconds` from the create, or the time from a `PATCH` of
`ttl_ends_at` to the end it set), moving a few
seconds later once the platform records the guest's resume; after a pause
it did not take, the end time is where it was. The clock inside the
sandbox may be behind until it resyncs. When temporarily unavailable,
the resume answers HTTP 503; send it again after `Retry-After`. Resuming
a replica that is not paused changes nothing. Any sandbox in your
workspace, whoever created it.

`POST /sandboxes/{sandbox}/resume`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sandbox` | `string` | Yes | The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id. |
| `--replica` | `integer` | No | The instance's replica number, from 0. |

#### `hedra-cli sandbox rotate-signing-key`

Revoke every session JWT and endpoint token of your workspace's
sandboxes, every member's included; mint new ones after it answers.

`POST /sandboxes/signing-key/rotate`

#### `hedra-cli sandbox saved-logs`

The newest log output of one instance, and whether older output was
cut. The instance is `replica`'s running one, else the one that ended
last.

`GET /sandboxes/{sandbox}/logs`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sandbox` | `string` | Yes | The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id. |
| `--replica` | `integer` | No | The instance's replica number, from 0. |
| `--since` | `string` | No | Only output written at or after this instant: an RFC 3339 timestamp with an offset and up to nanoseconds, such as `2026-11-02T18:32:30.123456789Z`. It is rounded up to a whole microsecond. |

#### `hedra-cli sandbox session`

A short-lived session JWT for one instance of an `active` sandbox, to open `Logs` streams on the broker at `broker_url`; `PortForward` too when the key holds `sandboxes:write`, and `Exec` and `Invoke` when it holds `sandboxes:exec`. Pass `scopes` to mint fewer. A session that can open `PortForward`, `Exec` or `Invoke` resumes a paused sandbox; one with `sandbox:read` alone does not. A client built before the session request's `scopes` sends none, so it is minted every scope the key holds and resumes a paused sandbox when it reads its logs with a key holding `sandboxes:write` or `sandboxes:exec`. Mint a new one for each stream opened after `expires_at`.

`POST /sandboxes/{sandbox}/session`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sandbox` | `string` | Yes | The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id. |
| `--replica` | `integer` | No | The instance's replica number, from 0. |
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli sandbox stop`

Stop every instance. Answers the sandbox, also when it is already
stopping, ended or failed; settlement refunds the unused part of its
lease once every instance has stopped. Any sandbox in your workspace,
whoever created it.

`POST /sandboxes/{sandbox}/stop`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sandbox` | `string` | Yes | The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id. |

#### `hedra-cli sandbox token`

A token for the `url` of an `active` sandbox created with `ports`, sent
as `Authorization: Bearer`, and `browser_url`, the link that opens `url`
in a browser, and for a sandbox with an `internet_url`, that address and
its browser link too. All work for every replica and later sandboxes of the same
sandbox name in the same workspace by the same owner until the original
`expires_at`, 30 days after the mint whatever the sandbox's end time.
Rotating the signing key revokes them; stopping, recreating or changing
the image does not. Another sandbox name isolates the replacement without
revoking the earlier endpoint token.
A port created with `auth` `token` requires the token, as does every port
created before `auth` existed; recreate the sandbox to choose `auth`. A
port with `auth` `none` needs neither the token nor `browser_url`: clients
and browsers reach it at `url`.

`POST /sandboxes/{sandbox}/endpoint-token`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sandbox` | `string` | Yes | The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id. |

#### `hedra-cli sandbox update`

Move a `creating` or `active` `lease` sandbox's end time earlier or later, or remove it with `null`.
A new end time must be later than now and at most 365 days ahead.
A sandbox that can be paused accepts any time after now (earlier or later).
For a sandbox that cannot be paused, it can equal the current paid lease
end, and an earlier time inside that lease returns HTTP 400
`INVALID_ARGUMENT` with the minimum timestamp.
A `capacity_reservation` sandbox answers HTTP 400 `FAILED_PRECONDITION`
for either operation; stop it with `POST /v3/sandboxes/{sandbox}/stop`.
The sandbox stops within about twenty minutes after `ttl_ends_at`. A
sandbox that can be paused stops about 2 minutes after its end instead,
and the time past the end is never charged. For such a sandbox, this
answers HTTP 400 `FAILED_PRECONDITION` while it is paused or a pause or a
resume is in progress, and once its `ttl_ends_at` has passed. A resume
sets its `ttl_ends_at` to the resume plus the ttl last set (`ttl_seconds`
from the create, or the time from a `PATCH` of `ttl_ends_at` to the end it
set). `null` clears the end time until a later
`PATCH` sets one. Endpoint
tokens keep working: each lasts 30 days whatever the end time. Any
sandbox in your workspace, whoever created it.

`PATCH /sandboxes/{sandbox}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sandbox` | `string` | Yes | The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `hedra-cli sandbox env`

#### `hedra-cli sandbox env get`

One variable: a Config with its `value`, a Secret without one. The
answer is never cached.

`GET /sandboxes/environment-variables/{name}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--name` | `string` | Yes | The variable's name. |

#### `hedra-cli sandbox env ls`

Your workspace's Config and Secret variables by name, in one page,
without their values. Read one Config by name for its value; a Secret's
value is never returned.

`GET /sandboxes/environment-variables`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--type` | `string` | No | Only variables of this type; omitted is both. |

#### `hedra-cli sandbox env rm`

Delete a variable of either type. A sandbox already running keeps
it; a later create that references it fails.

`DELETE /sandboxes/environment-variables/{name}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--name` | `string` | Yes | The variable's name. |

#### `hedra-cli sandbox env set`

Save a Config or Secret variable that any member's sandbox can
reference in `env` as `{"ref": NAME}`: 201 for a new name, 200 when it
replaces the value of a name your workspace holds as the same type. A
sandbox reads the value when it starts; one already running keeps what it
started with.

`POST /sandboxes/environment-variables`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `hedra-cli sandbox secrets`

#### `hedra-cli sandbox secrets ls` `[DEPRECATED]`

The names of your workspace's secrets, in one page. A secret's value is
never returned. Deprecated: `GET /sandboxes/environment-variables` lists
these secrets with your Config variables.

`GET /sandboxes/secrets`

#### `hedra-cli sandbox secrets rm` `[DEPRECATED]`

Delete a secret. Deprecated: use `DELETE
/sandboxes/environment-variables/{name}`.

`DELETE /sandboxes/secrets/{name}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--name` | `string` | Yes | The secret's name. |

#### `hedra-cli sandbox secrets set` `[DEPRECATED]`

Store a secret that any member's sandbox can name in `secrets`: 201
for a new name, 200 when it replaces the value of a name your workspace
holds. Deprecated: use `POST /sandboxes/environment-variables` with
`type: secret`.

`POST /sandboxes/secrets`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `hedra-cli tokens`

#### `hedra-cli tokens create`

Create Token

`POST /tokens`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `hedra-cli webhooks`

#### `hedra-cli webhooks delete-default`

Delete Default

`DELETE /webhooks/default`

#### `hedra-cli webhooks get-default`

Get Default

`GET /webhooks/default`

#### `hedra-cli webhooks get-public-key`

Public Key

`GET /webhooks/public-key`

#### `hedra-cli webhooks list-deliveries`

List Deliveries

`GET /webhooks/deliveries`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `integer` | No | Maximum items per page. |
| `--cursor` | `string` | No | Opaque cursor from the previous page's `next_cursor`; omit for the first page. |

#### `hedra-cli webhooks put-default`

Put Default

`PUT /webhooks/default`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `hedra-cli webhooks redeliver`

Replay a finished delivery: reset it to PENDING and re-fire the signed POST.

404 if the delivery isn't visible to the caller; 409 if a delivery for the
request is still in flight (a replay must not stack on it). The delivery is
re-validated (SSRF) and re-signed at send time, and the receiver dedupes on
``X-Hedra-Webhook-Id``, so a replay is safe.

The webhook id is stable across the original and every replay, because it
identifies the event. Every attempt of a replayed cycle therefore also carries
``X-Hedra-Webhook-Redelivery: true`` — without it a receiver doing exactly what
our guidance says (dedupe on the id) would silently discard the replay, which is
the one case where the duplicate is the point.

`POST /webhooks/deliveries/{job_id}/redeliver`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--job-id` | `string` | Yes | The job's id (`job_<uuid>`). |

#### `hedra-cli webhooks test-default`

Test Default

`POST /webhooks/default/test`

---

## Global flags

These flags are available on every command:

| Flag | Description |
|------|-------------|
| `--dry-run` | Print the HTTP request without sending it |
| `--json <JSON\|->` | Supply the request body as JSON (or `-` for stdin) |
| `--params <JSON>` | Merge extra parameters as JSON |
| `--format <json\|table\|yaml\|csv>` | Output format (default: `json`) |
| `--output <PATH>` | Write binary responses to a file |
| `--base-url <URL>` | Override the API base URL |
| `--no-extract` | Print the full response body instead of the `x-fern-sdk-return-value` extraction |
| `--no-retry` | Disable retries declared by `x-fern-retries`, including network errors |
| `-q, --quiet` | Suppress stdout on success |
| `-h, --help` | Print help |
| `-V, --version` | Print version |

Operations the spec describes how to page (via `x-fern-pagination` or a root `page_token` parameter) also accept:

| Flag | Description |
|------|-------------|
| `--page-all` | Auto-paginate and stream all results |
| `--page-limit <N>` | Max pages to fetch (default: `10`) |
| `--page-delay <MS>` | Delay between page fetches in milliseconds (default: `100`) |
| `--no-pager` | Disable the pager even on interactive terminals |

Operations the spec marks as streaming (via `x-fern-streaming`) also accept:

| Flag | Description |
|------|-------------|
| `--no-stream` | Buffer the streaming response and print it as a single value once complete |
