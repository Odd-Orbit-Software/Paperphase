# Paperphase Google connection service

Node 24+ with no external packages. Supports shared Google account linking and
renewal, plus the original stateless callback for privately configured clients.
The service never connects to a Pi; its browser returns to the originating LAN.

- Shared client JSON and a persistent signing key are mounted as private files.
- PKCE plus a Pi-only capability binds one-use browser tickets to the right Pi.
- Pending sessions expire in ten minutes; tokens are processed transiently.
- Refresh proofs survive restart with the same signing key. No user database.
- `/` and `/privacy` explain connection and Google data handling; `/healthz`
  proves liveness, while `/oauth/google/config` reports shared readiness.

Run tests with `node --test *.test.mjs`. Run the legacy-only server with
`node server.mjs`. Shared deployment uses `compose.yaml` plus
`compose.shared.yaml` behind Caddy. Secret files must stay outside the image's
build context. Never log callback URLs or exchange/renewal bodies.

Full setup: `DEPLOY.md` in a prepared bundle, or the repository's
[Google Calendar guide](https://github.com/Odd-Orbit-Software/Paperphase/blob/main/docs/usage/google-calendar.md).
Architecture: [Google Calendar design](https://github.com/Odd-Orbit-Software/Paperphase/blob/main/docs/design/google-calendar.md).
