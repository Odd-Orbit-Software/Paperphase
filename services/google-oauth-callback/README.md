# Paperphase Google connection service

Run this service with Node 24 or later. It has no external package dependencies.
It supports shared Google sign-in, token renewal and the original callback for private clients.
After sign-in, the browser returns to the Pi on the owner’s local network.

- Mount the shared client JSON and persistent signing key as private files outside the container build context.
- PKCE and a Pi-only credential bind each single-use browser ticket to its Pi.
- Pending sessions expire after ten minutes. The service processes tokens in memory.
- Keep the signing key across restarts so existing refresh proofs remain valid. The service needs no user database.
- Use `/healthz` to check that the process is running. Use `/oauth/google/config` to check shared sign-in readiness.
- The home page and `/privacy` explain how the service handles Google data.

Run `node --test *.test.mjs` from this directory. Start the private-client callback with `node server.mjs`.
For shared sign-in, deploy `compose.yaml` and `compose.shared.yaml` behind Caddy. Keep callback URLs and exchange or renewal bodies out of logs.

Full setup: `DEPLOY.md` in a prepared bundle, or the repository's
[Google Calendar guide](https://github.com/Odd-Orbit-Software/Paperphase/blob/main/docs/usage/google-calendar.md).
Architecture: [Google Calendar design](https://github.com/Odd-Orbit-Software/Paperphase/blob/main/docs/design/google-calendar.md).
