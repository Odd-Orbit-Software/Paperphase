# Paperphase documentation

Start with the [browser editor](usage/desktop-editor.md) to arrange a display on your computer. The [simulator](usage/simulator.md) also exports a layout as an image. Both work with sample data.

## Set up a display

| Task | Guide |
| --- | --- |
| Connect a Pi and check panel compatibility | [Physical display](usage/physical-display.md) |
| Measure the hardware and print an enclosure | [Frame and rear case](usage/epaper-frame.md) |
| Place text, clocks and data fields | [Desktop editor](usage/desktop-editor.md) and [component designer](usage/component-designer.md) |
| Rotate a widget or schedule a whole page | [Component and page rotation](usage/component-rotation.md) |
| Set quiet hours and refresh intervals | [Refresh controller](usage/refresh-controller.md) |
| Install or remove a plugin, update software or recover over SSH | [Updates and recovery](usage/release-updates.md) |

## Connect data

Start with [connection settings](usage/connections.md). Each source guide explains which credentials you need and how to add its components.

- [Google Calendar and the shared sign-in service](usage/google-calendar.md)
- [Weather, RSS feeds and combined headlines](usage/weather-and-rss.md)
- [Dublin Bus](usage/dublin-bus.md) and [Luas trams](usage/luas.md)
- [Air quality, daily quotes and custom JSON](usage/air-quotes-json.md)
- [QR codes for links, text, Wi-Fi and contact details](usage/qr-code.md)

## Develop and maintain Paperphase

- [Build the host and validate plugins](usage/foundation-harness.md). The guide separates desktop tests from observations on the Pi.
- [Run a compiled connector](usage/compiled-connectors.md) or [supply plugin icons](usage/plugin-icons.md).
- Read the [architecture plan](planning/architecture.md) and the [design notes](design/) for implemented features.
- See the [requirements](planning/requirements.md), [delivery plan](planning/delivery-plan.md) and [changelog](../changelog.md).
- Review the [source publication audit](usage/source-publication.md) before preparing a public release.
- Read the [UI review](planning/ui-review-2026-12-01.md) and [architecture and code quality review](planning/architecture-review-2026-12-01.md).
