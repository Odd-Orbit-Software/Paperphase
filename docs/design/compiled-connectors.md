# Compiled connections and polling

The Rust host executes a registered Wasm module with the settings from its saved connection.
Automatic polling and **Fetch now** update cached datasets. Display refresh reads that cache.
This design describes local registration and the simulator. The [plugin manager](plugin-management.md) also supports signed packages.
The public plugin contract remains experimental.

![Compiled temperature connector after fetching through the running editor](images/compiled-connector.png)

This actual Chromium screenshot uses the compiled Rust example and a local
18.5 °C API fixture. The example publishes a Fahrenheit display value from its
connection settings. It is not a live weather integration or a panel photograph.

![Completed simulator frame with a field bound to the compiled connector](images/compiled-display.png)

The lower component displays the fetched `display-temperature` value through
the same renderer as the rest of the layout.

## Registration and execution

`--connector-bindings` reads a version-1 registration file with up to 32 bindings:

| Field | Meaning |
| --- | --- |
| `connector_id` | An existing settings-definition ID, unique in this file |
| `wasm` | Portable binary module, relative to the registration file or absolute |
| `source_url` | Explicit HTTP(S) source and exact scheme/host/effective-port grant |
| `source_setting` | Alternative to a fixed URL: name of a required URL setting |
| `origin_interval_secs` | Optional origin spacing, 1–86400 seconds. Defaults to the definition's minimum polling interval |
| `stale_after_secs` | Fetch-age threshold, 1–604,800 seconds |

Exactly one fixed URL or URL setting is required. The
[weather/RSS layer](weather-and-rss.md) now exercises dynamic RSS origin grants,
explicit origin spacing, atomic additional datasets, observation timestamps,
publication polling hints, and connection templates. These extend the
experimental ABI while retaining the legacy single-dataset call.

The host creates one `PluginRuntime` before entering Tokio, then validates and
compiles each module once. All connections share its HTTP client and compiler.
Each invocation receives a fresh Wasmtime store and quotas. No publisher-supplied
native cache is deserialised. A single execution semaphore limits active guests
to one. Blocking workers perform guest/HTTP work without blocking async workers.

Service executions allow one HTTP attempt per invocation, preserving the
shared-origin polling floor even if a guest tries a second request. The standalone
foundation harness retains its four-request test limit. The module limit is 2 MiB. Guest memory is limited to 32 MiB and the guest stack to 512 KiB.
Each invocation has ten million fuel units by default. Requests have a three-second deadline. Responses and publications each have a 64 KiB limit by default. A binding's `work_budget` can raise the response limit to 8 MiB and the fuel to 500 million. Fuel limits the instructions a plugin runs, so a faulty plugin cannot occupy the CPU. These are
experimental limits, not Pi measurements.

The runtime classifies failures it can explain as a `FetchFailure`: fuel
exhausted, response too large, an HTTP status, or an unreachable source. The
source status shows that cause to the owner without any response data. Other
plugin failures keep the generic message. Saving changed settings clears the
connection's failure backoff, so the new settings are tried promptly. The
connector's minimum interval and any provider `Retry-After` deadline still
apply.

The `paperphase_v0` ABI adds `settings_json(pointer, capacity)`. It copies at most
16 KiB of the connection's normalised JSON settings, including that connection's
secrets. The SDK exposes `settings()`. Existing guests using the original imports
remain supported. The updated temperature example needs the new host call.

An origin grant is not a URL-path or resolved-IP restriction. A registered connector can read its own credentials and use its permitted origin.
The sandbox cannot stop a connector from publishing those credentials in its output. Other
connections' settings, files, arbitrary sockets, and hardware are not exposed by
the guest API. The host returns only generic fetch errors, not guest/provider
payloads, and `RunConfig` debug output omits settings and the full source URL.

## Durable state and scheduling

The existing private connection file adds optional `data` and `origin_deadlines`
maps. Older settings-only files load with empty maps.

| State | Role |
| --- | --- |
| Configuration revision | Advances only for connection Save/Delete, preserving editor conflict checks |
| Per-connection generation | Changes on configuration edits/recreation, invalidating old invocations |
| `ConnectionData` | Latest snapshot, attempt/due/retry times, failure count, generic error |
| In-flight flag | Runtime-only state, cleared on restart |
| Origin deadline | Persisted cooldown shared by all bindings using the origin |
| Data epoch | Runtime counter invalidating old previews/completions without changing layout revisions |

Each second the fetch scheduler chooses the earliest eligible enabled connection.
Manual fetching can run before its normal polling time, but must satisfy the
same connection/origin cooldown and execution slot. Disabled/unregistered sources
are rejected. Busy or ineligible requests do not accumulate an unbounded queue.

Before contacting a source, the host persists the attempt, next automatic time,
and cooldown. The origin floor is the largest definition minimum among bindings
for that origin. Consequently, adding another connection or deleting/recreating
an ID cannot reset that origin's budget. Operators still need to verify a real
provider's allowances before configuring its definition.

On failure, retry delay starts at the configured polling interval and doubles,
capped at the larger of one hour or the configured interval. HTTP 429/503 trigger
shared-origin backoff. Retry-After accepts delay-seconds or an HTTP date, following
[HTTP semantics](https://www.rfc-editor.org/rfc/rfc9110.html#name-retry-after).
Longer provider delays are preserved beyond the normal backoff cap. The runtime's
`run_observed` returns these hints even when the invocation traps. Hints are
isolated per invocation. Editing settings does not clear a cooldown.

```mermaid
sequenceDiagram
    participant UI as Browser
    participant Host
    participant Guest as Compiled connector
    participant API as Granted source
    participant Disk
    participant Display as Simulated display
    UI->>Host: Save settings or Fetch now
    Host->>Host: Check enabled state, generation, slot and cooldown
    Host->>Disk: Persist attempt and origin deadline
    Host->>Guest: Run with this connection's settings
    Guest->>Host: HTTP GET
    Host->>API: One bounded request
    API-->>Host: Data or failure with retry hint
    Host-->>Guest: Bounded response or trap
    Guest-->>Host: Typed dataset or failure
    Host->>Disk: Commit cache or retain last good data with backoff
    Host-->>UI: Redacted status and available dataset metadata
    Host->>Display: Render latest saved layout through quiet-hours gate
```

## Publication, races, and recovery

Success replaces the connection's latest snapshot and clears its error/failures.
Empty rows are a successful result, replacing an older nonempty result. Failure
retains the previous snapshot and marks it stale. Observation time is not yet
part of this guest result: the service records successful fetch time. Real
integrations still need to account for provider observation timestamps.

Before accepting a completion, compare its captured generation with the current
record. Edited, disabled, removed, or recreated connections discard old data.
Provider retry hints still update the shared origin budget even when the old
connection's data is discarded.

Config edits and fetch completions share the connection mutex, so a fetch cannot
overwrite newer settings. Successful cache publication advances the data epoch
and marks display evaluation pending. Rendering captures a combined fixture/cache
snapshot and epoch. Queueing and simulated completion reject an outdated epoch,
preventing an old frame from overwriting newer data. Layout revision and data
epoch therefore have different purposes. The browser refreshes its dataset catalog
when data changes, including while the display is paused, and preserves form and
layout drafts during those updates.

Caches are limited to 512 KiB in aggregate. The entire pretty-printed connection
file must remain below 1 MiB. Results that do not fit retain previous cached data
and report a budget error. There is one latest dataset per connection, not history
or multiple publication channels.

The shared atomic writer checks its final encoded size against the reload limit
before touching the destination. This also protects layouts whose normalised
representation is larger than their incoming request.

If an attempt cannot be persisted, no HTTP request starts. If the host cannot save completion, it keeps the old dataset and holds the retry metadata in memory.
Fetching resumes after the host writes that metadata. Background retries
recover writable storage. A power loss before writing a newly observed hint can
lose that hint. The earlier persisted attempt deadline remains. Provider-specific
interrupted-request recovery is still integration work.

The connection file remains owner-only plaintext, now including cached data and
rate state. Back up the whole file. Restart reuses its successful data and durable
deadlines. The simulator renders this cache at startup. It does not restore a
physical panel's retained framebuffer.

## UI and validation

Connections shows waiting/fetching/ready/empty/stale/error/disabled states and
Fetch now eligibility. Fetch uses saved settings, including when a form has local
edits. Shared cooldowns can disable another connection's button. Connection labels
appear in dataset choices, while bindings retain stable IDs. Refresh display
renders saved content without fetching and still honours quiet hours.

The temperature example reads location/units settings and publishes raw Celsius
`temperature`, formatted `display-temperature`, and `location`. A null source
temperature produces empty rows. Malformed/missing values fail. The Rust
`demo-source` command serves deterministic input for local review.

Tests cover settings buffers, per-invocation retry hints, success/failure/empty
data, shared cooldowns, edited/recreated records, stale-frame races, cache bounds,
storage failures, quiet hours, and account-scoped data. CLI integration tests run
the compiled Rust guest through a real local HTTP source and restarted service.
Chromium fetches through that guest, binds its field, saves, and compares preview
and completed PNGs. Pi budgets, real provider rules/OAuth, installation, histories,
multiple datasets per invocation, and physical refresh policy remain pending.

See [running a compiled connector](../usage/compiled-connectors.md).

Additional datasets can now declare their own observation times through
`Publication.additional_observed_at`. The optional map is bounded to declared
additional IDs and is persisted on those snapshots. Luas uses the same observation
for its board and arrivals. Weather's future forecast datasets retain fetch-time
freshness. Eligible automatic requests are ranked by their own polling deadline
so shared-origin spacing does not starve later connection IDs. See [Luas](luas.md).
