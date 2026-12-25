// L-bracket: base plate + upright tab, two M6 clearance holes, lightening slot.
// Units: millimetres. Z is up; the base sits on the XY build plate (z = 0).
//
//   millmesh run examples/bracket.mm --out out

base = box(40, 30, 4);                                  // 40 x 30 x 4 mm plate
upright = box(40, 4, 18).translate(0, 26, 0);           // back wall, 18 mm tall

// Two through-holes for M6 bolts; cylinders extend past the top face.
holes = cylinder(3, 12).translate(10, 10, 0)
    .union(cylinder(3, 12).translate(30, 10, 0));

// Horizontal lightening slot through the upright (axis along X).
slot = cylinder(5, 60, 32).rotate(0, 90, 0).translate(-10, 28, 10);

bracket = base.union(upright).sub(holes).sub(slot);

export(bracket, "bracket.stl");                         // binary STL
export_ascii(bracket, "bracket.ascii.stl");             // ASCII STL
export(bracket, "bracket.obj");                         // Wavefront OBJ

print(volume(bracket));
print(watertight(bracket), triangles(bracket));
