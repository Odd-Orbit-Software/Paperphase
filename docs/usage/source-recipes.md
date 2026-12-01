# Configure common displays

## Combine headlines from several feeds

1. Open **Data sources**. Add one RSS connection per feed. Enter the feed's RSS or Atom URL.
2. Enter the same **Combined headline group** name for each connection. Enable and save each source.
3. Open **Display → Edit layout → Add component**. Choose **Combined headlines** from any feed in that group.
4. Save the layout. Check that the board identifies the source of each headline. To exclude a feed from combined lists, clear its group name.

## Link calendars

1. Open your Pi's editor while connected to its local network. Save any pending form or layout.
2. Open **Data sources → Google accounts → Connect with Google**. Select the account and approve the read-only calendar permissions.
3. Finish in the same browser within ten minutes. Google returns you to the Pi. If the attempt expires, start a new one.
4. Choose **Choose a calendar**. Select the calendar, timezone, event window and privacy settings. Save the source.
5. Repeat for each calendar or account you want to include. Add the combined agenda to the layout.
6. Review the draft for private titles, locations and descriptions before you save to a shared screen.

A normal user needs no Google client JSON. If access expires, open **Google accounts** and reconnect. If the status request fails, use **Retry**. Disconnecting an account removes its stored authorization from the Pi. Check cached events, saved designs and private backups separately.

## Display a Wi-Fi QR code

Open **Data sources → Add data source → QR code**. Select **Wi-Fi network**. Enter the SSID, security type and password. Set the hidden-network option if the SSID is hidden.

Save the source. When its first fetch succeeds, add **Scannable QR code** in the layout editor. Scan the result on the actual panel. Increase **QR size (px)** if your phone cannot scan a dense code. Keep the white margin around the code free of other items. A photo of the code can reveal the network credentials.

## Map a JSON sensor reading

For an endpoint with the following response, use the mapping below.

```json
{"observed_at":1700000000,"sensors":[{"name":"Office","temperature":20.5,"open":false}]}
```

| Source setting | Example value |
| --- | --- |
| Records pointer | `/sensors` |
| Observation timestamp pointer | `/observed_at` |
| Field ID `room` | Pointer `/name`, type text |
| Field ID `temperature` | Pointer `/temperature`, type number, unit C |
| Field ID `open` | Pointer `/open`, type boolean |

Field pointers start at each selected record. The timestamp pointer starts at the whole document. Save the source. Bind a component to its first row and select the temperature field. Check that the sample reads 20.5. A missing value differs from zero or false.

![A JSON source with field mappings](../design/images/generic-json-settings.png)

## Read a transport board

For **Luas**, select a stop and direction. Add the stop board and check each tram's destination. For **Dublin Bus**, enter your NTA key and the public stop numbers shown at the stops. The first fetch can wait for timetable reference data.

Choose **Bus stop board** for one stop. A multi-stop template needs more space. If the template cannot fit, use **Create custom design** and select fewer rows. Display the departure status beside the time. A scheduled time, a cancellation and a live prediction have different meanings. Check the last observation time before relying on a departure.

## Read weather and air quality

Configure separate weather and air-quality sources for each location. A label names the location. Coordinates determine which forecast the provider returns. Include the unit and location beside the value. Preserve source attribution when you edit a template. A missing pollen estimate can depend on the region or season.
