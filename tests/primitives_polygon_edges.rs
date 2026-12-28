use millmesh::primitives::{make_extrude, make_revolve};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}

#[test]
fn extrude_cleans_duplicate_and_closing_polygon_points() {
    // Repeated adjacent corners and an explicit closing point are common when
    // polygons come from external drawing tools; they must not create extra
    // vertices, zero-area side walls or open seams.
    let polygon = [
        [0.0, 0.0],
        [0.0, 0.0],
        [4.0, 0.0],
        [4.0, 0.0],
        [4.0, 3.0],
        [0.0, 3.0],
        [0.0, 0.0],
    ];
    let mesh = make_extrude(&polygon, 2.0).unwrap();
    assert_eq!(mesh.vertices.len(), 8);
    assert_eq!(mesh.faces.len(), 12);
    assert!(mesh.is_watertight());
    assert!(mesh.signed_volume() > 0.0);
    assert!(close(mesh.volume(), 24.0));
    assert!(close(mesh.surface_area(), 52.0));
}

#[test]
fn clockwise_revolve_profile_is_normalised() {
    // The revolve profile is documented as a closed 2D shape; winding order
    // must not leak into face orientation or the sign of the volume.
    let clockwise = [[0.0, 0.0], [0.0, 3.0], [2.0, 3.0], [2.0, 0.0]];
    let counter_clockwise = [[0.0, 0.0], [2.0, 0.0], [2.0, 3.0], [0.0, 3.0]];
    let cw = make_revolve(&clockwise, 24).unwrap();
    let ccw = make_revolve(&counter_clockwise, 24).unwrap();

    assert!(cw.is_watertight());
    assert!(cw.signed_volume() > 0.0);
    assert!(close(cw.volume(), ccw.volume()));
    assert!(close(cw.surface_area(), ccw.surface_area()));
}

#[test]
fn revolve_clamps_tiny_negative_radius_but_rejects_clear_negatives() {
    // A radius just below zero by floating-point noise is clamped onto the
    // axis; a genuinely negative radius remains an error.
    let noisy = [[-5e-10, 0.0], [2.0, 0.0], [2.0, 3.0], [-5e-10, 3.0]];
    let mesh = make_revolve(&noisy, 24).unwrap();
    let clean = make_revolve(&[[0.0, 0.0], [2.0, 0.0], [2.0, 3.0], [0.0, 3.0]], 24).unwrap();
    assert!(mesh.is_watertight());
    assert!(mesh.signed_volume() > 0.0);
    assert!(close(mesh.volume(), clean.volume()));
    assert!(close(mesh.surface_area(), clean.surface_area()));

    let err = make_revolve(&[[-1e-8, 0.0], [2.0, 0.0], [2.0, 3.0], [0.0, 3.0]], 24).unwrap_err();
    assert!(err.contains("radius must be non-negative"), "got: {err}");
}
