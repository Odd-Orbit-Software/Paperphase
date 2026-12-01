# Design a display

A component occupies one rectangle on the screen. It can contain several items, such as a heading, temperature and icon. Plugin templates give you a starting design. You can also build one from a blank component.

![The display editor with the preview, component list and inspector](../design/images/uiux-desktop.png)

## Place a template

1. [Configure a data source](plugins-sources.md). Wait for its first successful fetch.
2. Open **Display → Edit layout → Add component**. Choose the source and a template.
3. Select the new component. Drag it into a free area. Use the position and size controls for exact placement.
4. Check the field values, units and text size in the draft. Use **Fit** to see all four edges.
5. Choose **Save to display**. Open **On display** to inspect the last completed frame. Expand **Read displayed text** to read its values.

The draft is private to the editor tab until you save it. A saved layout can wait for a screen update. **On display** follows the screen acknowledgement.

## Build a reusable weather component

1. Open **Display → Component designs**. Choose **Create design** beside the weather plugin. Choose a blank design or start from its template.
2. Select your weather source. Add a text item for the location. Add a data field for the current temperature. Choose its dataset, field and row.
3. Use **Text & size** to set readable text. Leave room for a minus sign, longer names and different units.
4. Use **Stack items** for a vertical list. Choose **Arrange freely** to position each item in its own box.
5. Give the design a name. Choose **Fit to contents** and inspect clipping warnings. Enlarge an item box if its longest value does not fit.
6. Choose **Save design** to keep a reusable copy. **Add to display** inserts a copy in the current layout draft. Choose **Save to display** to apply that draft.

![A weather component in the component designer](../design/images/component-designer-weather.png)

Select **Design this component** to edit an existing placement. **Apply to layout** returns those edits to the draft. **Close designer** returns to the previous draft. A saved design can be reused with another compatible source.

## Work with the keyboard

Use the component list to select a component. Use the arrow keys to move it. Hold Shift to move eight pixels. Delete removes a selected canvas item. Undo restores the previous edit. Inside a text field, Delete edits text. Save or discard pending edits before a software update.

To change what appears during the day, [schedule display pages](schedule-display.md).
