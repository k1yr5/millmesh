use millmesh::primitives::{
    make_box, make_cone, make_cylinder, make_extrude, make_prism, make_sphere, make_torus,
    make_wedge, polygon_area,
};

fn assert_finite_error(err: String, ctx: &str, field: &str) {
    assert!(
        err.contains(&format!("{ctx}(): {field} must be a positive finite number")),
        "unexpected error for {ctx}/{field}: {err}"
    );
}

#[test]
fn dimension_validation_rejects_zero_negative_and_non_finite_values() {
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_finite_error(make_box(bad, 1.0, 1.0).unwrap_err(), "box", "width");
        assert_finite_error(make_box(1.0, bad, 1.0).unwrap_err(), "box", "depth");
        assert_finite_error(make_box(1.0, 1.0, bad).unwrap_err(), "box", "height");

        assert_finite_error(make_cylinder(bad, 1.0, 8).unwrap_err(), "cylinder", "radius");
        assert_finite_error(make_cylinder(1.0, bad, 8).unwrap_err(), "cylinder", "height");

        assert_finite_error(make_cone(bad, 1.0, 8).unwrap_err(), "cone", "radius");
        assert_finite_error(make_cone(1.0, bad, 8).unwrap_err(), "cone", "height");

        assert_finite_error(make_wedge(bad, 1.0, 1.0).unwrap_err(), "wedge", "width");
        assert_finite_error(make_wedge(1.0, bad, 1.0).unwrap_err(), "wedge", "depth");
        assert_finite_error(make_wedge(1.0, 1.0, bad).unwrap_err(), "wedge", "height");

        assert_finite_error(make_sphere(bad, 8).unwrap_err(), "sphere", "radius");
        assert_finite_error(make_torus(bad, 1.0, 8, 8).unwrap_err(), "torus", "major radius");
        assert_finite_error(make_torus(4.0, bad, 8, 8).unwrap_err(), "torus", "minor radius");
        assert_finite_error(make_extrude(&[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]], bad).unwrap_err(), "extrude", "height");
    }
}

#[test]
fn segment_bounds_accept_three_and_4096_and_reject_outside() {
    let tri = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];

    let sphere = make_sphere(1.0, 3).unwrap();
    assert!(sphere.is_watertight());
    let cylinder = make_cylinder(1.0, 2.0, 4096).unwrap();
    assert_eq!(cylinder.faces.len(), 4 * 4096);
    assert!(cylinder.is_watertight());
    let cone = make_cone(1.0, 2.0, 4096).unwrap();
    assert!(cone.is_watertight());
    let torus = make_torus(4.0, 1.0, 3, 3).unwrap();
    assert!(torus.is_watertight());

    assert!(make_sphere(1.0, 2).unwrap_err().contains("between 3 and 4096"));
    assert!(make_cylinder(1.0, 1.0, 0).unwrap_err().contains("between 3 and 4096"));
    assert!(make_cone(1.0, 1.0, 4097).unwrap_err().contains("between 3 and 4096"));
    assert!(make_torus(4.0, 1.0, 4097, 3).unwrap_err().contains("between 3 and 4096"));
    assert!(make_torus(4.0, 1.0, 3, 2).unwrap_err().contains("between 3 and 4096"));

    // Boundary dimensions are accepted and a prism aliases extrude.
    let prism = make_prism(&tri, 1.0).unwrap();
    assert!(prism.is_watertight());
    assert!((prism.volume() - 0.5).abs() < 1e-12);
    assert!((polygon_area(&[]) - 0.0).abs() < 1e-12);
}

#[test]
fn torus_requires_minor_radius_strictly_smaller_than_major() {
    let err = make_torus(5.0, 5.0, 8, 8).unwrap_err();
    assert!(err.contains("minor radius must be smaller than major radius"), "got: {err}");
    assert!(make_torus(5.0, 6.0, 8, 8).is_err());
    assert!(make_torus(5.0, 4.999, 8, 8).is_ok());
}

#[test]
fn polygon_points_must_be_finite_before_triangulation() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let err = make_extrude(&[[0.0, 0.0], [bad, 0.0], [0.0, 1.0]], 1.0).unwrap_err();
        assert!(err.contains("polygon points must be finite"), "got: {err}");
        let err = make_prism(&[[0.0, 0.0], [1.0, 0.0], [0.0, bad]], 1.0).unwrap_err();
        assert!(err.contains("polygon points must be finite"), "got: {err}");
    }
}
