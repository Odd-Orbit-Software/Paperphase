# Google onboarding

Status: implemented and locally validated on `google-onboarding` after the owner requested
merging the qualified release branch. `main` now includes `a3c36bd`. Foundation
version remains `0.1.0`.

## Owner flow

Data sources → Google accounts leads with Connect with Google, the two read-only
Calendar permissions and the transition to calendar selection. An account name
is optional. Existing private-client accounts and their connection IDs remain
usable. Reconnect follows the account's original client mode. Own-client manual
setup and downloaded Web client JSON import stay under Advanced. Imported
credentials are reviewed and explicitly saved, never returned through status,
logged or kept in browser persistence.

## Shared service

Extend the owner-operated Docker/Caddy service at
`auth.paperphase.oddorbit.software`. The owner continues to deploy this sensitive
VPS themselves; prepare a container bundle and exact secret/deployment steps.
The owner selected the Paperphase GitHub issues page as the initial public
support contact.

The shared Web client secret stays in an operator-mounted Docker secret. Each Pi
creates its own PKCE verifier and starts a bounded ten-minute session over HTTPS.
The service returns an opaque state and a separate capability kept only on the
Pi. Google returns to the HTTPS callback; the browser carries only an opaque
one-use result ticket and state back to the original LAN editor. Exchange needs
that ticket, the Pi-only capability and the PKCE verifier. The service never
connects to a Pi's LAN address.

Access/refresh tokens return to the Pi over HTTPS. A stateless HMAC proof bound
to the refresh-token hash and shared client authenticates later renewal. Its
persistent signing key is another operator-mounted secret; service restart does
not invalidate existing accounts. Token rotation returns a matching new proof.
No user token database or calendar-content proxy belongs on the shared service.
Pending codes, private return addresses and rate-limit entries remain bounded,
ephemeral and unlogged. Preserve the existing stateless callback for private
clients. Limit API bodies/results, methods, redirects, sessions and requests.

Google credentials on the Pi use authenticated encryption with a private local
key; legacy plaintext records remain readable and migrate on the next successful
write. Keep the key inside private workspace backups so rollback restores the
matching data/key pair. Calendar snapshots still use their existing private-data
policy. Public Google verification/branding and operator deployment remain
external checks, distinct from local tests.

## Validation and UI finish

Test separate Pi sessions/hosts, capability/PKCE binding, one-use tickets,
expiry/replay/restart, denial, scope errors, rotation/revocation, malformed/large
input, redaction, encrypted storage, legacy accounts and explicit JSON saving.
Exercise account linking/reconnect/calendar selection and advanced paths in the
compiled desktop/mobile UI. Preserve DESIGN.md's owner-approved paper/green
world and native controls; use actual screenshots and a fresh independent finish
reviewer. Native Pi, real Google consent/renewal and VPS deployment evidence must
stay separate from mocked checks.

## Direction contract

THESIS: an everyday owner can connect Google and choose a calendar without
creating an OAuth project or supplying technical credentials.

OWN-WORLD: inherit the approved paper/green editor, system typography, native
controls and flat Data sources structure. This is an ordinary Operate extension.

STORY: read the short access explanation, connect, approve in Google, return to
the same editor and choose a calendar; recover with a clear retry/reconnect.

FIRST VIEWPORT: show the account task and primary Connect with Google action;
connected accounts and Choose a calendar appear before technical setup.

FORM: preserve Data sources navigation and existing connection editor. Put
private client/JSON setup under Advanced with an explicit review/save boundary.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance.

## Local acceptance — 2026-11-21

The owner confirmed the reviewed flow is clear. `sh scripts/check.sh` passed
221 Rust and 13 Python tests, Clippy, formatting and nine Wasm builds. The web
build and all 53 browser tests passed. All 11 callback tests passed. A local
read-only/network-isolated Docker container with synthetic secrets passed
readiness, public pages, denial/replay, invalid renewal and secret/log exclusion
checks. Compose validated; the allowlisted bundle contains 22 verified entries.

Thirteen rendered state/viewport captures were opened and independently reviewed.
The reviewer found no material UI change to make and requested PRODUCT.md's
Google capability text be reconciled. That fix was scored resolved in a `ship`
verdict pass. The approved DESIGN.md/sidecar were preserved. App CSS passed its
hook; public detection found only the owner-approved paper palette, with narrow
per-file ignores recorded. No generated or third-party artwork was added.

Owner deployment, Google console branding/verification, real consent/renewal,
separate accounts/Pis, revocation and native Pi/physical acceptance remain open.
The owner-deployable development bundle is generated by
`python3 scripts/package-google-auth.py --output .paperphase/dist/paperphase-google-auth-onboarding.tar.gz`.
The operator guide describes upgrading the existing Compose project safely;
real secret files stay outside the checkout and bundle.
