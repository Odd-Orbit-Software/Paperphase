# Google Calendar setup

To link a calendar, open **Data sources → Google accounts → Connect with Google**.
The Pi uses the shared service. Only the service operator needs a Google Cloud project and client JSON.
If you connected an account with a private client, use that client again when you reconnect.

## Connect a calendar

Open your editor on its local network, save/discard any layout or data-source
form changes, then select **Connect with Google**. The account name is optional.
Paperphase uses the primary calendar's label if you leave it blank. Google asks
for calendar listing and event reading. Approve both read-only permissions.

Keep the Pi running and finish in this browser within ten minutes. Google
returns through `auth.paperphase.oddorbit.software` to the editor address you
started from. No fixed Pi hostname, inbound port or VPS-to-Pi connection is
required. Stay on the same LAN/VPN. Allow browser local-network access if asked.
A changed address, browser, Pi restart or expired attempt requires a fresh link.

Choose **Choose a calendar**, then save its data source with your preferred
calendar, timezone, event window and privacy settings. Starting from **Add data
source → Google Calendar** returns directly to that form after linking, with
the newly connected account selected. The agenda designs can then display it.
The combined agenda includes enabled Google Calendar sources with source labels.
Hidden titles, locations and descriptions are removed before caching.

Use **Reconnect** when access expires or is revoked, or to refresh the calendar
list. Choose the same Google account when reconnecting. Use **Connect with
Google** to add a different one. Remove the calendar sources using an account
before **Disconnect**. Disconnect removes this Pi's credentials. Revoke the
Google grant separately in [Google Account connections](https://myaccount.google.com/connections).
Cached events, layouts and backups are local copies and need separate removal.

## Deploy the shared connection service

Run this procedure on the VPS that hosts the shared sign-in service. The example uses `/opt/paperphase/services/google-oauth-callback`.

If the service is already running, use this procedure.

1. Back up the deployment files. Keep the existing Compose directory and project name, including any explicit `-p` option.
2. Extract the new bundle in a staging directory. Check `SHA256SUMS` there.
3. Copy the service source, public files and shared Compose override into the existing deployment.
4. Preserve local settings in the base Compose file, including Caddy labels. Apply the shared override in that directory.

This updates the service for the existing hostname. The service supports both private-client callbacks and shared sign-in.

For a fresh deployment, the archive contains one `google-oauth-callback` folder:

```sh
sudo mkdir -p /opt/paperphase/services
sudo tar -xzf /tmp/paperphase-google-auth-onboarding.tar.gz -C /opt/paperphase/services
cd /opt/paperphase/services/google-oauth-callback
sha256sum -c SHA256SUMS
```

Point DNS for `auth.paperphase.oddorbit.software` at that VPS. Publish AAAA only
if IPv6 reaches Caddy. The base Compose file assumes Caddy shares an existing
Docker network named `caddy`. Change `CADDY_NETWORK` if necessary.

The shared service needs two private files **outside the checkout/build context**:

- The downloaded JSON for the operator's Google **Web application** client.
- A persistent signing key: 32 random bytes encoded as standard base64. Keep it
  across restarts/rebuilds. Losing it requires reconnecting shared accounts.

For a first deployment, prepare the files on the VPS. Substitute the absolute path to the downloaded client JSON.
For an existing service, keep its signing key. Replacing the key requires owners to reconnect their accounts.

```sh
sudo install -d -m 0700 /etc/paperphase-auth
sudo install -o 1000 -g 1000 -m 0400 /your/private/web-client.json /etc/paperphase-auth/google-client.json
sudo sh -C -c 'umask 077; openssl rand -base64 32 > /etc/paperphase-auth/broker-signing-key'
sudo chown 1000:1000 /etc/paperphase-auth/broker-signing-key
sudo chmod 0400 /etc/paperphase-auth/broker-signing-key
```

Generate the signing key **once**, not on every deployment. Back it up privately
with the client JSON. The image runs as Node UID/GID 1000. Local Compose secrets
are file mounts. Do not rely on Compose `uid`/`mode` to change the host file's
permissions. The root-only parent directory restricts host traversal while the
mounted files are readable by the container's Node user.

From the service directory, set paths (no secret values) and validate/start:

```sh
export GOOGLE_CLIENT_JSON=/etc/paperphase-auth/google-client.json
export BROKER_SIGNING_KEY=/etc/paperphase-auth/broker-signing-key
export CADDY_NETWORK=caddy
sudo --preserve-env=GOOGLE_CLIENT_JSON,BROKER_SIGNING_KEY,CADDY_NETWORK docker compose -f compose.yaml -f compose.shared.yaml config --quiet
sudo --preserve-env=GOOGLE_CLIENT_JSON,BROKER_SIGNING_KEY,CADDY_NETWORK docker compose -f compose.yaml -f compose.shared.yaml up -d --build
```

The shared override includes Caddy Docker Proxy labels for the agreed domain,
upstream port 8080 and discarded access logs. Preserve any other intentional
local deployment settings when merging it. If you maintain a Caddyfile instead,
use `Caddyfile.example`, validate/reload Caddy normally, and omit the discovery
labels. Do not publish the container port publicly. Caddy must share its network.
`TRUST_PROXY=true` uses the rightmost, validated `X-Forwarded-For` IP solely for
short rate limits. Enable it only behind the private Caddy network. The app never
uses forwarded headers to choose its callback or Google endpoints.

Disable callback URL logging at **every** proxy, including an upstream CDN, and
avoid verbose HTTP debug logging. Query strings contain temporary Google codes
on ingress. Request headers/bodies contain secrets during token exchange and
renewal. The service itself does not log URLs, request bodies, tokens or user
identifiers. It uses no persistent user database or calendar-content proxy.

Check these URLs without login parameters:

```sh
curl --fail https://auth.paperphase.oddorbit.software/healthz
curl --fail https://auth.paperphase.oddorbit.software/oauth/google/config
```

Health should return `ok`. Config must report `"available":true` and
`"protocol":1`. Health alone does **not** mean the shared client is configured.
Open `/` and `/privacy` too. The public support link uses GitHub issues as the
owner requested. Review the privacy copy against the actual hosting arrangement
before publishing it. Restarting the service cancels in-flight ten-minute login
sessions, but existing accounts can renew with the persistent signing key.

Running only `compose.yaml`, without the secret files, retains the old stateless
callback for privately configured Pis. It reports shared access unavailable.
It is not the shared onboarding deployment.

## Set up the operator's Google client

1. Create/select the appropriate Google Cloud project and enable **Google
   Calendar API**. Keep development/testing and production projects separate.
2. Configure Google Auth Platform branding/audience, with a real project support
   email and owner contacts. For Testing, add the Google accounts you will test.
   The public GitHub support page does not replace Google's required console
   contacts. Workspace administrators may restrict third-party access.
3. Add exactly these read-only scopes:
   - `https://www.googleapis.com/auth/calendar.calendarlist.readonly`
   - `https://www.googleapis.com/auth/calendar.events.readonly`
4. Create a **Web application** OAuth client. Register exactly
   `https://auth.paperphase.oddorbit.software/oauth/google/callback`, without a
   trailing slash. No Pi IP, hostname or JavaScript origin is required.
5. Download the client JSON privately to the VPS secret location above. It must
   have a `web` object and include this redirect URI. Do not place real JSON in
   source, release assets, a shared image or a public support issue.
6. Configure the hosted homepage and `/privacy` URLs, owned domains and required
   branding. Review Google's production verification requirements for the chosen
   audience and Calendar scopes before broad distribution. This implementation
   does not constitute Google approval. Until publishing is resolved, Testing
   accounts can face short-lived grants, including the usual seven-day refresh
   token expiry for these scopes.

The client secret remains on the VPS. Pis receive their individual tokens, not
the shared secret. Renewal passes the refresh token through the service over
HTTPS. The Pi fetches events directly from Google. The VPS does not read events.

## Advanced: your own Google client

Owners who prefer a separate OAuth project can follow the client setup above
and open **Advanced: use your own Google client** on their Pi. Import the Web
client JSON, review its public client ID and registered callback, then select
**Save Google setup**. Preview does not save credentials. Desktop/installed
client JSON is rejected. A client file stays only in browser memory while the
form is open. It is never stored in browser persistence or returned by the API.
Use synthetic JSON for developer tests.

Manual entry remains available. A blank secret keeps a saved secret only for
the same client ID. **Connect using my client** starts the private-client flow.
The primary **Connect with Google** button uses the shared service. Existing
private accounts keep their stable IDs and direct-to-Google renewal. Disconnect
private accounts before switching their client ID. Shared accounts do not block
changing a separate private client. Nondefault callbacks must run a compatible
legacy relay and match Google's registered redirect exactly.

OAuth credentials are sensitive on the local network too. Use a trusted LAN/VPN
for the editor and do not expose the editor publicly. Git ignore rules reduce
accidental commits. They do not prevent local tools or assistants from reading
files. Keep real secrets outside development checkouts.

## Private state and rollback

The account store is `workspace.google.json` beside the workspace. New writes
use ChaCha20-Poly1305 authenticated encryption. Its private 32-byte key is
`workspace.google.key`. Both files use mode 0600. Existing plaintext stores are
read and sealed on the next successful credential write. Cached calendar data
continues to use the existing private workspace storage policy.

Back up the **whole private data directory**, including the key. A missing or
wrong key cannot decrypt a sealed store. Do not regenerate it to repair a read
failure: restore the matching backup instead. The update supervisor backs up
and restores that directory together. Older builds cannot read sealed stores.
Manual downgrades require matching pre-upgrade data, not just an old executable.
Never post these files as diagnostics. Public APIs return account/calendar
labels and IDs, never client secrets, access/refresh tokens or renewal proofs.

## Troubleshooting and acceptance

A known failed session shows fixed guidance without Google response bodies.
Start a fresh attempt after an expiry/denial, approve both permissions, and use
the same editor address. Private-client errors may require enabling Calendar
API or checking client credentials. Shared-service errors require operator
attention. Everyday owners should not need to edit Google Cloud settings.

Local mock tests and container smoke tests do not replace real Google consent.
After deployment, separately verify consent, chosen calendar, a second account
and Pi, renewal after access expiry, service restart, revocation/reconnect and
Testing limits. Native Pi and physical display checks remain separate. No real
shared-account consent/renewal is claimed by desktop tests.

References: [Google web-server OAuth](https://developers.google.com/identity/protocols/oauth2/web-server),
[Google OAuth policies](https://developers.google.com/identity/protocols/oauth2/policies),
[Calendar scopes](https://developers.google.com/workspace/calendar/api/auth),
[Caddy proxy headers](https://caddyserver.com/docs/caddyfile/directives/reverse_proxy#headers),
[Caddy access logging](https://caddyserver.com/docs/caddyfile/directives/log).
