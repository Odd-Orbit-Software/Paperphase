# Install plugins and configure data sources

A **plugin** adds a type of information, such as a weather forecast. A **data source** stores one configuration for that plugin. For example, two weather sources can show forecasts for different towns.

![Installed plugins with actions to add a data source or uninstall a plugin](../design/images/installed-plugins-stable.png)

## Install from a repository

1. Open **Device → Plugins**. Check the installed list. If the plugin is present, choose **Add data source**.
2. To install another plugin, choose **Add plugin**. Keep the official repository or enter a publisher's public GitHub repository as `owner/repository`.
3. Choose **Check repository**. Read the release version, requested network access and publisher details.
4. For an external publisher, obtain the fingerprint from a separate trusted source. Enter it in the form. If it differs, check with the publisher.
5. Choose **Install** and confirm the restart. Wait for the editor to reconnect. Then open **Device → Plugins**.

The default channel shows stable releases. Select **Include experimental releases** only when you want a prerelease. A plugin needs a compatible package on the selected channel.

## Add a source

1. Open **Data sources → Add data source**. Select the plugin.
2. Enter a recognizable name. Complete the plugin fields and select a polling interval.
3. Enable the source and save the form. Check the source status and its last successful fetch.
4. Open **Display → Edit layout → Add component**. Choose a template for this source or [create your own design](design-board.md).

![The editor shows configured sources and their settings](../design/images/uiux-sources.png)

| Plugin | What to configure |
| --- | --- |
| Weather | Enter a location label and coordinates. Choose current conditions, hourly values or a daily forecast. |
| Air quality and pollen | Enter coordinates, forecast length and pollen focus. A missing pollen estimate differs from zero. Keep the provider attribution. |
| RSS headlines | Enter an RSS or Atom feed URL. Create one source per feed. Use combined headlines to show feeds together. |
| Google Calendar | Open **Data sources → Google accounts → Connect with Google**. Grant read access. Choose a calendar and save its source. Use additional sources for other calendars. Set privacy options before displaying a shared agenda. |
| Luas | Choose the stop and direction. Check both the destination and the time on the rendered board. |
| Dublin Bus | Enter your NTA key in its secret field. Enter the public stop numbers and optional route filters. Allow the initial reference data to load. |
| Daily quote | Select online, personal or mixed quotes. Enter your own quotes for offline use. Retain the attribution on online quotes. |
| JSON data | Enter the endpoint. Map JSON Pointers to named text, number or boolean fields. Store an optional authentication header in its secret field. |
| QR code | Choose a web address, text, Wi-Fi, email, phone or SMS. Save the source and add **Scannable QR code**. Keep its white border clear. Anyone who scans a Wi-Fi code can recover its credentials. |
| Temperature example | Use the developer demo source. This example does not read a physical temperature sensor. |

**Fetch now** requests source data. **Refresh display** uses the latest saved data and layout. Provider limits, quiet hours and an active screen transfer can affect their timing.

For worked examples, see [calendars, feeds and sensor recipes](source-recipes.md).

## Uninstall and reinstall

1. Open **Device → Plugins**. Choose **Uninstall** beside the plugin.
2. Read the list of affected sources, components and saved designs. Cancel to keep the plugin active, or confirm to remove it.
3. Wait for restart. Paperphase retains saved settings, secrets, designs and placements. The removed plugin stops supplying data.
4. To restore it, choose **Reinstall**, check the repository and confirm the installation.

To remove sensitive data, also remove the relevant source or disconnect the account. Keep private backups under your control.
