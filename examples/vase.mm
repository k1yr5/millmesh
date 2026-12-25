// Hollow vase, revolved from a closed (r, z) profile. Units: millimetres.
// The profile loop is counter-clockwise: outer wall up, over the flared rim,
// inner wall down, across the inner floor, and back down the axis.
//
//   millmesh run examples/vase.mm --out out

profile = [
    [0, 0],          // outer bottom, on the axis
    [14, 0],
    [18, 3],
    [25, 10],
    [31, 24],        // widest point of the belly
    [29, 38],
    [22, 50],
    [15, 58],
    [14, 64],
    [18, 68],        // flared lip, outer edge
    [14.8, 68],      // lip, inner edge (3.2 mm wall)
    [11.2, 64],
    [12.2, 58],
    [19.2, 50],
    [26.2, 38],
    [28.2, 24],
    [22.4, 10.5],
    [16, 4],         // inner wall meets the floor
    [9, 4],
    [0, 4],          // inner floor centre, on the axis
];

vase = revolve(profile, 64);

export(vase, "vase.stl");
export(vase, "vase.obj");

print(volume(vase));
print(surface_area(vase));
print(watertight(vase), triangles(vase));
