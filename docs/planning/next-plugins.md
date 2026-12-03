# Next plugin stretch

Develop air quality and pollen first, daily quotes second, and generic JSON third.
Test each plugin on the desktop simulator. Reuse the host HTTP pool, scheduler, private settings, stale indicators and editable templates.
Measure Pi performance separately.

The three plugins below now have implementations. The next agreed order is
**Google Calendar plugin → component design before placement → automatic
physical-display integration**. The [component designer plan](delivery-plan.md#component-design-before-placement) covers defaults that cannot fit.
It requires every loaded plugin to support blank or template-based design before placement.

The owner approved the UIUX design for merge on 2026-11-15. Custom component
design per loaded plugin is implemented on `component-designer`, keeping that
design system and addressing the highlighted-component Delete and internal-designer
workflow regressions. See [the implemented design](../design/component-designer.md)
and the
[entry and regression criteria](delivery-plan.md#component-design-before-placement).

## Air quality and pollen

Use Open-Meteo's air-quality API with current European AQI, pollutant values,
hourly forecasts and pollen counts. Settings include coordinates, location label,
forecast length and pollen focus. Provide air-quality and pollen templates plus
typed datasets for custom layouts. Identify model estimates, preserve missing
values (including seasonal/regional pollen gaps), and include CAMS/Open-Meteo
attribution. Historical storage and charts remain a separate feature.

## Daily quote

Provide a quote, author and daily selection with a readable editable template.
Use an online quote provider, with an optional list of user-supplied quotes.
Offer provider-only, personal-only and mixed daily selection. Keep provider
attribution with displayed online content. Do not bundle a third-party quote
collection. Use the host's clock and timezone rather than allowing arbitrary
guest access to the OS.

## Generic JSON

Fetch one explicitly configured HTTP(S) endpoint through the host. Map bounded
JSON objects/arrays into typed display fields using JSON Pointers. No scripting
or expression evaluation. Support optional private authentication headers,
configurable polling and normal stale/error handling. Make field mappings clear
in the settings UI and provide useful summary/list templates. Missing values
must stay distinct from zero, false and empty successful responses.

## Google Calendar

The agreed browser-only setup uses a hosted HTTPS callback at
`auth.paperphase.oddorbit.software`, deployed by the owner to their existing
Docker/Caddy VPS. Each Pi creates a one-use state and retains the PKCE verifier.
The relay redirects the browser to that editor's actual LAN address. Separate
Pis and accounts need no common hostname or inbound router configuration.
Desktop implementation now covers linking, private tokens, read-only event
fetching, privacy controls and a combined agenda. See
[design](../design/google-calendar.md) and [setup](../usage/google-calendar.md).
The owner's hosted callback and Pi account setup are deployed. On 2026-11-15,
after enabling Calendar API for the OAuth project, the owner completed a real
login. The Pi reported one linked account and no linking/reauthorisation error.
Multi-account Calendar fetching, token renewal and physical rendering remain
separate checks. Do not count mocked flows as live account validation.

### Public Google account setup

The owner selected a shared Paperphase OAuth project for public distribution. Owners can connect an account without a Cloud project or client JSON. Keep the shared Web client secret on the
owner-operated authentication service, outside source and Pi distributions.
Extend the hosted service for authenticated HTTPS code exchange/token renewal.
Keep per-user tokens on each Pi and disclose the service's transient token
handling and availability dependency. Google production verification, branding
and a privacy policy are release work. The current stateless relay does not yet
provide this shared-client service. Retain private client/JSON setup as an
advanced self-hosting option.

### Later: account-linking UX and client JSON import

The owner requested these follow-ups after the first successful real login:

- Improve setup/linking guidance, progress, failure recovery and the transition
  from a linked account to calendar selection. Explain the Cloud API enablement
  step at the point where it is useful.
- Accept Google’s downloaded Web application client JSON. Validate the client ID, secret and redirect configuration.
  Show the result for review. Require the owner to save it explicitly. Keep private values masked. Retain the existing safeguards
  against changing client identity while accounts are linked.
- Keep the real file out of source fixtures, bundles, logs, browser persistence
  and the public relay. Store accepted credentials through the existing private
  host configuration. Exercise the importer with synthetic JSON. The owner can
  import their real file directly without providing its contents to the agent.
- Git ignore rules do not enforce assistant access restrictions. Keep real
  credential JSON outside the checkout to reduce accidental inclusion. Use
  enforced filesystem/sandbox restrictions when an actual access boundary is
  needed. An outside-project path alone is not such a boundary.

The UIUX redesign implements clearer account guidance, advanced setup separation
and the transition toward calendar selection. Client JSON import and the shared
public OAuth service remain planned.

## QR code plugin

The [QR design](../design/qr-code.md) and [setup guide](../usage/qr-code.md) describe the implemented feature. The owner confirmed a successful physical scan on 1 December 2026. The original requirements follow.

Let an owner place a scannable QR code on a page or in a rotating component.
Start with a web address, plain text and Wi-Fi network details. Offer email,
telephone and SMS as additional formats. Show only the fields for the selected
format. Generate codes locally so a saved code still works with the Pi offline.

Use the same black-on-white matrix in the editor and on the panel. Draw square
modules on whole pixels and leave a white border at least four modules wide.
If the content is too dense for the component, show the required dimensions
and let the owner enlarge it or shorten the input. Preserve the border when
adjacent components touch the outside of its rectangle.

For Wi-Fi, handle open and password-protected networks, hidden SSIDs and
reserved characters. Mask the password in the form. Anyone who can scan the
display or its preview can recover the credentials. Keep password-bearing
payloads out of logs and plain-text layout exports. The existing text and icon
renderer needs a QR drawing primitive. The plugin can own the input forms and
templates while the host draws from the encoded matrix. Validate round trips
with an independent decoder and test phone scans on the actual e-paper panel.

[Payload formats used by phone readers](https://github.com/zxing/zxing/wiki/Barcode-Contents)
and [QR code margins](https://www.qrcode.com/en/howto/code.html).

## Later: Leave in X minutes

Build this after calendar integration and a host facility for derived datasets.
Combine an upcoming event, selected transport departure, journey duration and
walking/boarding buffer. Show the event, chosen departure and calculated
leave-by time. Do not fetch providers again or add another HTTP client.

- Read existing snapshots with explicit dependencies and observation times.
- Let the user select calendar/events, stop/direction/route, destination and
  journey/walking/boarding buffers. Routing APIs are optional future inputs.
  Initial travel durations can be configured.
- Select a departure that reaches the event after allowing for journey and
  arrival buffers. Calculate `leave_by = departure - walking - boarding_buffer`.
  Explain missed/unsuitable connections instead of clamping a negative result
  to a misleading zero. Reject circular derived-data dependencies.
- Recompute on dependency changes and clock deadlines, subject to normal display
  refresh/quiet-hours policy.
- Preserve scheduled-versus-live labels. Mark timetable-based results as
  scheduled estimates, with stale/missing inputs identified separately. Handle
  cancellations, missed departures, all-day events, midnight and timezone changes.
  Do not present a guaranteed connection.
- Keep account credentials within source connectors. Explain the selected event,
  departure and buffers so the user can understand the calculation.

Document each implemented feature in `docs/design` with useful diagrams and
actual screenshots, and operator setup in `docs/usage`. The three plugins have desktop implementations in
[air-quotes-json.md](../design/air-quotes-json.md). Leave in X minutes remains
planned, and Pi/display validation remains pending.
