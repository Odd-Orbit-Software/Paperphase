# Show components in turns

1. Choose **Edit layout**.
2. Select the component that should appear first.
3. In **Content**, choose **Show in turns**.

The rotating area uses the component’s current size and position. Other components keep their space.

Choose **Add item** to move another component from the display, use a saved
design, or create a custom item. Moving frees its former position in the draft.
Saved designs become independent copies. Items keep their text sizes and
bindings. A larger design must be edited to fit, or you can explicitly resize
the shared area when there is enough free space. Neighbours are never moved
automatically. Each area can hold up to eight items.

Use **Previous**, **Next** or an item's **Preview** button to inspect each view.
These controls only change your browser preview, including after you save.
Use **Edit design** to open the familiar component designer, then **Apply to
item** to return to the layout draft. Library Save design remains separate.
Move items up/down to set order, or Remove to remove a copy from the area.
The area must contain at least one item. **Keep as single component** removes rotation when only
one item remains. Undo or Discard can recover draft changes.

Open **Timing & pause** to change the five-minute default or pause rotation.
When paused, choose which item to keep showing. Use **Save to display** to apply
your item, order and timing edits. The **On display** line reports acknowledged
content independently of the item you are previewing.

Time per item starts when it has been successfully shown. Screen spacing,
quiet hours, recovery and full cleanup can delay a switch. Changing data within
an item does not restart its time. After quiet hours the next item gets a full
turn. Missed turns are not replayed. A restart begins with the first item (or
the configured paused item). Keep urgent information in a pinned component.

In Position, size the shared area to fit its largest item. Smaller items keep
their own dimensions at the top-left, leaving blank space inside the reserved
rectangle. Style's Update method combines with each member's preference (editable in that
item's designer under Style).
Screen-wide cleanup limits always apply. Data fetching continues on its own
schedule and is not triggered by rotation.

## Rotate whole display pages by time of day

1. Open **Edit layout → Display pages → Add page**. Give the page a name and a
   dwell time. New pages default to five minutes.
2. Select an existing component. Under **Position → Show component on**, choose
   a page or **Every page (pinned)**. Existing components start pinned. New
   components go on the page you are previewing.
3. Add another page and use **Move earlier** or **Move later** to set the order.
   Pages can reuse the same screen space. Leave room for pinned components on
   every page.
4. For a scheduled page, set **When to show → Time of day**, choose the timezone
   and enter the start and end times. For example, 21:00 to 07:00 runs overnight.
   Use **All day** for a page that can fill gaps between scheduled views.
5. Use **Preview page** to inspect each layout, then **Save to display**.
   Previewing a page leaves the Pi's current image alone.

When several pages are eligible they take turns. When no page is eligible only
pinned items show. The end time belongs to the next window. Quiet hours and the
panel's minimum refresh interval can delay when a change appears on the glass.
To remove a page, move its components to another page or pin them first.
