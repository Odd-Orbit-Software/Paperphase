# Landscape e-paper frame

The 7.5-inch panel loads from the rear and rests face-down in a pocket.
With the example dimensions, all three printed parts measure 202.1 × 143.1 mm.
The assembled frame measures 29.5 mm deep before screw heads.

![Exploded rear view. The Pi sits by two edge notches, the Driver HAT has a separate mounting island, and the light opening beyond it is the flex passage. The cover is hidden.](images/epaper-frame.png)

| Part | How it holds the assembly together |
| --- | --- |
| Front bezel | A 1.8 mm perimeter seat supports the outer glass, interrupted at the flex exit. Between the seat and the window the faceplate steps away from the glass by 0.8 mm. The window allows for the active-area offset and the full permitted lateral movement. |
| Rear case | The flat underside seats on the bezel rim outside the glass and captures the panel with a nominal 0.8 mm rear gap. Four screws go through the deck into blind bezel pilots. A rectangular passage crosses the glass edge through the deck and the raised bezel rim. |
| Rear cover | Four independent screws engage blind posts on the long case walls. The power and card notches extend up to the cover so the case prints without a roof over either opening. |

The Pi and Driver HAT each have a movable mounting island. The default islands accept adhesive-backed PCB supports supplied by the builder. The optional printed posts grow from the islands and accept screws from the component side. The Pi option takes a rectangular pitch and a centre offset. The HAT option takes a list of measured hole centres. Both leave the deck intact beneath the screws. In the preview, green marks the Pi, blue marks the HAT, and translucent blocks show the chosen maximum component heights.

The example puts both boards side by side and leaves the choice of interconnect to the builder. The model checks the window against the bearing strip, board envelopes against the cover, and board footprints against the walls, fasteners and flex passage. Tail routing, connector mating, hardware tolerances and deck flatness require a physical fit check. See the [measurement and printing guide](../usage/epaper-frame.md).
