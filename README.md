# Hedra CLI

Command-line interface for the [Hedra](https://hedra.com) **API v3** — browse the
model catalog, submit generation jobs, follow their progress, and manage keys,
webhooks, log drains and billing from your terminal.

The binary is `hedra-cli`. Every API resource is a subcommand (e.g. `hedra-cli jobs submit`).

## Table of contents

- [Installation](#installation)
- [Authentication](#authentication)
- [Quick start](#quick-start)
- [Commands](#commands)
  - [`jobs`](#jobs)
  - [`models`](#models)
  - [`files`](#files)
  - [`keys`](#keys)
  - [`tokens`](#tokens)
  - [`billing`](#billing)
  - [`webhooks`](#webhooks)
  - [`log-drains`](#log-drains)
  - [`workspaces`](#workspaces)
  - [`sandbox`](#sandbox)
  - [Built-in commands](#built-in-commands)
- [Global flags](#global-flags)
- [Output formats](#output-formats)
- [Pagination](#pagination)
- [Environment variables](#environment-variables)
- [Shell completion](#shell-completion)
- [Attribution](#attribution)

## Installation

### npm

```bash
npm install --global @hedra/cli
```

### Homebrew

```bash
brew install hedra-labs/tap/hedra-cli
```

### Installer script

```bash
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/hedra-labs/hedra-cli/releases/latest/download/hedra-cli-installer.sh | sh
```

### Build from source

Install the [Rust toolchain](https://rustup.rs/), then:

```bash
git clone https://github.com/hedra-labs/hedra-cli.git
cd hedra-cli
cargo build --release
./target/release/hedra-cli --help
```

Copy `target/release/hedra-cli` somewhere on your `PATH` (e.g. `~/.local/bin`).

Prebuilt archives and installers are published from tagged releases.

## Authentication

Requests authenticate with `Authorization: Bearer <credential>`, where the credential is
either an API key (`<key_id>:<secret>`) or an ephemeral token minted via `tokens create`.
There are two ways to get one:

```bash
# 1. Browser login (recommended). Opens AuthKit, then exchanges the resulting
#    session for a durable API key stored in your OS keyring.
hedra-cli auth login

# 2. Paste an existing key from the Hedra console straight into the keyring.
hedra-cli auth login --with-token
```

`auth login` discovers the authorization server from the API at runtime (RFC 9728/8414)
rather than hard-coding it, then renews the key it already holds when possible and mints
a new one otherwise. Add `--no-browser` to print the URL instead of opening it.

Alternatively, set the key in the environment — it takes precedence over the keyring:

```bash
export HEDRA_API_KEY="<key_id>:<secret>"
```

Check every credential source the CLI can see (and spot shadowing) with:

```bash
hedra-cli auth status
```

`hedra-cli auth logout` clears the stored credentials — both the browser session and
every workspace API key the CLI holds, so nothing usable is left behind. Add
`--scheme KeyAuth` to clear only the API keys, or `--scheme OAuth` for only the login
session. The model catalog (`hedra-cli models …`) and the webhook public key are
readable without credentials.

## Quick start

```bash
hedra-cli auth login

hedra-cli models list                          # the model catalog
hedra-cli models get --model veo-31             # input schema for one model

# Submit a job and follow it
hedra-cli jobs submit --model veo-31 --input '{"prompt": "a fox sprinting across fresh snow", "aspect_ratio": "16:9"}'
hedra-cli jobs get-status --job-id <JOB_ID>
hedra-cli jobs get --job-id <JOB_ID>
```

The CLI talks to production (`https://api.hedra.com/v3`) by default. Point it at staging
with `HEDRA_ENV=staging`, or at an arbitrary host with `--base-url` / `HEDRA_CLI_BASE_URL`.

## Commands

Run `hedra-cli <resource> --help`, or `hedra-cli <resource> <method> --help`, for full
details on any command. The flags below are command-specific; see
[Global flags](#global-flags) for options available everywhere.

### `jobs`

| Command | Description | Endpoint |
|---------|-------------|----------|
| `hedra-cli jobs submit` | Submit a generation job to any model | `POST /models/{model}` |
| `hedra-cli jobs submit-<model>` | Typed variant per model (75 of them) | `POST /models/<model>` |
| `hedra-cli jobs list` | List past jobs | `GET /jobs` |
| `hedra-cli jobs get` | Fetch the result envelope | `GET /jobs/{job_id}` |
| `hedra-cli jobs get-status` | Poll progress | `GET /jobs/{job_id}/status` |
| `hedra-cli jobs stream` | Follow progress over SSE | `GET /jobs/{job_id}/stream` |
| `hedra-cli jobs list-job-logs` | Page through a job's logs | `GET /jobs/{job_id}/logs` |

| Command | Flag | Description |
|---------|------|-------------|
| `submit` | `--model <STRING>` | Model public id (see `models list`) |
| `submit` | `--input <JSON_OBJECT>` | Model input, validated against the model's schema |
| `submit` | `--webhook <STRING>` | URL to receive a signed completion webhook |
| `submit` | `--idempotency-key <STRING>` | Replays the original ack instead of enqueueing a duplicate |
| `list` | `--limit <N>` / `--cursor <VALUE>` | Cursor pagination (default limit `20`) |
| `get` / `get-status` / `stream` / `list-job-logs` | `--job-id <STRING>` | Job to query |
| `get-status` | `--logs-after <VALUE>` | Only logs after this marker |
| `stream` | `--last-event-id <VALUE>` / `--no-stream` | Resume the event stream / disable streaming |
| `list-job-logs` | `--limit <N>` / `--cursor <VALUE>` | Cursor pagination |

```bash
hedra-cli jobs submit --model veo-31 --input '{
  "prompt": "a fox sprinting across fresh snow",
  "aspect_ratio": "16:9"
}'
hedra-cli jobs stream --job-id <JOB_ID>
```

Each model also gets its own `submit-<model>` subcommand that flattens the model's input
schema into typed, validated flags — with enumerated values, so `--help` and shell
completion tell you what is accepted:

```bash
hedra-cli jobs submit-nano-banana-pro \
  --input.prompt "a fox sprinting across fresh snow" \
  --input.aspect-ratio 16:9 \
  --input.resolution 2K
```

### `models`

| Command | Description | Endpoint |
|---------|-------------|----------|
| `hedra-cli models list` | List models | `GET /models` |
| `hedra-cli models get` | Model detail (input schema, routing) | `GET /models/{model}` |
| `hedra-cli models list-voices` | TTS voice catalog for a model | `GET /models/{model}/voices` |
| `hedra-cli models list-model-jobs` | Jobs submitted to one model | `GET /models/{model}/jobs` |
| `hedra-cli models get-openapi` | Per-model OpenAPI spec | `GET /models/{model}/openapi.json` |
| `hedra-cli models estimate` | Cost/ETA without queuing | `POST /models/{model}/estimate` |

| Command | Flag | Description |
|---------|------|-------------|
| `list` | `--modality <VALUE>` | Filter by modality (e.g. `video`, `image`, `audio`) |
| `get` / `list-voices` / `get-openapi` / `estimate` / `list-model-jobs` | `--model <STRING>` | Model id |
| `estimate` | `--input <JSON_OBJECT>` | Input to price |
| `list-model-jobs` | `--limit <N>` / `--cursor <VALUE>` | Cursor pagination |

```bash
hedra-cli models list --modality video
hedra-cli models estimate --model veo-31 --input '{"prompt": "a fox", "aspect_ratio": "16:9"}'
```

### `files`

| Command | Description | Endpoint |
|---------|-------------|----------|
| `hedra-cli files upload` | Upload a file for reference inputs | `POST /files` |

```bash
# Upload, then use the returned URL as image / audio / video input on submit
hedra-cli files upload --file ./headshot.png
```

`--file` also accepts `@PATH`, `-` for stdin, and `\@LITERAL` to pass a literal `@`.

### `keys`

| Command | Description | Endpoint |
|---------|-------------|----------|
| `hedra-cli keys list` | List keys (no secrets) | `GET /keys` |
| `hedra-cli keys revoke` | Revoke a key | `DELETE /keys/{key_id}` |

| Command | Flag | Description |
|---------|------|-------------|
| `revoke` | `--key-id <STRING>` | Target key |

Create and rotate keys on the [API keys page](https://www.hedra.com/develop/api-keys) of the developer console. `POST /keys` and `POST /keys/{key_id}/rotate` accept only a signed-in console session, so the CLI has no command for either.

### `tokens`

| Command | Description | Endpoint |
|---------|-------------|----------|
| `hedra-cli tokens create` | Mint an ephemeral browser token | `POST /tokens` |

| Flag | Description |
|------|-------------|
| `--ttl-seconds <N>` | Token lifetime |
| `--scopes <VALUE>` | Subset of the minting key's scopes |

### `billing`

| Command | Description | Endpoint |
|---------|-------------|----------|
| `hedra-cli billing get-balance` | Current credit balance | `GET /balance` |
| `hedra-cli billing get-usage` | Usage over a time range | `GET /usage` |

| Command | Flag | Description |
|---------|------|-------------|
| `get-usage` | `--start <VALUE>` / `--end <VALUE>` | Time range |
| `get-usage` | `--group-by <VALUE>` | Aggregation dimension |

```bash
hedra-cli billing get-usage --start 2026-08-01 --group-by model
```

### `webhooks`

| Command | Description | Endpoint |
|---------|-------------|----------|
| `hedra-cli webhooks get-public-key` | ed25519 public key for signature verification | `GET /webhooks/public-key` |
| `hedra-cli webhooks get-default` | Read the account-wide default webhook | `GET /webhooks/default` |
| `hedra-cli webhooks put-default` | Set the default webhook | `PUT /webhooks/default` |
| `hedra-cli webhooks delete-default` | Remove the default webhook | `DELETE /webhooks/default` |
| `hedra-cli webhooks test-default` | Send a test delivery | `POST /webhooks/default/test` |
| `hedra-cli webhooks list-deliveries` | Delivery history | `GET /webhooks/deliveries` |
| `hedra-cli webhooks redeliver` | Replay a delivery for one job | `POST /webhooks/deliveries/{job_id}/redeliver` |

| Command | Flag | Description |
|---------|------|-------------|
| `put-default` | `--url <STRING>` / `--enabled <BOOLEAN>` | Destination and on/off |
| `list-deliveries` | `--limit <N>` / `--cursor <VALUE>` | Cursor pagination |
| `redeliver` | `--job-id <STRING>` | Job whose delivery to replay |

### `log-drains`

Stream structured request logs to an external sink.

| Command | Description | Endpoint |
|---------|-------------|----------|
| `hedra-cli log-drains list-log-drains` | List drains | `GET /log-drains` |
| `hedra-cli log-drains create-log-drain` | Create a drain | `POST /log-drains` |
| `hedra-cli log-drains get-log-drain` | Drain detail | `GET /log-drains/{drain_id}` |
| `hedra-cli log-drains update-log-drain` | Update a drain | `PATCH /log-drains/{drain_id}` |
| `hedra-cli log-drains delete-log-drain` | Delete a drain | `DELETE /log-drains/{drain_id}` |
| `hedra-cli log-drains test-log-drain` | Send a test batch | `POST /log-drains/{drain_id}/test` |

| Command | Flag | Description |
|---------|------|-------------|
| `create-log-drain` / `update-log-drain` | `--url <STRING>` / `--name <STRING>` / `--enabled <BOOLEAN>` | Destination, label, on/off |
| `create-log-drain` / `update-log-drain` | `--format-param <STRING>` / `--headers <VALUE>` / `--batch-size <N>` / `--secret <STRING>` | Payload format, extra headers, batching, signing secret |
| `get-log-drain` / `update-log-drain` / `delete-log-drain` / `test-log-drain` | `--drain-id <STRING>` | Target drain |

### `workspaces`

Local credential management across workspaces. The CLI holds one API key per workspace
you have logged into, and `select` switches which one is the active credential.

| Command | Description |
|---------|-------------|
| `hedra-cli workspaces list` | List accessible workspaces. `active` carries `*` on the current credential and `api_key` names the key held for each — the ones `select` can switch to offline. This is the default — bare `hedra-cli workspaces` runs it |
| `hedra-cli workspaces select --workspace-id <ID>` | Make that workspace's key the active credential, and report the result as an object (`active`, `api_key`, `workspace_id`, `workspace_name`) |

Both emit through the standard output pipeline like every generated command, so
`--format` / `--query` / `--quiet` apply (table on a TTY, JSON when piped). The listing
is what `hedra-cli auth login` prints once the browser round-trip completes, so the
post-login summary and `workspaces list` are the same view.

`select` is offline when a key for the target is already held; otherwise it launches a
browser login hinted at that workspace's organization and makes the freshly minted key
active. Note that `HEDRA_API_KEY`, if set, shadows the keyring — the CLI warns when that
would make the selected workspace not the one actually used.

### `sandbox`

GPU sandboxes. The control commands (`create`, `update`, `ls`, `get`,
`stop`, `gpus`, `quota`, `events`, `secrets`, …) come from the API spec; [reference.md](reference.md) lists their
flags. The verbs below are hand-written. Each stream verb keeps a stream open to the
sandbox through the sandbox broker, `restart` waits for the replica it restarts, and
`wait` waits for a sandbox to run.
`SANDBOX` is a name or a `sandbox_` id.

| Command | Description |
|---------|-------------|
| `hedra-cli sandbox exec <SANDBOX> [-t] [-n] [--env K=V] -- <COMMAND>…` | Run a command and relay its stdin, stdout, stderr and exit code |
| `hedra-cli sandbox shell <SANDBOX>` | Open an interactive shell |
| `hedra-cli sandbox shell --image <REF> [--gpu <MODEL:COUNT>] [--replicas N] [--spot]` | Create a sandbox for one shell, and stop it when the shell ends |
| `hedra-cli sandbox logs <SANDBOX> [-f]` | Print the main process's output; `-f` keeps following it |
| `hedra-cli sandbox attach <SANDBOX>` | The same as `logs -f` |
| `hedra-cli sandbox cp <SRC> <DST>` | Copy files in or out; one side is `<SANDBOX>:<PATH>` |
| `hedra-cli sandbox port-forward <SANDBOX> <LOCAL:REMOTE>` | Forward a local port to a port in the sandbox until Ctrl-C |
| `hedra-cli sandbox restart <SANDBOX> [--replica N] [--no-wait]` | Restart one replica in place and wait for it to run again |
| `hedra-cli sandbox wait <SANDBOX> [--timeout DURATION]` | Wait until every replica is running |

Each verb's `--help` lists its exit codes.

#### Stop a sandbox when its work is done

Hedra charges a sandbox's GPU time until the sandbox stops. `sandbox get` shows which of
these ended it:

- **A job that runs to completion:** make it the `--command`. The sandbox ends when the
  command exits (`exited`, or `instance_failed` for a nonzero exit), unless `--restart`
  restarts it.
- **A job you run with `exec`:** create the sandbox with `--idle true --stop-after-inactive-seconds N`,
  and it stops `N` seconds after the last session ends (`inactive`). Keep the job in
  the foreground: a process left running after its session ends is not activity.
- **A program outside the sandbox:** have it run `sandbox stop --sandbox <SANDBOX>`
  (`caller_stopped`). An endpoint token cannot stop a sandbox.
- **Nothing else:** `--ttl-seconds` stops it at its end time (`ttl_ended`).

#### End times

`sandbox create --ttl-seconds N` sets an end time `N` seconds after the create, from 120
to 31,536,000 (365 days). Without `--ttl-seconds` the sandbox has no end time, and runs
until one of the stops above. `sandbox update` moves a running sandbox's end time, or
removes it with `null`:

```bash
hedra-cli sandbox update --sandbox train --ttl-ends-at 2026-12-02T10:00:00-08:00
hedra-cli sandbox update --sandbox train --ttl-ends-at null
```

`sandbox shell --image` keeps its own end time, `--max-duration`, 24 hours by default.

#### Waiting for a sandbox to run

`hedra-cli sandbox wait <SANDBOX>` waits until every replica is `running` and none is
`restarting`, then prints the sandbox on stdout as `sandbox get` prints it, `--format`,
`--query` and `--quiet` included. `sandbox create --json <BODY> --wait` creates the
sandbox and runs the same wait once Hedra answers the create; with `--wait` the request
body is given whole as `--json` (`--json -` reads it from stdin), and the create is
retried under one `Idempotency-Key` as `sandbox shell --image` retries it.

```bash
hedra-cli sandbox create --json "$(cat create.json)" --wait
hedra-cli sandbox wait train --timeout 30m
```

The wait reads the sandbox every 2 seconds for a minute, then every 5, rides out
timeouts, 429s and 5xx answers, and prints each change on stderr.

- It exits 0 once every replica runs.
- It exits 13 when the sandbox stops, ends or fails first (`preempted` among the
  reasons), or when `--timeout` passes while it is still
  starting; 14 when no GPU was free for it (`no_capacity`); 16 when a quota stopped it
  (`quota_exceeded`); 17 when no read answered; 130 on Ctrl-C.
- `--timeout` is 20 minutes by default: past the pool's 15-minute scheduling limit, so
  a sandbox no machine was found for exits 14 rather than timing out. With
  `create --wait` it counts from Hedra's answer to the create, which is retried for up
  to about 6 minutes first.
- A create that may or may not have happened, or that Ctrl-C ended, names the
  `Idempotency-Key` it was sent under: the same `create --wait` with
  `--idempotency-key <KEY>` answers the sandbox it made rather than creating another.
- The sandbox is left as it is whatever the wait comes to, and is billed while it runs:
  the line names the `sandbox stop` that ends it, and on a timeout or Ctrl-C the
  `sandbox wait` that resumes the wait.

`running` means the container started, not that a server inside it is serving yet.

#### Restarting a replica

`hedra-cli sandbox restart <SANDBOX>` restarts replica 0 in place, and `--replica N`
restarts replica N. The replica keeps its replica number, and the other replicas keep
running. Replica numbers follow the rules under [Replicas](#replicas), so check
`sandbox get` first if the platform has replaced an instance.

By default the command waits until the replica runs again: `sandbox get` lists a
replica being restarted as `running` with `restarting: true`, and the wait ends when
`restarting` is false again. It prints its progress on stderr, and then prints the
sandbox on stdout, as `sandbox get` prints it,
`--format`, `--query` and `--quiet` included. With `--no-wait` it prints the sandbox
as soon as Hedra accepts the restart.

- A replica the sandbox does not have exits 19, and a sandbox that is stopping, has
  ended or has failed exits 13. Both are refused before the restart is requested.
- A replica still starting after 15 minutes exits 13, as the stream verbs' start wait
  does.
- Exit 17 means the restart may have happened, so check `sandbox get` before you retry.
  The command exits 17 when a request gets no answer, a timeout (408) or a 5xx, which
  it does not retry, since a second request could restart the replica again. It also
  exits 17 when no read during the whole wait shows the replica restarting.
- A sandbox still being created is retried for up to a minute, then exits 17.

```bash
hedra-cli sandbox restart train --replica 1
hedra-cli sandbox restart train --replica 1 --no-wait
```

#### Spot sandboxes

A spot sandbox runs on a GPU Hedra can reclaim, at a lower price.
`hedra-cli sandbox gpus` lists each model's spot price and whether one is free
(`spot_usd_per_gpu_hour` and `spot_available` in the table; `spot.usd_per_gpu_hour` and
`spot.available` with `--format json`) beside its on-demand ones; a model with no spot
price is not offered spot.

- **Create one:** `sandbox shell --gpu <MODEL:COUNT> --image <REF> --spot`. `sandbox create`
  takes the request's `spot` field as an object:
  `--json '{"spot": {}, …}'`.
- **Hedra can reclaim an instance's GPU at any time.** Without automatic restart, that
  instance ends with the failure reason `preempted`, its disk is lost, and billing for
  that instance stops. Other replicas can keep running. With `sandbox create --restart always`,
  a preempted instance starts again with an empty disk; `last_preempted_at` records the
  preemption. Save what matters outside the sandbox as the work goes.
- **There is no fallback to on-demand.** When no spot GPU is free the sandbox waits
  while a spot machine is launched. It fails with `no_capacity` if none can be launched
  within the scheduling limit; nothing is created at the on-demand price. `shell --gpu --spot` then
  stops the sandbox and exits 255, as it does for any failure before the shell opens. The API
  exposes `on_demand_available` in JSON when it can report retry capacity; create again
  without `--spot` to request on-demand capacity.
- **`sandbox ls` marks a spot sandbox** in its `gpu` column, `b300:1 (spot)`, and
  `sandbox get` shows `spot`. `--format json` prints `spot` as the API sent it: an object
  for a spot sandbox, null otherwise.
- **An API that does not take `spot` yet refuses `--spot`** and creates nothing; leave
  out `--spot` to create the sandbox on demand.

#### Replicas

A sandbox created with `replicas` greater than 1 runs one instance per replica, numbered
from 0. `hedra-cli sandbox get --sandbox <SANDBOX>` lists them under `instances`.

- **Create with several replicas:** use `sandbox create --replicas N` (also accepted in
  `--json '{"replicas": N, …}'`), or `sandbox shell --image … --gpu … --replicas N`. The count is at
  most your workspace's sandbox quota. `shell --image` waits for every replica to run, and
  stops all of them when the shell ends.
- **Reach one replica:** each stream verb takes `--replica N`, which defaults to 0.
  `exec`, `shell`, `attach`, `cp`, `port-forward` and `logs` (including `-f` and the
  stored copy it reads once the replica has stopped) all open their session on that
  replica. They also judge whether the sandbox is ready by that replica's status, not
  replica 0's:

  ```bash
  hedra-cli sandbox exec train --replica 1 -- nvidia-smi
  hedra-cli sandbox logs -f train --replica 1
  hedra-cli sandbox cp ./setup.sh train:/work/setup.sh --replica 1
  ```

- **A replica the sandbox does not have is refused before any stream opens,** and the
  message says how many replicas the sandbox has. That means an `N` the sandbox does
  not list and that is at or past both its `replicas` and its count of listed
  instances. `exec`, `shell` and `cp` exit 255; `logs`, `attach`, `port-forward` and
  `restart` exit 19. With `shell --image`, `--replica` must be below `--replicas`, and this is
  checked before the create, so nothing is paid for.
- **A replacement keeps its replica's number.** When the platform replaces a lost
  instance, the replacement takes the lost instance's number and `instances` lists
  only the replacement, so `--replica N` keeps reaching replica N. The replaced
  instance's own output can no longer be read: `logs --replica N` reads the
  replacement's.
- **A stopped replica stays listed.** When every instance of a replica has stopped,
  `instances` still lists the one that stopped last. `logs` and `attach` read its
  output, while `exec`, `shell`, `cp` and `port-forward` report that it stopped.

### Built-in commands

| Command | Description |
|---------|-------------|
| `hedra-cli auth login` / `logout` / `status` | Manage stored credentials (OS keyring) |
| `hedra-cli completion <bash\|zsh\|fish\|powershell>` | Generate a shell completion script |
| `hedra-cli man` | Generate a man page (roff) |
| `hedra-cli generate-skills` | Generate `SKILL.md` files for AI-agent integration |

## Global flags

Available on every command:

| Flag | Description |
|------|-------------|
| `--dry-run` | Validate locally and print the HTTP request without sending it |
| `--json <JSON\|->` | Supply a request body as JSON (`-` reads stdin) |
| `--params <JSON>` | Merge extra parameters as JSON (overrides individual flags) |
| `--format <FORMAT>` | Output format (see below) |
| `--query <EXPR>` | JMESPath expression applied to the response before formatting |
| `--base-url <URL>` | Override the API base URL |
| `--page-all` | Auto-paginate and stream results as NDJSON |
| `--page-limit <N>` | Max pages to fetch when auto-paginating (default `10`) |
| `--page-delay <MS>` | Delay between page fetches (default `100`) |
| `--user-agent-suffix <TOKEN>` | Product token appended to the User-Agent (e.g. `my-app/1.0`) |
| `--schema` | Print a machine-readable JSON schema for this scope |
| `--spec` / `--spec-raw` | Print the effective / byte-exact embedded OpenAPI spec |
| `--spec-version <VALUE>` | Override the `X-Hedra-Spec-Version` header (default: the bundled spec's version) |
| `--no-extract` | Print the full response body instead of the extracted return value |
| `--no-retry` | Disable this operation's declared retries, including on network errors |
| `--no-pager` | Disable the pager on interactive terminals |
| `--debug` | Dump the HTTP request and response to stderr |
| `-q, --quiet` | Suppress stdout on success (errors still go to stderr) |
| `-h, --help` / `-V, --version` | Help / version |

Not every flag applies to every command — `--json`, `--page-*` and `--no-extract` appear
only where they make sense (request bodies, list endpoints).

## Output formats

`--format` controls rendering: `json`, `table`, `yaml`, `csv`, `raw`, `jsonl`, `http`.
The default is `table` when stdout is a TTY and `json` when piped; override the default
with `HEDRA_CLI_OUTPUT`. `raw` emits the unmodified response bytes; `jsonl` emits NDJSON
(arrays flattened); `http` emits the full response like `curl -i`.

```bash
hedra-cli models list --format table
hedra-cli models list --format json | jq '.data[].id'
```

## Pagination

For list endpoints, `--page-all` follows cursor pages automatically and streams each
result as a line of NDJSON; bound it with `--page-limit` and pace it with `--page-delay`:

```bash
hedra-cli jobs list --page-all --page-limit 5
```

## Environment variables

| Variable | Description |
|----------|-------------|
| `HEDRA_API_KEY` | API key (`<key_id>:<secret>`, sent as `Authorization: Bearer …`). Shadows the keyring |
| `HEDRA_CLI_BASE_URL` | Override the API base URL |
| `HEDRA_ENV` | Target environment: `prod` (default) or `staging`. Selects the API resource base, the login/auth discovery origin, and (for `staging`) derives the API base URL unless overridden |
| `HEDRA_CLI_OUTPUT` | Default output format when `--format` is not given |
| `HEDRA_CLI_USER_AGENT_SUFFIX` | Product token appended to the User-Agent (`--user-agent-suffix` wins) |
| `HEDRA_CLI_CA_BUNDLE` | Path to a PEM file with extra trust roots (or `SSL_CERT_FILE`) |
| `HEDRA_CLI_INSECURE=1` | Skip TLS verification (debugging only) |
| `HEDRA_CLI_PROXY` | HTTP(S) proxy URL |
| `HEDRA_CLI_TIMEOUT_SECS` | Total request timeout in seconds |

The nearest `.env` file, in the working directory or a parent, is loaded on startup. A `.env`
can set only these keys, compared in any letter case: `HEDRA_ENV`, `HEDRA_CLI_OUTPUT`,
`HEDRA_CLI_LOG`, `HEDRA_CLI_RETRIES`, `HEDRA_CLI_TIMEOUT_SECS`,
`HEDRA_CLI_CONNECT_TIMEOUT_SECS`, `HEDRA_CLI_USER_AGENT_SUFFIX` and `NO_COLOR`. The CLI
ignores every other key in a `.env`, including `HEDRA_API_KEY` and the other `HEDRA_*`
settings (the base URL, proxy, TLS, pager and log-file settings, and the login endpoint
overrides), and names the ignored `HEDRA_*`, proxy, trust-store and pager keys in one line on
stderr. If you set one of those yourself, set it in your shell. A `.env` that sets
`HEDRA_CLI_BASE_URL` stops the command with an error (exit code 3) before it sends any request,
rather than letting it run against the default API. Standard `HTTPS_PROXY` / `HTTP_PROXY` /
`NO_PROXY` / `SSL_CERT_FILE` are honored when exported from the shell. A `.env` cannot choose
the API key, so a checkout you did not write cannot swap the key `auth login` stored for one
of its author's; to use another key, export `HEDRA_API_KEY` in your shell. A `.env` written for
the Hedra SDKs, which read `HEDRA_API_KEY` from it, therefore has the CLI name that key on
stderr and keep using the stored one; exporting the key in your shell makes the CLI use it
instead of the stored one, in every directory. A `.env` can still set `HEDRA_ENV`, so one that pairs
`HEDRA_ENV=staging` with a staging key sends the stored key to staging; with `HEDRA_ENV` in a
`.env`, export the key for that environment in your shell.

Known limitations of `.env` loading:

- The CLI reads a `.env` in any parent directory of the working directory, including one
  another local user could write on a shared host.
- A `.env` value can copy any variable exported in your shell with `${NAME}`, so a `.env` can
  place the value of an unrelated exported variable into one of the keys above.

## Shell completion

```bash
# zsh — add to a directory on your $fpath
hedra-cli completion zsh > ~/.zfunc/_hedra-cli

# bash
hedra-cli completion bash > /etc/bash_completion.d/hedra-cli
```

## Attribution

This CLI is generated by [Fern](https://buildwithfern.com), and the generator vendors
its Rust CLI runtime — **`fern-cli-sdk`** — directly into this repository. That runtime
is the source under [`src/`](src/), built as the `fern_cli_sdk` library target declared
in [`Cargo.toml`](Cargo.toml); it provides the argument binding, HTTP transport,
authentication, output formatting and paging that back every `hedra-cli` command.

`fern-cli-sdk` is licensed under the **Apache License, Version 2.0**. Because its source
is copied into this repository rather than consumed as an external dependency, Apache-2.0
requires that the notice be retained here. The full license text is in
[`LICENSE`](LICENSE) at the repository root, and `hedra-cli` itself is released under the
same license (`license = "Apache-2.0"` in `Cargo.toml`).

You may not use this software except in compliance with the Apache License. Unless
required by applicable law or agreed to in writing, software distributed under the
License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND,
either express or implied. See the [`LICENSE`](LICENSE) file for the specific language
governing permissions and limitations.
