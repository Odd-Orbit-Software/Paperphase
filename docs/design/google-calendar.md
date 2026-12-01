# Google Calendar

The host owns account linking, OAuth client configuration, tokens and renewal.
The Wasm plugin receives a calendar selection, privacy settings and a constrained
Google events endpoint. The host attaches an access token to requests to the
fixed `https://www.googleapis.com` origin; credentials are not guest settings or
published data. Google Calendar uses the existing shared HTTP pool, scheduling,
provider backoff, cache and display refresh policy.

## Shared Google onboarding

Normal setup uses the operator's confidential Web client on the public service
at `https://auth.paperphase.oddorbit.software`. Each Pi keeps its own account
store, PKCE verifier and token set. No shared client secret is distributed in
source, Pi images, Wasm modules or releases. Private-client accounts remain
supported and reconnect/renew through their original client.

```mermaid
sequenceDiagram
    participant B as Browser on the owner's LAN
    participant P as Originating Pi
    participant S as Public connection service
    participant G as Google
    B->>P: Connect with Google
    P->>P: Generate PKCE verifier
    P->>S: Begin (return address, S256 challenge)
    S-->>P: Google URL, opaque state, separate capability
    P->>P: Keep verifier and capability in memory
    P-->>B: Google URL (no capability)
    B->>G: Approve two read-only Calendar permissions
    G-->>B: Redirect to public callback (code, state)
    B->>S: Follow callback
    S->>S: Hold code in bounded pending session
    S-->>B: Redirect to original Pi (one-use ticket, state)
    B->>P: Follow LAN callback
    P->>P: Consume pending state; check exact host and expiry
    P->>S: Exchange (ticket, capability, PKCE verifier)
    S->>G: Code + confidential client + PKCE verifier
    G-->>S: Access and refresh tokens
    S-->>P: Tokens and signed refresh proof over HTTPS
    P->>G: Read calendars directly
    P->>P: Seal credentials; preserve stable account ID
    P-->>B: Clean editor URL and chosen-account calendar form
```

Pending sessions expire in ten minutes and are swept every second as well as
on requests. The service holds at most 256 sessions, the Pi at most eight. The
service stores only the capability hash, PKCE challenge, private return address,
expiry and temporary code/ticket. It deletes the session before contacting the
token endpoint. Restart cancels in-flight logins. A separate Pi, a wrong host,
wrong verifier/capability, expired state or replay cannot complete the session.
The service never connects to a LAN return address; the browser reaches its own
Pi, including when several owners use identical private IP addresses.

States/capabilities/results have independent random 256-bit values with versioned
prefixes. Browser callbacks carry no Google code in the shared flow. Responses
have no-store/no-referrer, restrictive CSP and no URL/body logging. API bodies
and token responses are bounded at 32 KiB, provider token requests time out at
ten seconds and reject redirects. Fixed error codes replace provider text.
Rate windows last one minute with 30 begins or 120 exchanges/renewals per peer
and route, at most 2048 windows. Caddy's private network is the trust boundary
for validated forwarded IPs. Deployment must prevent proxy/debug request logs.

## Renewal and private accounts

Shared accounts persist `refresh_proof` alongside their individual refresh token.
The proof is an HMAC-SHA256 envelope over version, shared client ID hash and
refresh-token hash. A persistent operator-mounted 32-byte signing key verifies
it without a user database. Renewal sends token/proof over HTTPS; the service
passes the refresh token to Google's fixed endpoint, returns tokens and issues
a proof for a rotated refresh token. Losing the signing key or changing the
shared client ID requires reconnecting. Restart with the same secrets preserves
renewal. Revoked grants mark the account as needing reconnection; network errors
retain credentials for retry. Events always travel directly from Google to Pi.

Accounts without `refresh_proof` retain direct private-client renewal. Their
legacy stateless relay still accepts the base64url nonce/return-address state,
passes the code through the browser, and needs no server secrets. The Pi keeps
the private client secret and PKCE verifier. Existing IDs/connections survive
relinking the same primary calendar, including an explicit move to shared login.
Refresh-token fallback is allowed only within the existing private-client mode.
Reconnect requires the same primary account and cannot replace it accidentally.

Return addresses permit private IPv4, IPv6 ULA, loopback, single-label and
`.local` hosts at exactly `/api/google/callback`, without credentials, query or
fragment. Pi authority must still match at completion. Use a LAN IP if local
name resolution uses a different suffix. There is no inbound port forwarding.

## Local credential storage and import

The logical schema remains version 1. New writes serialize it into a versioned
ChaCha20-Poly1305 envelope with random 96-bit nonce and fixed domain-separating
AAD. `workspace.google.key` holds a random 32-byte key; key and atomic store
writes use mode 0600 and fsync. Missing/wrong keys or tampering fail closed.
Legacy plaintext reads work and the next successful write seals the full store.
The updater's existing whole-directory backup/restore includes the matching key.
Manual downgrades need matching old data; older binaries cannot read envelopes.
This protects credential files at rest, not a compromised Pi holding its key.
Calendar snapshots continue under the existing private-data storage policy.

Web client JSON import accepts bounded `web` credentials and registered HTTPS
redirects, rejects installed clients, and never adopts arbitrary token/auth
endpoints from a file. Preview returns only the public client ID, registered
callbacks and a secret-present flag. Saving requires a second explicit request.
The browser keeps the JSON only in its current form closure, never storage or
DOM metadata. Own-client controls stay under Advanced; everyday owners see the
readonly permissions and Connect with Google. After callback, a safe account ID
selects the newly linked account in the calendar form. No API exposes tokens,
client secrets, PKCE verifiers, session capabilities or refresh proofs.

## Public pages and validation boundary

The container serves a local-style homepage, data-handling/privacy explanation
and fixed callback recovery page. Support points to GitHub issues by owner
choice. No scripts, cookies, tracking or external assets are needed. The existing
paper/green design system, typography and native source editor remain authoritative.
Screenshots use synthetic accounts and client JSON; no live private data.
See the [shared connection screen](images/google-onboarding.png) and
[explicit JSON import review](images/google-client-import.png).

Local Rust/Node/browser and isolated container checks establish protocol and UI
behavior, not Google consent approval or the actual VPS configuration. Owner
deployment, Google branding/verification, real consent/renewal, native Pi and
optical panel acceptance remain separate. See the [operator guide](../usage/google-calendar.md).

## Accounts and storage

A Pi supports up to eight accounts using the shared service or its privately
configured Web application OAuth client. Public account IDs are random stable handles; the primary calendar ID
recognises reconnections without duplicating accounts. Select one calendar per
connection, including shared calendars with reader access. Reconnect to refresh
the available calendar list. Disconnect requires removing the account's calendar
connections first; it removes local credentials, not the provider's grant.

The adjacent encrypted `workspace.google.json` file stores any private client
secret, access/refresh tokens and shared renewal proofs. Its separate
`workspace.google.key` and atomic store writes use mode 0600. Public API responses
contain labels, account/calendar IDs, configuration status and the client ID,
with a secret-present flag. They never return secret/token values. Ten-minute
pending sessions remain in memory and disappear on restart.

Renewal is serialised before access-token expiry. A rotated refresh token is
saved before use. `invalid_grant` marks the account as requiring reconnection;
network failure retains credentials for a later bounded retry. A successful
link must include offline access. The only requested scopes are Calendar list
read-only and Calendar events read-only. There are no calendar write scopes.

## Linking diagnostics

`GET /api/google` exposes an optional `last_link_error` with a fixed code and
operator guidance. The callback banner and Google accounts form display that
message. It is held in memory, cleared by a new linking attempt or configuration
save, and never contains provider response bodies, URLs, state, codes, client
secrets or tokens. The service log records only the fixed failure code.
Unsolicited/replayed callbacks cannot overwrite a known attempt's diagnostic.

Calendar HTTP failures inspect bounded Google error reasons to distinguish a
disabled API (`accessNotConfigured` or `SERVICE_DISABLED`), missing scopes and
other access restrictions. Client credential rejection, invalid grants, network
failure, missing offline access and storage failure have separate guidance.
Unknown failures use a fixed generic message. The original opaque callback did
not retain its failure cause, so diagnosing an earlier attempt requires a fresh
link after deploying this reporting change.

## Events, privacy and aggregation

The guest requests expanded recurring instances ordered by start time, a bounded
1–14-day window, and at most 250 results. It normalises RFC3339 instants and
exclusive all-day end dates in the configured IANA timezone, ignores cancelled
or expired events, deduplicates event ID/start pairs and emits at most 12 events.
The `events` dataset exposes typed timestamps and display fields; `agenda`
provides an editable title/summary template. Hidden titles become Busy/Available;
hidden locations/descriptions are omitted from requested fields and published
values. Changing Calendar settings clears its old cache immediately, so a failed
fetch cannot restore previously visible private text.

The host derives `combined-agenda` for each enabled Google connection from all
enabled Google connections' cached events. A timed occurrence uses the iCalUID
and start instant. An all-day occurrence uses the iCalUID and calendar date.
The guest publishes the start date and exclusive end date alongside the timestamps.
For older snapshots, the host reads the date from the timestamp in the source zone.
Each destination lists all-day events first on their date and sorts timed events
on that date by instant. It combines source labels and applies its own event limit. A duplicate's title is hidden if any
source hides titles. The oldest source observation/success and shortest stale
interval remain attached; missing/failed calendars produce an explicit partial
availability message. Aggregation performs no provider requests.

Budgets are 256 KiB per response, 50 million guest fuel units and one event
request per invocation, with a shared 60-second Google origin floor. If a first
page cannot supply the requested display count after filtering, the guest fails
and preserves the last good data rather than treating a partial page as empty.
Accounts with more than 128 calendars or a paginated calendar list are rejected
explicitly. Full pagination is a later extension.

## Validation boundary

The full Rust check passed 164 tests; the editor build and all 20 Chromium
tests passed. Four relay tests, Docker build, Compose validation and an isolated
read-only container HTTP check passed. Local tests cover separate Pi
states/custom hosts, expiry/replay, PKCE exchange
parameters, token refresh/rotation/revocation, redaction, private file modes,
guest HTTP authentication, privacy and combined cache age. These use synthetic
accounts and local endpoints. They do not establish successful Google account
consent, production hosting, long-running token renewal, Pi resource performance
or physical screen rendering. See [setup](../usage/google-calendar.md).

### Pi and hosted callback preflight — 2026-11-15

The owner deployed the relay behind Caddy Docker Proxy; an independent public
HTTPS health check returned `ok`. The temporary Zero 2 W now runs the ARM64
Calendar build with nine registered modules. Its saved layout (revision 3) and
connection settings (revision 2) were preserved, with a private rollback backup
on the Pi. One observed service startup took 50.67 seconds, without a new memory,
CPU or long-run benchmark.

Browser checks against the Pi verified blank private client fields, the correct
prefilled callback URL, disabled linking until configured, account/calendar
selectors and state preservation after discarding a new connection form. No
Google credentials were entered and there were no page errors. This preflight
does not establish Google consent, token renewal or Calendar panel rendering.

![Google account setup served by the Pi, before entering credentials](images/pi-google-setup.png)

### First live diagnostic — 2026-11-15

A fresh owner consent attempt returned the fixed `calendar_api_disabled` code.
The owner also confirmed Google's access page lists calendar listing and event
reading permissions. The Pi linked zero accounts: OAuth consent alone does not
enable Calendar API access for the Cloud project. The next operator step is to
enable Google Calendar API in the project owning the configured OAuth client,
then start another fresh linking attempt. No account/token contents were printed.
Successful real linking and renewal remain unverified.

### First successful live link — 2026-11-15

After enabling Calendar API in the OAuth client's project, the owner reported
successful linking. A redacted Pi status check confirmed one account, no linking
error and no reauthorisation flag. It did not read or expose token values,
calendar identities or event data. Multi-account fetches, long-running renewal
and physical Calendar rendering remain unverified. The planned account-linking
UX and client JSON importer are recorded in
[next plugins](../planning/next-plugins.md#later-account-linking-ux-and-client-json-import).
