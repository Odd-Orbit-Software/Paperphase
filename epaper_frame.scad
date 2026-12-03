// Paperphase landscape e-paper frame. All dimensions are millimetres.
// Coordinate system: look into the open REAR, with the long edges horizontal.
// Panel centre = XY origin, right = +X, up = +Y, toward the cover = +Z.
// A measurement taken while looking at the display face is mirrored in X.
// In OpenSCAD choose part, press F5 to inspect or F6 then F7 to export an STL.

/* [View] */
part = "assembly"; // [assembly,front_bezel,rear_case,rear_cover]
exploded_gap = 12; // 0 seats all parts; applies only to assembly
cover_view = "ghost"; // [ghost,solid,off]
show_height_envelopes = true; // Maximum component envelopes in F5 preview

/* [Glass and aperture] */
// Verify glass outline, overall stack thickness and any backing/protrusions.
panel_size = [177.2, 118.2];
active_size = [163.2, 97.92];
panel_thickness = 1.3; // PLACEHOLDER including bonded backing
active_center = [0, 0]; // PLACEHOLDER: measure all four active-to-glass margins
panel_xy_play = 0.45; // clearance on EACH side; allows panel movement
window_extra = 0.5; // per side, in addition to allowance for panel movement
edge_seat_width = 1.8; // contact on outer glass only; verify allowed contact strip
seat_lift = 0.8; // recess behind the faceplate between seat and aperture
panel_back_gap = 0.8; // air behind seated glass; include backing, bow and print error

/* [Printed shell] */
face_thickness = 2.4;
border_outside_pocket = 12;
outer_corner_radius = 4;
wall_thickness = 2.4;
deck_thickness = 2.8;
bay_height = 19; // deck upper surface to cover inner surface
cover_thickness = 2.4;

/* [Shell fasteners] */
// Starting sizes for small pan-head thread-forming screws in plastic.
// Verify pilot and clearance on a coupon. Measure actual under-head lengths.
// Case screw grip = deck thickness; cover screw grip = cover thickness.
// Screw engagement must be shorter than pilot_depth to avoid bottoming out.
screw_clearance_d = 2.9;
screw_head_d = 5.5;
pilot_d = 2.1;
bezel_pilot_depth = 3.6;
cover_pilot_depth = 6;
case_screw_edge_offset = 6; // inward from both outer edges at each corner
cover_post_d = 8;
cover_post_end_offset = 29; // from short outer edge, along X
cover_post_wall_offset = 4.2; // from long outer edge, along Y

/* [Flex route] */
// EXAMPLE cutout only. Measure tail exit edge and centre from panel centre,
// tail/stiffener width, safe bend radius, and length to the HAT socket.
// Slot is shared by the bezel rim/edge seat and the case deck. Its outer
// reach gives the tail room to turn behind the glass. Account for the bend
// and lateral play in BOTH reaches. Nothing fixes the tail to this location.
flex_side = "top"; // [top,bottom,left,right]
flex_center = 0; // X on top/bottom, Y on left/right; always global positive axes
flex_clear_width = 28; // tail/stiffener width PLUS lateral clearance
flex_inward_reach = 8; // from nominal glass edge toward glass centre
flex_outward_reach = 7; // from nominal glass edge toward case wall

/* [Separate board mounts] */
// These positions are an example side-by-side wiring layout. Measure PCB
// dimensions, orientation, header/solder heights and interconnect reach.
// No Pi variant, header type, stacking or HAT hole pattern is assumed.
// "adhesive_feet": flat printed island for bought adhesive PCB supports.
// Use supports matched to approved attachment points and real underside keep-outs.
// "posts": blind printed bosses. Enable only after measuring actual holes.
// Centers are global XY. Hole coordinates are PCB-local, origin at PCB centre,
// with +X along its length before rotation. Rotations are CCW from the rear.
pi_size = [65, 30];
pi_center = [-60, -46];
pi_rotation = 0; // [0,90,180,270]
pi_mount = "adhesive_feet"; // [adhesive_feet,posts]
pi_pattern = [58, 23]; // supplied approximate pitch; confirm rectangular pattern
pi_pattern_center = [0, 0]; // PLACEHOLDER: measure relative to PCB centre
pi_pcb_thickness = 1.6;
pi_under_gap = 5; // island top to PCB underside, match actual adhesive feet or posts
pi_above_pcb = 7; // PLACEHOLDER: highest populated component above PCB

hat_size = [65, 30.2];
hat_center = [43, 18];
hat_rotation = 0; // [0,90,180,270]
hat_mount = "adhesive_feet"; // [adhesive_feet,posts]
hat_holes = []; // MEASURE: list of [x,y] holes relative to HAT centre before rotation
hat_pcb_thickness = 1.6;
hat_under_gap = 5;
hat_above_pcb = 8;

island_height = 1.2;
board_post_d = 5.5; // confirm annular bearing surface and nearby parts
pcb_hole_d = 2.75; // mock-up only, when showing posts; verify against both boards
board_pilot_d = 2.0; // tune for selected board screw and PCB hole
board_pilot_depth = 3.6; // match screw engagement below PCB, leave a closed bottom

/* [Pi access] */
// EXAMPLE edge-open notches. Measure installed port position, plug BODY,
// insertion direction, socket setback, card extraction stroke and finger room.
// Offsets are case coordinates, using the same signs as flex_center.
// Sill height is above the deck. Clear height above sill = bay_height - sill.
// Move/rotate the Pi to give both items a straight insertion/removal path.
power_side = "bottom"; // [bottom,top,left,right]
power_center = -54;
power_clear_width = 17;
power_sill = 2;
sd_side = "left"; // [left,right,top,bottom]
sd_center = -46;
sd_clear_width = 17;
sd_sill = 2;

/* [Hidden] */
eps = 0.02;
$fn = 48;
pocket = panel_size + [2,2]*panel_xy_play;
outer = pocket + [2,2]*border_outside_pocket;
window = active_size + [2,2]*(window_extra + panel_xy_play);
seat_opening = panel_size - [2,2]*edge_seat_width;
seat_z = face_thickness + seat_lift;
bezel_h = seat_z + panel_thickness + panel_back_gap;
case_h = deck_thickness + bay_height;
case_screws = [for (sx=[-1,1], sy=[-1,1])
    [sx*(outer.x/2-case_screw_edge_offset), sy*(outer.y/2-case_screw_edge_offset)]];
cover_posts = [for (sx=[-1,1], sy=[-1,1])
    [sx*(outer.x/2-cover_post_end_offset), sy*(outer.y/2-cover_post_wall_offset)]];
pi_holes = [for (sx=[-1,1], sy=[-1,1])
    pi_pattern_center + [sx*pi_pattern.x/2, sy*pi_pattern.y/2]];

function horizontal(side) = side=="top" || side=="bottom";
function valid_side(side) = horizontal(side) || side=="left" || side=="right";
function tangent(p, side) = horizontal(side) ? p.x : p.y;
function normal(p, side) = horizontal(side) ? p.y : p.x;
function edge_sign(side) = side=="top" || side=="right" ? 1 : -1;
function edge_xy(side,t,r) = horizontal(side) ? [t,edge_sign(side)*r] : [edge_sign(side)*r,t];
function edge_size(side,w,d) = horizontal(side) ? [w,d] : [d,w];
function rotated_size(s, a) = (a==90 || a==270) ? [s.y,s.x] : s;
function rects_clear(c,s,d,t) =
    abs(c.x-d.x) > (s.x+t.x)/2 || abs(c.y-d.y) > (s.y+t.y)/2;

module slab(s, h) {
    translate([-s.x/2,-s.y/2,0]) cube([s.x,s.y,h]);
}

module shell_outline(h) {
    linear_extrude(h) offset(r=outer_corner_radius)
        square(outer - [2,2]*outer_corner_radius, center=true);
}

module bore(p, z, d, depth) {
    translate([p.x,p.y,z]) cylinder(d=d,h=depth);
}

// A rectangular opening in edge coordinates. Near/far are radial distances
// from the origin. On opposite edges the tangent coordinate keeps its sign.
module edge_cut(side, center, width, near, far, z, h) {
    c = edge_xy(side,center,(near+far)/2);
    translate([c.x,c.y,z]) slab(edge_size(side,width,far-near),h);
}

flex_r = normal(panel_size,flex_side)/2;
flex_footprint = edge_size(flex_side,flex_clear_width,flex_outward_reach+flex_inward_reach);
flex_xy = edge_xy(flex_side,flex_center,flex_r+(flex_outward_reach-flex_inward_reach)/2);

module flex_cut(z,h) {
    edge_cut(flex_side,flex_center,flex_clear_width,flex_r-flex_inward_reach,
             flex_r+flex_outward_reach,z,h);
}

module front_bezel() {
    difference() {
        shell_outline(bezel_h);
        translate([active_center.x,active_center.y,-eps])
            slab(window,bezel_h+2*eps);
        // Steps widen toward the rear: front face, narrow bearing seat, pocket.
        translate([0,0,face_thickness]) slab(seat_opening,bezel_h);
        translate([0,0,seat_z]) slab(pocket,bezel_h);
        flex_cut(face_thickness,bezel_h);
        for (p=case_screws)
            bore(p,bezel_h-bezel_pilot_depth,pilot_d,bezel_pilot_depth+eps);
    }
}

module board_mount(s, center, angle, mode, holes, gap) {
    translate([center.x,center.y,deck_thickness]) rotate([0,0,angle]) {
        translate([0,0,-eps]) slab(s,island_height+eps);
        if (mode=="posts") for (p=holes)
            difference() {
                bore(p,island_height-eps,board_post_d,gap+eps);
                bore(p,island_height+gap-board_pilot_depth,board_pilot_d,board_pilot_depth+eps);
            }
    }
}

module access_cut(side, offset, width, sill) {
    r = normal(outer,side)/2;
    edge_cut(side,offset,width,r-wall_thickness-eps,r+eps,
             deck_thickness+sill,bay_height-sill+eps);
}

module rear_case() {
    difference() {
        union() {
            difference() {
                shell_outline(case_h);
                translate([0,0,deck_thickness]) slab(outer-[2,2]*wall_thickness,case_h);
            }
            for (p=cover_posts) bore(p,deck_thickness-eps,cover_post_d,bay_height+eps);
            board_mount(pi_size,pi_center,pi_rotation,pi_mount,pi_holes,pi_under_gap);
            board_mount(hat_size,hat_center,hat_rotation,hat_mount,hat_holes,hat_under_gap);
        }
        flex_cut(-eps,deck_thickness+2*eps);
        for (p=case_screws) bore(p,-eps,screw_clearance_d,deck_thickness+2*eps);
        for (p=cover_posts)
            bore(p,case_h-cover_pilot_depth,pilot_d,cover_pilot_depth+eps);
        access_cut(power_side,power_center,power_clear_width,power_sill);
        access_cut(sd_side,sd_center,sd_clear_width,sd_sill);
    }
}

module rear_cover() {
    difference() {
        shell_outline(cover_thickness);
        for (p=cover_posts) bore(p,-eps,screw_clearance_d,cover_thickness+2*eps);
    }
}

module board_mock(s,center,angle,gap,thickness,above,tint,mode,holes) {
    translate([center.x,center.y,deck_thickness+island_height+gap])
        rotate([0,0,angle]) {
            color(tint) difference() {
                slab(s,thickness);
                if (mode=="posts") for (p=holes)
                    bore(p,-eps,pcb_hole_d,thickness+2*eps);
            }
            if (show_height_envelopes && above>eps)
                %translate([0,0,thickness+eps]) slab(s,above-eps);
        }
}

module assembly() {
    color("Gainsboro") front_bezel();
    translate([0,0,seat_z+exploded_gap]) {
        color("SlateGray") slab(panel_size,panel_thickness);
        // Colour patch on the viewing face only, to check aperture registration.
        color("Ivory") translate([active_center.x,active_center.y,-eps])
            slab(active_size,eps);
    }
    translate([0,0,bezel_h+2*exploded_gap]) {
        color("DarkSlateGray") rear_case();
        board_mock(pi_size,pi_center,pi_rotation,pi_under_gap,pi_pcb_thickness,
                   pi_above_pcb,"SeaGreen",pi_mount,pi_holes);
        board_mock(hat_size,hat_center,hat_rotation,hat_under_gap,hat_pcb_thickness,
                   hat_above_pcb,"SteelBlue",hat_mount,hat_holes);
        translate([0,0,case_h+exploded_gap])
            if (cover_view=="solid") color("Silver") rear_cover();
            else if (cover_view=="ghost") %rear_cover();
    }
}

module check_access(side,offset,width,sill) {
    assert(valid_side(side) && width>0 && sill>=0 && sill<bay_height,
           "Check wall, width and sill of access notch");
    assert(abs(offset)+width/2 < tangent(outer,side)/2-outer_corner_radius,
           "Access notch crosses a corner");
    c = edge_xy(side,offset,(normal(outer,side)-wall_thickness)/2);
    for (p=cover_posts)
        assert(rects_clear(c,edge_size(side,width,wall_thickness),p,[1,1]*cover_post_d),
               "Access notch hits a cover post");
}

module check_board(s,c,a,mode,holes,gap,thickness,above) {
    footprint = rotated_size(s,a);
    assert(a==0 || a==90 || a==180 || a==270, "Use quarter-turn board rotations");
    assert(mode=="adhesive_feet" || mode=="posts","Unknown board mount");
    assert(min(s)>0 && gap>0 && thickness>0 && above>=0 &&
           island_height+gap+thickness+above < bay_height,"Check board height and size");
    for (i=[0,1])
        assert(abs(c[i])+footprint[i]/2 < outer[i]/2-wall_thickness,"PCB crosses wall");
    for (p=cover_posts)
        assert(rects_clear(c,footprint,p,[1,1]*cover_post_d),"PCB overlaps cover post");
    for (p=case_screws)
        assert(rects_clear(c,footprint,p,[1,1]*screw_head_d),"PCB obstructs case screw");
    assert(rects_clear(c,footprint,flex_xy,flex_footprint),
           "Board island overlaps flex passage; move board or route");
    if (mode=="posts") {
        assert(len(holes)>=2 && board_pilot_depth>0 && board_pilot_depth<gap &&
               board_pilot_d>0 && board_pilot_d<board_post_d,"Check board holes and blind pilot depth");
        for (p=holes, i=[0,1])
            assert(abs(p[i])+board_post_d/2<=s[i]/2,"Board post extends beyond island");
    }
}

module validate() {
    assert(panel_xy_play>=0 && seat_lift>0 && panel_thickness>0 && panel_back_gap>0 &&
           window_extra>0 && edge_seat_width>panel_xy_play,"Check glass capture clearances");
    for (i=[0,1])
        assert(abs(active_center[i])+window[i]/2 < seat_opening[i]/2,
               "Aperture reaches glass bearing strip; check active offsets and edge seat");
    assert(face_thickness>0 && wall_thickness>0 && deck_thickness>0 && cover_thickness>0 &&
           island_height>0 && outer_corner_radius>0 && outer_corner_radius<min(outer)/2,
           "Check positive shell dimensions");
    assert(cover_post_wall_offset>=cover_post_d/2,
           "Cover post projects beyond case outline");
    assert(cover_post_wall_offset-cover_post_d/2 < wall_thickness &&
           cover_post_end_offset>outer_corner_radius+cover_post_d/2,"Check cover post attachment");
    assert(bezel_pilot_depth>0 && bezel_pilot_depth<bezel_h &&
           cover_pilot_depth>0 && cover_pilot_depth<bay_height,"Check blind pilot depths");
    assert(pilot_d>0 && pilot_d<screw_clearance_d && screw_clearance_d<screw_head_d &&
           screw_head_d<cover_post_d && case_screw_edge_offset>wall_thickness+screw_head_d/2 &&
           case_screw_edge_offset>=outer_corner_radius &&
           case_screw_edge_offset+pilot_d/2<border_outside_pocket,
           "Check fastener seats and pocket margin");
    assert(valid_side(flex_side) && flex_clear_width>0 && flex_inward_reach>0 &&
           flex_outward_reach>panel_xy_play &&
           normal(panel_size,flex_side)/2+flex_outward_reach < normal(outer,flex_side)/2-wall_thickness &&
           abs(flex_center)+flex_clear_width/2 <= tangent(panel_size,flex_side)/2,
           "Flex passage must cross the pocket edge and clear the case wall and corners");
    for (p=case_screws) {
        assert(rects_clear(p,[1,1]*screw_head_d,flex_xy,flex_footprint),
               "Case fastener overlaps flex passage");
        for (q=cover_posts)
            assert(norm(p-q)>(screw_head_d+cover_post_d)/2,"Conflicting case and cover screws");
    }
    for (p=cover_posts)
        assert(rects_clear(p,[1,1]*cover_post_d,flex_xy,flex_footprint),
               "Cover post overlaps flex passage");
    check_access(power_side,power_center,power_clear_width,power_sill);
    check_access(sd_side,sd_center,sd_clear_width,sd_sill);
    check_board(pi_size,pi_center,pi_rotation,pi_mount,pi_holes,pi_under_gap,pi_pcb_thickness,pi_above_pcb);
    check_board(hat_size,hat_center,hat_rotation,hat_mount,hat_holes,hat_under_gap,hat_pcb_thickness,hat_above_pcb);
    assert(rects_clear(pi_center,rotated_size(pi_size,pi_rotation),
                       hat_center,rotated_size(hat_size,hat_rotation)),"Board islands overlap");
    children();
}

validate() {
    if (part=="assembly") assembly();
    else if (part=="front_bezel") front_bezel();
    else if (part=="rear_case") rear_case();
    else if (part=="rear_cover") rear_cover();
    else assert(false,str("Unknown part: ",part));
}
