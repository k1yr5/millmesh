// Phone stand: a wedge dock with a backrest, a front lip and a charging-cable
// pass-through. Units: millimetres. The stand sits on the XY build plate.
//
//   millmesh run examples/phone_stand.mm --out out

// Wedge is 80 mm wide, 75 mm deep, 14 mm tall at the back (y = 0) and tapers
// to the build plate at y = 75.
base = wedge(80, 75, 14);

// Backrest: 70 x 5 x 34 mm slab at the rear, inset 5 mm from each side.
backrest = box(70, 5, 34).translate(5, 0, 0);

// Front lip: stops the phone sliding off the low end of the slope.
lip = box(70, 5, 9).translate(5, 62, 0);

// Charging cable pass-through: a 14 mm hole through the backrest at z = 24.
cable_hole = cylinder(7, 20, 24).rotate(90, 0, 0).translate(40, 8, 24);

stand = base.union(backrest).union(lip).sub(cable_hole);

export(stand, "phone_stand.stl");
export(stand, "phone_stand.obj");

print(volume(stand));
print(watertight(stand), triangles(stand));
