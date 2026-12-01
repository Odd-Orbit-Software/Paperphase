# Rotate components and schedule pages

Use a rotating component when several items share one rectangle. Use a display page when you want to change the whole layout.

## Rotate items in one space

1. Open **Display → Edit layout**. Select the component that should occupy the shared space.
2. Open its rotation controls. Add another item from a template, saved design or existing component.
3. Use **Previous**, **Next** or **Preview** to check each item. Size the shared area to fit the largest item.
4. Set the order and dwell time under **Timing & pause**. Choose **Save to display**.

Each item gets its display time after a successful screen update. Preview controls affect your browser view. They do not force the panel to advance.

![The rotation controls beside a component preview](../design/images/component-rotation.png)

## Schedule a morning page

1. Open **Edit layout → Display pages → Add page**. Name the page **Morning**.
2. Select a component. In **Position → Show component on**, choose **Morning**. Choose **Every page (pinned)** for a clock that should always appear.
3. Add a second page for the rest of the day. Leave space for pinned components on both pages.
4. On the morning page, choose **When to show → Time of day**. Set the timezone and start and end times. Keep another page eligible outside that window.
5. Preview each page. Choose **Save to display**.

## Set quiet hours

Open **Device → Display settings**. Expand the refresh settings. Enable quiet hours and enter the timezone, start and end times. Save the settings. During quiet hours, sources can still fetch data. The screen keeps its last frame. When quiet hours end, Paperphase uses the latest eligible layout and values.

An explicit software update can show a maintenance notice during quiet hours. A refresh request can wait for a transfer or recovery to finish.
