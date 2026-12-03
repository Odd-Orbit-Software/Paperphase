# Measure and print the e-paper frame

Open `epaper_frame.scad` from the repository root in OpenSCAD.

1. Select `assembly`. Press **F5** for an exploded rear view of the glass, Pi, Driver HAT and translucent cover.
2. Set `exploded_gap = 0` to see the assembled frame.
3. Set `cover_view = "off"` to inspect the electronics. Select `"solid"` to inspect the closed shell.
4. Rotate the model to the front. Check that the bezel clears the active area.

## Measurements before printing

Use the panel centre as the XY origin. Looking into the open rear, right is +X and up is +Y. For a top or bottom edge enter X as the offset. For a left or right edge enter Y.

| Measure on your hardware | Settings to adjust |
| --- | --- |
| Glass outline, thickness including backing, four inactive margins and permissible edge contact. With margins measured from the rear, the active centre is half of (left minus right, bottom minus top). Measure any projecting rear features and allow for print variation and deck bow. | `panel_size`, `panel_thickness`, `active_center`, `edge_seat_width`, `panel_xy_play`, `panel_back_gap` |
| Flex exit edge and centre, widest stiffener, safe bend radius and usable length to the HAT socket in its installed orientation. Check that the free end can be threaded and its contacts reach the socket the right way up. | `flex_side`, `flex_center`, `flex_clear_width`, `flex_inward_reach`, `flex_outward_reach`, `hat_center`, `hat_rotation` |
| PCB outlines, component and header heights on both sides, and actual board supports. For printed posts, measure hole diameter, centre positions relative to each board and the component-free area around each hole. Check the cable or harness between boards. | Board sizes, centres, rotations, mount modes, under-gaps, above-PCB heights, `pi_pattern`, `pi_pattern_center`, `hat_holes`, post dimensions and `bay_height` |
| With your Pi and supports in position, measure where the power plug and card cross the case walls. Include the plug moulding, socket setback, insertion and extraction travel and space to grip the card with the cover installed. | `power_*` and `sd_*` side, centre, width and sill. Adjust Pi position and rotation as needed. |
| Screw head diameter, under-head length, material-specific pilot diameter, printer hole accuracy and usable bed size. | Fastener variables and the 202.1 × 143.1 mm default footprint. Allow extra bed area if using a brim. |

## Export and assembly

Select a printable `part`, press **F6**, then **F7** to export its STL. To export all three from the workspace root with saved settings, run:

```sh
openscad -D 'part="front_bezel"' -o front_bezel.stl epaper_frame.scad
openscad -D 'part="rear_case"'   -o rear_case.stl   epaper_frame.scad
openscad -D 'part="rear_cover"'  -o rear_cover.stl  epaper_frame.scad
```

Each export is bed-oriented. Print the bezel face down, the case with the flat deck down, and the cover flat. First test the pocket, hole sizing and port positions with a dummy panel and the intended hardware. Dry-fit the boards and plugs, route the flex with a relaxed bend, and check that the cover clears the highest connector and wire.

1. Install the PCB supports on the indicated islands, or use the printed posts after confirming the hole patterns. Allow space to operate the HAT socket latch.
2. Place the bezel face down on a clean surface and seat the glass on its outer border. Guide the flex through the case slot as you lower the case onto the bezel rim. The deck must seat freely with clearance over the glass.
3. Fasten the case through the four deck holes. At the example sizes the screws pass through 2.8 mm of deck before entering 3.6 mm blind pilots. Leave clearance at the bottom of each pilot.
4. Connect the electronics and check plug insertion and card removal. Attach the cover with its own four screws. The example cover is 2.4 mm thick with 6 mm blind pilots in the case posts. Remove only these screws for electronics access.
