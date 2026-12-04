# Weather forecasts and feed headlines

The Open-Meteo and RSS/Atom plugins run in the shared Wasm host.
Their metadata defines connection forms and reusable component templates.
This design describes local registration. For signed packages, see [plugin management](plugin-management.md). The public plugin contract remains experimental.

![Current weather, hourly/daily forecasts, and RSS headlines](images/weather-rss-display.png)

This actual Chromium screenshot uses deterministic local fixtures, including
fictional headlines and a clock pinned to November 2023. It is not a photograph
of the panel or a live forecast. The independent live-weather check is recorded
below.

## Host additions

| Structure | Responsibility |
| --- | --- |
| `SettingInput::Number` | Finite decimal values with inclusive bounds. Used for coordinates |
| `SettingInput::Url` | Absolute HTTP(S), no credentials/fragments, at most 2048 bytes |
| `ComponentTemplate` | Stable ID, name, and ordinary validated `Component` |
| `Component.label` | Optional editable name, separate from stable identity and displayed content |
| `Publication` | Primary dataset, optional observation/polling metadata, and up to seven additional datasets |
| `ConnectionData.additional_snapshots` | Additional cached datasets committed with the primary result |
| Registration `source_setting` | Explicit host permission to grant the origin of a required URL setting |
| Registration `origin_interval_secs` | Shared-origin spacing, separate from each connection's polling interval |

Templates use the connection placeholder `template` in field bindings. The
browser clones the component, generates a fresh component ID, substitutes the
chosen connection ID, and names it from the connection/template labels. It scans
eight-pixel positions for free space. Failure leaves the layout intact. Text,
font sizes, positions, and bindings remain editable with the existing builder.
Template geometry and bindings are validated before metadata reaches the UI.

The optional `publish_with_metadata` host call accepts one JSON `Publication`.
IDs must be unique across its datasets. The combined publication remains bounded
by 64 KiB. The primary `observed_at` contributes to freshness. Additional
forecast datasets use successful fetch time unless their IDs have explicit
entries in `additional_observed_at` (used by Luas for arrival observations).
`min_poll_secs` is a lower-bound hint of 1–604800 seconds and cannot shorten connection/provider cooldowns.

Legacy `publish` still accepts one plain dataset. Both calls share a single
publication slot, and a trap or nonzero guest status discards the entire result.
The host updates all cached snapshots atomically. Failure or reconfiguration
keeps the previous datasets and marks each stale. Successful empty results
replace old content. Snapshot/catalog/cache byte limits still apply to the
complete merged data, including fixtures.

```mermaid
sequenceDiagram
    participant User
    participant Host
    participant Guest as Compiled plugin
    participant HTTP as Shared HTTP client
    participant Disk
    participant Renderer
    User->>Host: Save typed connection settings
    Host->>Host: Validate source grant and reserve polling deadline
    Host->>Guest: Settings and permitted source URL
    Guest->>HTTP: One bounded GET
    HTTP-->>Guest: Response bytes
    Guest->>Host: Atomic publication and polling metadata
    Host->>Host: Validate all datasets and generation
    Host->>Disk: Persist cache and deadlines
    User->>Host: Add a connection template and save layout
    Host->>Renderer: Render bound snapshots
    Renderer-->>Host: Desired frame
    Note over Host,Renderer: The refresh controller owns display updates
```

A URL-setting registration grants one exact scheme/host/effective port per
invocation, using the saved settings at claim time. The grant is not expanded
by links or XML content. The claim retains its original origin, so late HTTP
429/503 hints still apply to that origin after a configuration change. Origins
share their configured spacing and provider backoff. Expired deadlines are
removed before reserving another request. Active deadlines survive restarts.

## Weather

`plugins/weather` requests current conditions, hourly forecasts, and daily
forecasts in one Open-Meteo GET. Coordinates and a display label are independent.
The label is not geocoded. The API selects the location's timezone. Forecast
labels use the shared compiled timezone database and explicit Unix timestamps,
not the browser timezone or a fixed UTC offset.

| Dataset | Contents |
| --- | --- |
| `current-weather` | Celsius temperature/feels-like, humidity, wind in km/h, condition code, day flag, display temperatures, condition text/symbol, rain summary, observation metadata and attribution |
| `hourly` | Up to 48 upcoming hourly endpoints with local labels, temperature, combined rain/showers amount, precipitation probability, condition code/text |
| `daily` | Up to seven local dates with minimum/maximum temperatures, precipitation total/probability, and condition code/text |

Raw measurements keep their declared units. Choosing Fahrenheit changes the
`display-*` temperature strings and leaves numeric Celsius fields suitable for
consistent bindings. Null measurements remain null. Unknown weather codes use
an unavailable description and question-mark symbol. Schema, unit, time ordering,
timezone, and array-length errors fail the invocation and retain last good data.

The rain summary selects the first upcoming hour that meets both thresholds.
Rain plus showers must reach 0.1 mm. Rain probability must reach the configured threshold (50% by default).
Open-Meteo's precipitation fields describe the preceding hour at each endpoint.
The summary therefore shows that window, or “this hour” for its remaining
portion. A future date is included where needed. Missing earlier rain/probability
data produces “Rain timing unavailable”. It never becomes a claim of dry weather.
This is a forecast window, not a precise rain-onset prediction. Hourly data
requests include one extra endpoint so filtering the elapsed/current endpoint
can still supply the configured number of upcoming periods.

Weather datasets publish semantic `icon-key` values, and new templates use static
monochrome Meteocons stored with the plugin. Current/hourly clear conditions use
the provider day/night flag. Legacy font-symbol fields remain available for
existing layouts. See [plugin-owned icons](plugin-icons.md) for assets, mappings,
validation and editor behaviour. Attribution and conversion/rounding notices
remain in each weather template.

The free endpoint is restricted to non-commercial use and its data require
attribution under CC BY 4.0. Polling defaults to 900 seconds, with a 600-second
connection floor. The example live registration spaces weather-origin requests
by 30 seconds. This leaves headroom under the published quotas for ordinary
single-host use, but does not account for other applications sharing the IP.
Provider terms and data licensing are distinct from Paperphase's code licence.
These choices were checked on 2026-11-11 against the
[API documentation](https://open-meteo.com/en/docs),
[terms](https://open-meteo.com/en/terms), and
[data licence](https://open-meteo.com/en/licence).

## RSS and Atom

`plugins/rss` reads public UTF-8 RSS 2.0 and Atom feeds, preserving publisher
order. A streaming XML reader tracks namespace, depth, XML base URL, entry, and
the field currently being captured. It supports text, CDATA, standard XML
references, Atom HTML/XHTML titles, relative links, and alternate Atom links.
HTML title markup becomes plain text. Article bodies and images are not fetched.

The parser rejects DTDs, unsupported encodings, malformed XML, wrong roots,
unknown entities, excessive nesting, and exhausted budgets. Bounds are 1 MiB
response bytes, 32 levels, 200000 events, 512 examined entries, 16 KiB per captured
field, and at most 20 retained titled entries, enough for a full page.
The plugin asks for a 1 MiB buffer with `http_get_bounded`. The host uses the
smaller of that buffer and the binding's `work_budget`, so the shipped binding
registers 1 MiB and 500 million fuel. A 512-item news feed, the heaviest the
plugin accepts, uses about 73 million fuel. Bindings without a budget keep the
64 KiB and ten-million-fuel defaults. UTF-8-safe truncation bounds
individual titles to 512 bytes. Parsing continues after the retained-item limit
so malformed trailing XML cannot replace good cached content.

Entries are deduplicated by ID, then link, then title. Safe article links are
resolved but never requested. The `headlines` dataset has one row per retained
entry, with `title`, `link`, `published`, `feed-title`, `source`, and an
aggregate `headlines` string. The aggregate combines the feed title and selected
headlines in one field for the first template. It is stored in the first row only,
and later rows hold an empty string, so output grows linearly with the item count.
The aggregate stops at whole headlines before the host's 4,096-byte text limit.
List elements can also bind to individual rows. Missing publication dates remain null.
Dates do not control item ordering or snapshot freshness.

RSS channel TTL raises the next polling deadline. It cannot lower the
900-second connection floor. A TTL above seven days is rejected rather than
silently fetched earlier. Valid empty feeds publish zero rows and render the
normal empty-result state. A feed with entries but no usable titles fails and
keeps previous content. Authentication, redirects, RSS 1.0/RDF, non-UTF-8 feeds,
HTTP conditional requests, skip-hour/day rules, and automatic headline rotation
are not implemented. Publisher access/attribution requirements still apply.
Format references: [RSS 2.0](https://www.rssboard.org/rss-specification) and
[Atom](https://www.rfc-editor.org/rfc/rfc4287).

### Combined headlines

The host derives a `combined-headlines` snapshot for each enabled RSS connection
with a group name. Members share their most recent cached headlines. Publication
times in RSS or Atom format sort newest first. Feed position breaks ties and
interleaves undated items. Matching article URLs (ignoring fragments) appear
once. Items without a URL use their normalised title for deduplication.

The bound connection sets the one-to-five headline limit. The earliest source
expiry controls the group's stale status. An unavailable member marks partial
results, and an entirely empty, successful group shows “No headlines”. Group
membership and templates ship in the host, using fields already emitted by
the RSS Wasm plugin. The group performs no network requests.

## Startup diagnostics

Templates remain available without an executable module, so an offline layout
can be prepared. When a plugin is missing, its connection still shows Fetch as disabled and explains how to set it up.
The template label also identifies the missing plugin. Connections offers the registration command.
The workspace API exposes `clock_fixed`. Configured live integrations show a
warning when `--now` pins polling/freshness time. Neither warning changes the
saved layout, grants new network access, or bypasses a cooldown.

![Unloaded plugin and fixed-clock setup guidance](images/plugin-setup.png)

## Validation and next work

The full Rust check script and browser suite exercise the actual compiled guests,
not substituted host implementations. Tests cover decimal and URL validation, template rebinding, rejection of multiple publications, metadata limits and atomic results.
Forecast checks cover arrays, local times and null values. Feed checks cover parsing limits, origin grants, persistent TTL, empty results and stale caches.
Other tests compare the preview with the completed frame.
The full script passed 108 Rust tests, formatting, host/guest Clippy and three
guest builds on x86-64 Linux. TypeScript/frontend builds and all 13 Chromium
flows passed. The 48-hour compiled weather fixture remained within the existing
fuel budget. Mermaid diagrams rendered and actual screenshots were reviewed.
A live Open-Meteo request through the guest returned fresh current conditions,
24 upcoming hourly periods and three daily forecasts on 2026-11-11. RSS tests
use local RSS/Atom fixtures. Publisher-specific live validation remains separate.
See [the changelog](../../changelog.md).

The user prioritised [Luas](luas.md) next. Air quality remains planned as a
separate plugin from weather so failures and polling
can be independent. Historical storage, chart/list builder nodes, package
installation, and the AI authoring skill remain pending. Zero 2 W memory/runtime
measurements, Google account setup, and physical display behaviour still need
their own validation.

See [setup and operation](../usage/weather-and-rss.md).
