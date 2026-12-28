use millmesh::mesh::canonicalize_within;
use millmesh::primitives::make_box;
use millmesh::Mesh;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}

#[test]
fn translated_moves_bounds_and_preserves_volume() {
    let m = make_box(2.0, 4.0, 6.0).unwrap();
    let moved = m.translated(-10.0, 3.5, 7.25);

    let (min, max) = moved.bounds();
    assert_eq!(min, [-10.0, 3.5, 7.25]);
    assert_eq!(max, [-8.0, 7.5, 13.25]);
    assert!(close(moved.volume(), 48.0));
    assert!(close(moved.surface_area(), 88.0));
    assert!(moved.is_watertight());
    // The source mesh must not be modified by the transform.
    assert_eq!(m.bounds(), ([0.0; 3], [2.0, 4.0, 6.0]));

    // An empty mesh stays empty and has zero bounds after translation.
    let empty = Mesh::new(vec![], vec![]).translated(1.0, 2.0, 3.0);
    assert!(empty.is_empty());
    assert_eq!(empty.bounds(), ([0.0; 3], [0.0; 3]));
}

#[test]
fn negative_scale_flips_winding_to_keep_signed_volume_positive() {
    let m = make_box(2.0, 4.0, 6.0).unwrap();
    assert!(m.signed_volume() > 0.0);

    // A single negative factor is a mirror: determinant is negative, so the
    // face winding must be reversed to keep outward normals and positive volume.
    for factors in [(-1.0, 1.0, 1.0), (1.0, -2.0, 3.0), (-1.0, -1.0, -1.0)] {
        let scaled = m.scaled(factors.0, factors.1, factors.2).unwrap();
        let expected = 48.0 * (factors.0 * factors.1 * factors.2).abs();
        assert!(close(scaled.volume(), expected));
        assert!(
            scaled.signed_volume() > 0.0,
            "factors {factors:?} left a negative signed volume"
        );
        assert!(scaled.is_watertight());
    }

    // Two negative factors preserve orientation and keep the original winding.
    let rotated = m.scaled(-1.0, -1.0, 1.0).unwrap();
    assert_eq!(rotated.faces, m.faces);
    assert!(close(rotated.volume(), 48.0));

    // Zero and sub-1e-12 factors are rejected rather than collapsing the mesh.
    for bad in [0.0, -0.0, 1e-13, -1e-13] {
        let err = m.scaled(bad, 1.0, 1.0).unwrap_err();
        assert!(err.contains("non-zero"), "got: {err}");
    }
    assert!(m.scaled(1.0, 0.0, 1.0).is_err());
    assert!(m.scaled(1.0, 1.0, -0.0).is_err());

    // Unit scale is the identity.
    let same = m.scaled(1.0, 1.0, 1.0).unwrap();
    assert_eq!(same, m);
}

#[test]
fn canonicalize_within_merges_at_the_tolerance_boundary_only() {
    let tol = 1e-6;

    // Exactly at the tolerance the points merge (the check is <= tol).
    let on_boundary = canonicalize_within(&[[0.0, 0.0, 0.0], [tol, 0.0, 0.0]], tol);
    assert_eq!(on_boundary[0], on_boundary[1]);

    // A hair's breadth beyond the tolerance they stay separate.
    let just_outside = canonicalize_within(&[[0.0, 0.0, 0.0], [tol * 1.0001, 0.0, 0.0]], tol);
    assert_ne!(just_outside[0], just_outside[1]);

    // Diagonal neighbours across a cell corner are still found within tol.
    let d = tol * 0.5;
    let diagonal = canonicalize_within(&[[0.0, 0.0, 0.0], [d, d, d]], tol);
    assert_eq!(diagonal[0], diagonal[1]);

    // A negative tolerance uses the default 1e-9 floor, like zero does.
    let neg = canonicalize_within(&[[1.0, 1.0, 1.0], [1.0 + 5e-10, 1.0, 1.0]], -5.0);
    assert_eq!(neg[0], neg[1]);
    let neg_far = canonicalize_within(&[[1.0, 1.0, 1.0], [1.0 + 5e-8, 1.0, 1.0]], -5.0);
    assert_ne!(neg_far[0], neg_far[1]);
}

/// Rebuild the box with one private vertex copy per triangle corner, nudged
/// apart by `spread` so the copies are geometrically close but not identical.
fn unwelded_box(spread: f64) -> Mesh {
    let m = make_box(2.0, 4.0, 6.0).unwrap();
    let mut vertices = Vec::new();
    let mut faces = Vec::new();
    for (fi, face) in m.faces.iter().enumerate() {
        let shift = if fi % 2 == 0 { spread } else { -spread };
        let base = vertices.len() as u32;
        for &vi in face {
            let v = m.vertices[vi as usize];
            vertices.push([v[0] + shift, v[1], v[2]]);
        }
        faces.push([base, base + 1, base + 2]);
    }
    Mesh::new(vertices, faces)
}

#[test]
fn watertight_tolerance_welds_close_copies_but_not_distant_ones() {
    let spread = 2e-7;
    let loose = unwelded_box(spread);
    assert_eq!(loose.vertices.len(), 36);
    assert_eq!(loose.faces.len(), 12);

    // Copies only 4e-7 apart at the widest: the default 2e-6 tolerance welds
    // them back into the 8 shared corners, so the solid is watertight.
    assert!(loose.is_watertight());
    assert!(loose.is_watertight_with_tol(2e-6));
    assert!((loose.volume() - 48.0).abs() < 1e-3);

    // A tolerance below the copy spread cannot weld the corners and every
    // triangle keeps private edges, so the mesh is reported as open.
    assert!(!loose.is_watertight_with_tol(1e-9));
    assert!(!loose.is_watertight_with_tol(spread * 1.5));

    // Tightening the tolerance just above the spread restores watertightness.
    assert!(loose.is_watertight_with_tol(spread * 2.1));

    // Negative tolerances fall back to the 1e-9 default instead of merging
    // everything or panicking.
    assert!(!loose.is_watertight_with_tol(-1.0));

    // A single loose triangle fan is never watertight, regardless of tolerance.
    assert!(!Mesh::new(loose.vertices.clone(), vec![loose.faces[0]]).is_watertight());
    assert!(!Mesh::new(vec![], vec![]).is_watertight_with_tol(1.0));
}
