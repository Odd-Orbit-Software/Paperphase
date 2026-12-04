# Run Paperphase on the attached Waveshare V2 screen

Use this guide for the monochrome 7.5-inch Waveshare V2 panel (800 × 480) with a Rev2.3 HAT.
Check other panel revisions against their own driver and profile.
The `waveshare-v2` profile uses full refresh with at least three minutes between attempts.
If several changes arrive during that interval, the driver sends the latest image when the panel is ready.

The Pi needs SPI0/CE0 enabled and its service user in `spi` and `gpio`. The known
image already has `python3`, `spidev`, `gpiozero` and `lgpio`. Hardware switches
remain Display Config B and Interface Config 0. Power off before changing wiring.

The command examples use `/opt/paperphase` for the Pi installation. Substitute the absolute path to your existing installation.

Install the pinned upstream `waveshare_epd` package (empty `__init__.py`,
`epdconfig.py`, `epd7in5_V2.py`) described in the
[bring-up guide](foundation-harness.md#one-shot-waveshare-v2-full-refresh).
Keep its original license headers. Paperphase verifies these files before using
GPIO. The directory passed below contains that package directory.

```sh
bin/paperphase serve --listen 0.0.0.0:8080 \
  --state-file live/workspace.json --connector-bindings live/bindings.json \
  --display waveshare-v2 --waveshare-vendor-dir /opt/paperphase/panel
```

The driver uses `/usr/bin/python3` by default. To use another compatible system interpreter, set `--display-python`. Physical mode requires the real host clock.
Keep the app's existing workspace, connections, designs and Google files together.
The new `*.display.json` recovery journal is private and should join those backups.
Do not delete it to bypass refresh timing. Stop the service before moving state.

## Headless service on the temporary Pi image

The [systemd example](../../deploy/paperphase-pi.service) uses `User=paperphase` and `/opt/paperphase`.
Use your existing Pi service account and installation directory. Change `User=` and every absolute installation path in the unit before installing it.
The account needs the `spi` and `gpio` groups and permission to write to `live/`.
The unit selects the partial profile described below. The adapter runs without root and uses temporary work directories. Its shared `/tmp` hardware lock must
remain visible to the smoke utility. Do not give them separate private `/tmp`
namespaces. `KillMode=mixed` lets active updates complete during graceful shutdown.

The separate [demo-source service](../../deploy/paperphase-demo-source.service)
is only for this test image's synthetic temperature connection. It is not a
physical sensor or a production dependency.

```sh
sudo systemctl enable --now paperphase
systemctl status paperphase --no-pager
journalctl -u paperphase --since today
sudo systemctl restart paperphase
```

On another computer on the same network, open `http://<pi-address>:8080`. Replace `<pi-address>` with your Pi’s hostname or IP address.
**Save to display** queues an update. Preview and editing do not write to the
screen. **Refresh display** checks the latest saved pixels. On the qualified partial profile
it skips the automatic interval. Quiet hours and recovery delays still apply. The screen sleeps and keeps its image between updates.

Before the first successful operation, the editor says it is waiting for a screen
update. After restart it may show the last completed reference with an unconfirmed
state until full recovery succeeds. Recovery deadlines survive a restart, including outstanding cooldowns from an older host. If hardware output fails, check power/wiring/service logs. The last
completed reference remains available and the controller retries conservatively.
If a recovery-record warning appears after success, check free storage and write
permissions. Do not run the standalone smoke tool while the service owns the screen.

Physical completion is based on BUSY/driver acknowledgement, not optical readback.
Owner visual checks, partial-refresh qualification and longer ghosting/power runs
remain distinct from desktop tests.

## Developer partial-window check

`scripts/waveshare-v2-qualify.py` is an opt-in qualification tool, not an app
profile. Stop the service first and arrange a guaranteed service restart even if
the SSH session disconnects. It uses the same exclusive lock and pinned vendor
files, waits for the durable cooldown, and reserves an attempt before GPIO access.
It leaves the app's completed receipt intact and restores the three-minute
cooldown after the check. The normal service then recovers with a full refresh.

From the repository on the Pi, for an unused 160×48 rectangle at 8,385:

```sh
python3 scripts/waveshare-v2-qualify.py \
  --journal /opt/paperphase/live/workspace.display.json \
  --vendor-dir /opt/paperphase/panel --region 8 385 160 48
```

The tool rejects rectangles that overlap saved components. Select a free rectangle
for the actual workspace. The coordinates above are specific to the current test.
It uses standard-library bitmap markers and needs no Pillow dependency. A full
baseline shows **PART A** on white, then one partial update should show **PART B**
in white on black in that same rectangle. Outside content must stay unchanged.
BUSY/timing/cleanup reports cannot confirm that optical result. This first check
does not establish partial updates after sleep or a safe long-term cadence.

For the follow-up sleep/wake check, add `--wake-cycle`. It establishes a full
**PART A** baseline and exits that worker through sleep/power release. Four new
workers then show **PART B**, **PART A**, the original empty area, and **PART B**
again, with five-second powered-off gaps. Each worker uses partial initialization
only. No full refresh or reference RAM write is hidden in those four operations.
The whole sequence has a 130-second deadline in addition to per-worker watchdogs.
These short gaps are a qualification workload, not an approved production cadence.

## Opt-in partial updates on the confirmed panel

Use `--display waveshare-v2-partial` instead of `--display waveshare-v2` to allow
small aligned changes to update part of the screen. Each component updates its own
area when its content changes, no more often than its **Minimum time between
updates** (3 minutes by default, 10 seconds at the shortest). Full refreshes stay at
least three minutes apart. A full refresh follows once any one component's area has
had 10 partial updates. Watch fast-updating areas, such as a Luas board or a clock,
for traces of old content that a full refresh does not clear. If you see them, lower
**Full refresh after partial updates to one area** in Device settings. Large
changes (over 40% of the screen), startup and failure recovery use full refresh.
The hard maintenance age is 30 minutes, including unchanged content. The screen sleeps
and releases HAT power after every full or partial operation. Device settings
explain the connected profile. Saved preferences cannot bypass these limits.

The owner visually confirmed this panel's small-window update, wake-after-sleep,
reversal, removal and re-addition checks. Other panels and faster update cadences
need separate qualification. To return to full-only behaviour, change the unit
back to `--display waveshare-v2`, reload systemd and restart Paperphase. Keep the
existing recovery journal so the cooldown survives.

## Component choices and screen-wide cleanup

Choose a component, then **Style → Display updates → Update method**. Automatic
is recommended. Partial when possible prefers a small update. Full screen requests
a whole-screen refresh when that component changes. Preferences cannot bypass
capability, area, timing, recovery or maintenance limits. Unchanged neighbouring
components do not force full refresh just by lying inside a changed bounding box.

The three-partial limit is shared across the whole display. Reaching it queues
full cleanup even if no new data arrives. The partial profile also schedules
full cleanup within the effective full interval (at most 30 minutes), including
static content. A full acknowledgement resets both age and count. The full-only
profile similarly schedules its configured full-age cleanup. Quiet hours defer
cleanup until updates resume, and automatic cleanup observes the profile interval.

Device shows effective, enforced limits rather than an unsupported request such
as ten partials on a three-partial profile. You can choose stricter values. Paperphase sets the 30-minute limit as a conservative maintenance policy.
