// Six-sided die (20 mm cube) with faceted pip indentations.
// Opposite faces sum to 7: 1 top, 6 bottom, 2 front, 5 back, 3 left, 4 right.
// Units: millimetres.
//
//   millmesh run examples/dice.mm --out out
//
// Each pip uses a 4-segment "sphere" (a square bipyramid, 8 triangles). That
// keeps 21 boolean cuts fast (about half a second in release) while giving the
// die a crisp, low-poly gem-cut look. Use sphere(2.3, 12) for rounder pips if
// you are patient and want smoother dimples.

d = box(20, 20, 20);
pip = sphere(2.3, 4);               // half inside / half outside the face

// 1 pip - top face (z = 20)
d = d.sub(pip.translate(10, 10, 20));

// 6 pips - bottom face (z = 0)
d = d.sub(pip.translate(6.2, 5.5, 0));
d = d.sub(pip.translate(13.8, 5.5, 0));
d = d.sub(pip.translate(6.2, 10, 0));
d = d.sub(pip.translate(13.8, 10, 0));
d = d.sub(pip.translate(6.2, 14.5, 0));
d = d.sub(pip.translate(13.8, 14.5, 0));

// 2 pips - front face (y = 0)
d = d.sub(pip.translate(6.5, 0, 13.5));
d = d.sub(pip.translate(13.5, 0, 6.5));

// 5 pips - back face (y = 20)
d = d.sub(pip.translate(6.2, 20, 6.2));
d = d.sub(pip.translate(6.2, 20, 13.8));
d = d.sub(pip.translate(13.8, 20, 6.2));
d = d.sub(pip.translate(13.8, 20, 13.8));
d = d.sub(pip.translate(10, 20, 10));

// 3 pips - left face (x = 0)
d = d.sub(pip.translate(0, 6.2, 6.2));
d = d.sub(pip.translate(0, 10, 10));
d = d.sub(pip.translate(0, 13.8, 13.8));

// 4 pips - right face (x = 20)
d = d.sub(pip.translate(20, 6.2, 6.2));
d = d.sub(pip.translate(20, 13.8, 6.2));
d = d.sub(pip.translate(20, 6.2, 13.8));
d = d.sub(pip.translate(20, 13.8, 13.8));

export(d, "dice.stl");
export(d, "dice.obj");

print(volume(d));
print(watertight(d), triangles(d));
