# Physical display buttons

Support zero to four optional momentary buttons on the Pi Zero 2 W. Each input
has a configurable action in Device settings. The current Waveshare V2 profile
uses the following header pins.

| HAT signal | BCM GPIO | Physical header pin |
| --- | ---: | ---: |
| SPI data to display | 10 | 19 |
| SPI clock | 11 | 23 |
| SPI chip select CE0 | 8 | 24 |
| Data/command | 25 | 22 |
| Reset | 17 | 11 |
| Busy | 24 | 18 |
| HAT power control | 18 | 12 |

These four proposed inputs are outside the HAT wiring and SPI0 bus. A pin
assignment is board-specific. Kernel overlays, other accessories and the
physical reach of a stacked HAT can affect availability.

| Input | BCM GPIO | Physical header pin | Suggested default |
| --- | ---: | ---: | --- |
| 1 | 5 | 29 | Next page |
| 2 | 6 | 31 | Previous page |
| 3 | 16 | 36 | Refresh display |
| 4 | 26 | 37 | Pause or resume automatic page rotation |

With the current image, inspect the candidate functions using
`for pin in 5 6 16 26; do pinctrl get "$pin"; done`. Check `gpioinfo` for line
consumers and check the wiring for existing accessories before connecting.
An input reading alone cannot identify everything wired to the pin. These candidates have been checked against the documented wiring. Live line
ownership and installed accessories still need confirmation. Wire each normally open button
between its GPIO and ground (for example physical pin 39). Enable the internal
pull-up and detect a press on the falling edge.

Offer Next eligible page, Previous eligible page, Refresh display, Pause/resume
automatic page rotation, Go to a chosen eligible page and Unassigned. Define
the Refresh display action to reuse the web button, including its immediate
queue priority, unchanged-pixel check and failure recovery. A separate Force
full redraw action can request one full clean redraw even for unchanged pixels.
It must serialize with hardware activity and respect the panel profile.

Start with one debounced action per press and require release before another.
Next/Previous should wrap within the current time window and give the chosen
page its full dwell after acknowledgement. Continue normal data updates on a
paused page and re-evaluate time windows when it becomes ineligible. Keep button
handling in the host so plugins never need GPIO access. Reject duplicate or
reserved pins and report any claimed input in Device settings. Start and stop
input monitoring independently from the HAT worker so refreshes can release HAT
power without releasing the button lines.

Validate with simulated edges, held buttons, quiet hours, active refreshes and
page changes during maintenance. Confirm all four inputs on the physical Pi
before documenting a tested wiring harness.

[Pi Zero 2 W header schematic](https://pip-assets.raspberrypi.com/categories/584-raspberry-pi-zero-2-w/documents/RP-008360-DS-1-raspberry-pi-zero-2-w-reduced-schematics.pdf)
and [Waveshare HAT pin assignments](https://www.waveshare.com/wiki/7.5inch_e-Paper_HAT_Manual).
