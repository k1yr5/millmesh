use millmesh::io::{export_stl_binary, import_stl, import_stl_with_format, StlFormat};
use millmesh::primitives::make_box;
use millmesh::Mesh;

#[test]
fn ascii_stl_error_paths_report_specific_reasons() {
    // Truncated vertex record: "vertex" with fewer than three coordinates.
    let err = import_stl(b"solid x\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1").unwrap_err();
    assert!(err.contains("truncated 'vertex' record"), "got: {err}");

    // A coordinate that is not a number is rejected with the offending token.
    let err = import_stl(b"solid x\nvertex 0 0 zero\nendsolid x\n").unwrap_err();
    assert!(
        err.contains("invalid vertex coordinate 'zero'"),
        "got: {err}"
    );

    // A solid that ends without the closing marker must not be silently accepted.
    let err = import_stl(b"solid x\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\n").unwrap_err();
    assert!(err.contains("missing 'endsolid'"), "got: {err}");

    // The vertex count must be a whole number of triangles.
    let err = import_stl(b"solid x\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nvertex 1 1 0\nendsolid x\n")
        .unwrap_err();
    assert!(err.contains("not a multiple of 3"), "got: {err}");

    // Non-UTF-8 payload after the "solid" prefix is reported, not misparsed.
    let err = import_stl(b"solid x\n\xff\xfe\nendsolid x\n").unwrap_err();
    assert!(err.contains("not valid UTF-8"), "got: {err}");
}

#[test]
fn ascii_stl_keywords_are_case_insensitive() {
    let text = b"SOLID PART\n\
        FACET NORMAL 0 0 1\n\
          OUTER LOOP\n\
            VERTEX 0 0 0\n\
            VERTEX 1 0 0\n\
            VERTEX 0 1 0\n\
          ENDLOOP\n\
        ENDFACET\n\
        ENDSOLID PART\n";
    let (mesh, format) = import_stl_with_format(text).unwrap();
    assert_eq!(format, StlFormat::Ascii);
    assert_eq!(mesh.vertices.len(), 3);
    assert_eq!(mesh.faces.len(), 1);
    assert!((mesh.surface_area() - 0.5).abs() < 1e-9);
}

#[test]
fn ascii_stl_empty_solid_imports_as_empty_mesh() {
    let (mesh, format) = import_stl_with_format(b"solid empty\nendsolid empty\n").unwrap();
    assert_eq!(format, StlFormat::Ascii);
    assert!(mesh.vertices.is_empty());
    assert!(mesh.faces.is_empty());
}

#[test]
fn binary_stl_with_nan_vertex_is_rejected() {
    let mut bytes = export_stl_binary(&make_box(1.0, 1.0, 1.0).unwrap());
    // 80-byte header + 4-byte count + 12-byte normal, then the first vertex X.
    bytes[96..100].copy_from_slice(&f32::NAN.to_le_bytes());
    let err = import_stl(&bytes).unwrap_err();
    assert!(err.contains("non-finite vertex coordinate"), "got: {err}");
}

#[test]
fn ascii_stl_skips_zero_area_and_collapsed_facets() {
    // First facet is collinear (zero area), second has two corners closer than
    // the weld tolerance (so it collapses), third is a valid triangle.
    let text = b"solid mixed\n\
        facet normal 0 0 1\n\
          outer loop\n\
            vertex 0 0 0\n\
            vertex 1 0 0\n\
            vertex 2 0 0\n\
          endloop\n\
        endfacet\n\
        facet normal 0 0 1\n\
          outer loop\n\
            vertex 0 0 0\n\
            vertex 1e-9 0 0\n\
            vertex 0 1 0\n\
          endloop\n\
        endfacet\n\
        facet normal 0 0 1\n\
          outer loop\n\
            vertex 0 0 0\n\
            vertex 1 0 0\n\
            vertex 0 1 0\n\
          endloop\n\
        endfacet\n\
        endsolid mixed\n";
    let mesh = import_stl(text).unwrap();
    assert_eq!(mesh.faces.len(), 1);
    assert_eq!(mesh.vertices.len(), 3);
    assert!((mesh.surface_area() - 0.5).abs() < 1e-9);
    assert!(!mesh.is_watertight());
}

#[test]
fn empty_mesh_exports_valid_obj_header_counts() {
    let obj = millmesh::export_obj(&Mesh::new(vec![], vec![]));
    assert!(obj.contains("# vertices: 0"));
    assert!(obj.contains("# triangles: 0"));
    assert_eq!(obj.lines().filter(|l| l.starts_with("f ")).count(), 0);
}
