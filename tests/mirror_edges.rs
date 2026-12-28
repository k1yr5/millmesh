use millmesh::primitives::make_box;
use millmesh::Mesh;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}

fn vertices_close(a: &Mesh, b: &Mesh) -> bool {
    a.vertices.len() == b.vertices.len()
        && a.vertices
            .iter()
            .zip(&b.vertices)
            .all(|(p, q)| p.iter().zip(q).all(|(x, y)| close(*x, *y)))
}

#[test]
fn mirrored_across_axis_plane_reverses_winding_and_keeps_volume() {
    let m = make_box(2.0, 4.0, 6.0).unwrap();
    let flipped = m.mirrored([1.0, 0.0, 0.0]).unwrap();

    // Mirroring across x = 0 maps [0, 2] on X onto [-2, 0]; Y and Z stay put.
    assert_eq!(flipped.bounds(), ([-2.0, 0.0, 0.0], [0.0, 4.0, 6.0]));

    // Every face is rewound, so the reflected solid still has outward normals.
    assert_eq!(flipped.faces, m.reversed().faces);
    assert!(flipped.is_watertight());
    assert!(close(flipped.volume(), 48.0));
    assert!(flipped.signed_volume() > 0.0);
    assert!(close(flipped.surface_area(), 88.0));

    // The source mesh is untouched.
    assert_eq!(m.bounds(), ([0.0; 3], [2.0, 4.0, 6.0]));

    // Mirroring twice across the same plane restores the original geometry
    // and orientation (up to a double reversal of the winding).
    let back = flipped.mirrored([1.0, 0.0, 0.0]).unwrap();
    assert!(vertices_close(&back, &m));
    assert_eq!(back.faces, m.faces);
}

#[test]
fn mirrored_normal_magnitude_does_not_change_the_result() {
    let m = make_box(2.0, 4.0, 6.0).unwrap();
    let reference = m.mirrored([0.0, 1.0, 0.0]).unwrap();

    // Direction alone matters: unit, tiny and huge normals must all produce
    // the same reflection without underflow or overflow in the length.
    for normal in [
        [0.0, 5.0, 0.0],
        [0.0, -2.5, 0.0],
        [0.0, 1e-300, 0.0],
        [0.0, 1e300, 0.0],
    ] {
        let flipped = m.mirrored(normal).unwrap();
        assert!(
            vertices_close(&flipped, &reference),
            "normal {normal:?} changed the reflected vertices"
        );
        assert_eq!(flipped.faces, reference.faces);
    }

    // A normal pointing the other way describes the same plane, so the box
    // still lands on the negative side of y = 0.
    let other = m.mirrored([0.0, -1.0, 0.0]).unwrap();
    assert_eq!(other.bounds(), ([0.0, -4.0, 0.0], [2.0, 0.0, 6.0]));

    // A diagonal normal keeps volume and watertightness as well.
    let diagonal = m.mirrored([1.0, 2.0, 2.0]).unwrap();
    assert!(diagonal.is_watertight());
    assert!(close(diagonal.volume(), 48.0));
    assert!(diagonal.signed_volume() > 0.0);
}

#[test]
fn mirrored_rejects_zero_and_non_finite_normals() {
    let m = make_box(2.0, 4.0, 6.0).unwrap();

    let err = m.mirrored([0.0, 0.0, 0.0]).unwrap_err();
    assert!(err.contains("non-zero"), "got: {err}");

    for bad in [
        [f64::NAN, 1.0, 0.0],
        [1.0, f64::INFINITY, 0.0],
        [0.0, 0.0, f64::NEG_INFINITY],
    ] {
        let err = m.mirrored(bad).unwrap_err();
        assert!(err.contains("finite"), "normal {bad:?} gave: {err}");
    }
}
