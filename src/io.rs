//! Mesh file I/O: binary STL, ASCII STL and Wavefront OBJ export; binary and
//! ASCII STL import.

use crate::mesh::{canonicalize_within, quantize, Mesh, Vec3};
use std::collections::HashMap;
use std::fmt::Write as _;

/// Weld tolerance when indexing an imported triangle soup.
const IMPORT_WELD_TOL: f64 = 1e-6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StlFormat {
    Binary,
    Ascii,
}

impl StlFormat {
    pub fn name(&self) -> &'static str {
        match self {
            StlFormat::Binary => "stl-binary",
            StlFormat::Ascii => "stl-ascii",
        }
    }
}

fn face_normal(mesh: &Mesh, fi: usize) -> Vec3 {
    match mesh.faces.get(fi).and_then(|f| mesh.face_cross(*f)) {
        Some(n) => {
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            if len > 0.0 {
                [n[0] / len, n[1] / len, n[2] / len]
            } else {
                [0.0, 0.0, 0.0]
            }
        }
        None => [0.0, 0.0, 0.0],
    }
}

/// Binary STL: 80-byte header, little-endian u32 triangle count, then 50 bytes
/// per triangle (normal, three vertices, 16-bit attribute byte count).
pub fn export_stl_binary(mesh: &Mesh) -> Vec<u8> {
    let count = mesh.faces.len();
    let mut out = Vec::with_capacity(84 + 50 * count);
    let mut header = [0u8; 80];
    let text = b"millmesh binary STL - units: model units (mm by convention)";
    // The header intentionally does not begin with "solid" (some readers sniff
    // the first five bytes to distinguish ASCII STL).
    header[..text.len()].copy_from_slice(text);
    out.extend_from_slice(&header);
    out.extend_from_slice(&(count as u32).to_le_bytes());
    for fi in 0..count {
        let n = face_normal(mesh, fi);
        out.extend_from_slice(&(n[0] as f32).to_le_bytes());
        out.extend_from_slice(&(n[1] as f32).to_le_bytes());
        out.extend_from_slice(&(n[2] as f32).to_le_bytes());
        for &vi in &mesh.faces[fi] {
            let v = mesh.vertices.get(vi as usize).copied().unwrap_or([0.0; 3]);
            for c in v {
                out.extend_from_slice(&(c as f32).to_le_bytes());
            }
        }
        out.extend_from_slice(&0u16.to_le_bytes());
    }
    out
}

/// ASCII STL with computed facet normals and scientific-notation coordinates.
pub fn export_stl_ascii(mesh: &Mesh) -> String {
    let mut s = String::with_capacity(64 + mesh.faces.len() * 180);
    s.push_str("solid millmesh\n");
    for (fi, face) in mesh.faces.iter().enumerate() {
        let n = face_normal(mesh, fi);
        let _ = writeln!(s, "  facet normal {:.6e} {:.6e} {:.6e}", n[0], n[1], n[2]);
        s.push_str("    outer loop\n");
        for &vi in face {
            let v = mesh.vertices.get(vi as usize).copied().unwrap_or([0.0; 3]);
            let _ = writeln!(s, "      vertex {:.6e} {:.6e} {:.6e}", v[0], v[1], v[2]);
        }
        s.push_str("    endloop\n");
        s.push_str("  endfacet\n");
    }
    s.push_str("endsolid millmesh\n");
    s
}

/// Wavefront OBJ with flat per-face normals: `f v//vn v//vn v//vn`.
pub fn export_obj(mesh: &Mesh) -> String {
    let mut s = String::with_capacity(64 + mesh.vertices.len() * 32 + mesh.faces.len() * 40);
    s.push_str("# millmesh OBJ export\n");
    let _ = writeln!(s, "# vertices: {}", mesh.vertices.len());
    let _ = writeln!(s, "# triangles: {}", mesh.faces.len());
    s.push_str("o millmesh\n");
    for v in &mesh.vertices {
        let _ = writeln!(s, "v {:.9} {:.9} {:.9}", v[0], v[1], v[2]);
    }
    for fi in 0..mesh.faces.len() {
        let n = face_normal(mesh, fi);
        let _ = writeln!(s, "vn {:.9} {:.9} {:.9}", n[0], n[1], n[2]);
    }
    for (fi, face) in mesh.faces.iter().enumerate() {
        let nidx = fi + 1;
        let _ = writeln!(
            s,
            "f {}//{} {}//{} {}//{}",
            face[0] as usize + 1,
            nidx,
            face[1] as usize + 1,
            nidx,
            face[2] as usize + 1,
            nidx
        );
    }
    s
}

struct MeshBuilder {
    vertices: Vec<Vec3>,
    faces: Vec<[u32; 3]>,
    lookup: HashMap<(i64, i64, i64), u32>,
}

impl MeshBuilder {
    fn new(vertex_capacity: usize, face_capacity: usize) -> Self {
        MeshBuilder {
            vertices: Vec::with_capacity(vertex_capacity),
            faces: Vec::with_capacity(face_capacity),
            lookup: HashMap::new(),
        }
    }

    fn intern(&mut self, p: Vec3) -> u32 {
        let key = quantize(p, IMPORT_WELD_TOL);
        if let Some(&id) = self.lookup.get(&key) {
            return id;
        }
        let id = self.vertices.len() as u32;
        self.vertices.push(p);
        self.lookup.insert(key, id);
        id
    }

    fn add_triangle(&mut self, a: Vec3, b: Vec3, c: Vec3) -> Result<(), String> {
        for p in [a, b, c] {
            if !p.iter().all(|v| v.is_finite()) {
                return Err("STL contains a non-finite vertex coordinate".into());
            }
        }
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cr = [
            ab[1] * ac[2] - ab[2] * ac[1],
            ab[2] * ac[0] - ab[0] * ac[2],
            ab[0] * ac[1] - ab[1] * ac[0],
        ];
        if cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2] <= 1e-24 {
            // Skip zero-area facets rather than poisoning the indexed mesh.
            return Ok(());
        }
        let ia = self.intern(a);
        let ib = self.intern(b);
        let ic = self.intern(c);
        if ia == ib || ib == ic || ia == ic {
            return Ok(());
        }
        self.faces.push([ia, ib, ic]);
        Ok(())
    }

    fn finish(self) -> Mesh {
        // `intern` dedupes on the quantization grid, which misses copies of a
        // vertex that straddle a cell boundary. Canonicalize with neighbour
        // lookup so every pair within IMPORT_WELD_TOL shares one vertex, and
        // drop faces that collapse when its corners merge.
        let canonical = canonicalize_within(&self.vertices, IMPORT_WELD_TOL);
        // canonicalize_within renumbers representatives in order of first
        // appearance; recover the coordinate each representative stands for.
        let mut rep_coords: Vec<Vec3> = Vec::new();
        for (index, &representative) in canonical.iter().enumerate() {
            if representative as usize == rep_coords.len() {
                rep_coords.push(self.vertices[index]);
            }
        }
        let mut remap: Vec<Option<u32>> = vec![None; rep_coords.len()];
        let mut vertices: Vec<Vec3> = Vec::new();
        let mut faces: Vec<[u32; 3]> = Vec::with_capacity(self.faces.len());
        for face in &self.faces {
            let mut mapped = [0u32; 3];
            for (slot, &index) in face.iter().enumerate() {
                let representative = canonical[index as usize] as usize;
                let new_index = match remap[representative] {
                    Some(id) => id,
                    None => {
                        let id = vertices.len() as u32;
                        vertices.push(rep_coords[representative]);
                        remap[representative] = Some(id);
                        id
                    }
                };
                mapped[slot] = new_index;
            }
            if mapped[0] != mapped[1] && mapped[1] != mapped[2] && mapped[0] != mapped[2] {
                faces.push(mapped);
            }
        }
        Mesh::new(vertices, faces)
    }
}

fn parse_binary_stl(data: &[u8], count: usize) -> Result<Mesh, String> {
    let mut builder = MeshBuilder::new(count / 2 + 3, count);
    let f32_at = |off: usize| -> f64 {
        f32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]]) as f64
    };
    for i in 0..count {
        let base = 84 + i * 50;
        // Bytes base..base+12 hold the facet normal; it is ignored because it
        // is recomputed from the vertices (some exporters write zero normals).
        let mut p = [[0.0f64; 3]; 3];
        for (k, slot) in p.iter_mut().enumerate() {
            let off = base + 12 + k * 12;
            *slot = [f32_at(off), f32_at(off + 4), f32_at(off + 8)];
        }
        builder.add_triangle(p[0], p[1], p[2])?;
    }
    Ok(builder.finish())
}

fn parse_ascii_stl(text: &str) -> Result<Mesh, String> {
    let mut header = text.split_whitespace();
    let Some(first) = header.next() else {
        return Err("empty STL input".into());
    };
    if !first.eq_ignore_ascii_case("solid") {
        return Err("ASCII STL must start with 'solid'".into());
    }
    // The rest of the `solid` line is the solid's name, not geometry. It may
    // contain words like "vertex" or "endsolid", so skip the whole header
    // line before scanning the token stream for facet records.
    let body_start = text
        .find(|c| c == '\n' || c == '\r')
        .map(|i| i + 1)
        .unwrap_or(text.len());
    let mut tokens = text[body_start..].split_whitespace();
    let mut coords: Vec<Vec3> = Vec::new();
    let mut saw_end = false;
    while let Some(tok) = tokens.next() {
        if tok.eq_ignore_ascii_case("vertex") {
            let mut p = [0.0f64; 3];
            for slot in &mut p {
                let Some(nt) = tokens.next() else {
                    return Err("ASCII STL: truncated 'vertex' record".into());
                };
                *slot = nt
                    .parse::<f64>()
                    .map_err(|_| format!("ASCII STL: invalid vertex coordinate '{nt}'"))?;
            }
            coords.push(p);
        } else if tok.eq_ignore_ascii_case("endsolid") {
            saw_end = true;
            // The solid ends here; any tokens after `endsolid` are not part of
            // its geometry (and must not be counted as extra vertex records).
            break;
        }
    }
    if !saw_end {
        return Err("ASCII STL: missing 'endsolid'".into());
    }
    if coords.len() % 3 != 0 {
        return Err(format!(
            "ASCII STL: vertex count {} is not a multiple of 3",
            coords.len()
        ));
    }
    let count = coords.len() / 3;
    let mut builder = MeshBuilder::new(count / 2 + 3, count);
    for t in coords.chunks_exact(3) {
        builder.add_triangle(t[0], t[1], t[2])?;
    }
    Ok(builder.finish())
}

/// Import binary or ASCII STL, auto-detected from the data. The indexed result
/// welds duplicate vertices on a 1e-6 grid and recomputes normals on demand.
/// ASCII STL may start with a UTF-8 byte-order mark, which Windows editors and
/// PowerShell 5.1 `-Encoding UTF8` add to text files.
pub fn import_stl_with_format(data: &[u8]) -> Result<(Mesh, StlFormat), String> {
    if data.is_empty() {
        return Err("empty STL input".into());
    }
    if data.len() >= 84 {
        let count = u32::from_le_bytes([data[80], data[81], data[82], data[83]]) as usize;
        let expected = 84usize.checked_add(count.checked_mul(50).ok_or("STL size overflow")?);
        if expected == Some(data.len()) {
            return parse_binary_stl(data, count).map(|m| (m, StlFormat::Binary));
        }
    }
    // Only ASCII STL can carry a BOM: a binary STL matches 84 + 50*n exactly
    // and was already handled above, so its 80-byte header is never shifted.
    let after_bom = data.strip_prefix(&[0xEF, 0xBB, 0xBF][..]).unwrap_or(data);
    let trimmed = after_bom
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .map(|i| &after_bom[i..])
        .unwrap_or(&[]);
    if trimmed.len() >= 5 && trimmed[..5].eq_ignore_ascii_case(b"solid") {
        if let Ok(text) = std::str::from_utf8(trimmed) {
            return parse_ascii_stl(text).map(|m| (m, StlFormat::Ascii));
        }
        return Err("ASCII STL is not valid UTF-8".into());
    }
    Err(format!(
        "unrecognized STL: {} bytes is neither a valid binary STL (84 + 50*n) nor an ASCII STL",
        data.len()
    ))
}

pub fn import_stl(data: &[u8]) -> Result<Mesh, String> {
    import_stl_with_format(data).map(|(m, _)| m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::{make_box, make_sphere};

    #[test]
    fn binary_stl_roundtrip_box() {
        let mesh = make_box(10.0, 20.0, 30.0).unwrap();
        let bytes = export_stl_binary(&mesh);
        assert_eq!(bytes.len(), 84 + 50 * 12);
        assert_eq!(
            u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]),
            12
        );
        assert!(!bytes.starts_with(b"solid"));
        let (back, fmt) = import_stl_with_format(&bytes).unwrap();
        assert_eq!(fmt, StlFormat::Binary);
        assert_eq!(back.faces.len(), 12);
        assert_eq!(back.vertices.len(), 8);
        assert!(back.is_watertight());
        assert!((back.volume() - 6000.0).abs() < 1e-3);
        assert!((back.surface_area() - 2200.0).abs() < 1e-3);
        assert!(back.signed_volume() > 0.0);
    }

    #[test]
    fn binary_stl_roundtrip_sphere_and_empty() {
        let mesh = make_sphere(10.0, 32).unwrap();
        let bytes = export_stl_binary(&mesh);
        let back = import_stl(&bytes).unwrap();
        assert_eq!(back.faces.len(), mesh.faces.len());
        assert_eq!(back.vertices.len(), mesh.vertices.len());
        assert!(back.is_watertight());
        assert!((back.volume() - mesh.volume()).abs() < 1e-2);
        let empty = Mesh::new(vec![], vec![]);
        let eb = export_stl_binary(&empty);
        assert_eq!(eb.len(), 84);
        let eback = import_stl(&eb).unwrap();
        assert!(eback.faces.is_empty());
    }

    #[test]
    fn ascii_stl_roundtrip() {
        let mesh = make_box(3.0, 4.0, 5.0).unwrap();
        let text = export_stl_ascii(&mesh);
        assert!(text.starts_with("solid millmesh\n"));
        assert!(text.trim_end().ends_with("endsolid millmesh"));
        assert_eq!(text.matches("facet normal").count(), 12);
        assert_eq!(text.matches("vertex ").count(), 36);
        let (back, fmt) = import_stl_with_format(text.as_bytes()).unwrap();
        assert_eq!(fmt, StlFormat::Ascii);
        assert!(back.is_watertight());
        assert_eq!(back.vertices.len(), 8);
        assert_eq!(back.faces.len(), 12);
        assert!((back.volume() - 60.0).abs() < 1e-3);
    }

    #[test]
    fn ascii_stl_with_utf8_bom_imports() {
        // PowerShell 5.1 and Notepad save text with a UTF-8 BOM. The importer
        // must look past it when sniffing for "solid".
        let mesh = make_box(3.0, 4.0, 5.0).unwrap();
        let text = export_stl_ascii(&mesh);
        let mut with_bom = vec![0xEF, 0xBB, 0xBF];
        with_bom.extend_from_slice(text.as_bytes());
        let (back, fmt) = import_stl_with_format(&with_bom).unwrap();
        assert_eq!(fmt, StlFormat::Ascii);
        assert!(back.is_watertight());
        assert_eq!(back.vertices.len(), 8);
        assert_eq!(back.faces.len(), 12);
        assert!((back.volume() - 60.0).abs() < 1e-3);

        // A binary STL keeps its exact 84 + 50*n layout; even if its free-form
        // header happens to start with those three bytes it is still binary.
        let mut binary = export_stl_binary(&mesh);
        binary[..3].copy_from_slice(&[0xEF, 0xBB, 0xBF]);
        let (back, fmt) = import_stl_with_format(&binary).unwrap();
        assert_eq!(fmt, StlFormat::Binary);
        assert_eq!(back.faces.len(), 12);
        assert!(back.is_watertight());
    }

    #[test]
    fn ascii_stl_welds_vertices_across_grid_boundary() {
        // Copies of the same corner that differ by 2e-7 land in different
        // 1e-6 quantization cells (0.4 rounds down, 0.6 rounds up). The
        // importer must still weld them into one watertight cube.
        let mesh = make_box(1.0, 1.0, 1.0).unwrap();
        let normals = mesh.face_normals();
        let mut text = String::from("solid boundary\n");
        for (fi, face) in mesh.faces.iter().enumerate() {
            let n = normals[fi];
            text.push_str(&format!(
                "facet normal {} {} {}\n  outer loop\n",
                n[0], n[1], n[2]
            ));
            let offset = if fi % 2 == 0 { 4e-7 } else { 6e-7 };
            for &vi in face {
                let v = mesh.vertices[vi as usize];
                text.push_str(&format!(
                    "    vertex {:.9} {:.9} {:.9}\n",
                    v[0] + offset,
                    v[1] + offset,
                    v[2] + offset
                ));
            }
            text.push_str("  endloop\nendfacet\n");
        }
        text.push_str("endsolid boundary\n");

        let back = import_stl(text.as_bytes()).unwrap();
        assert_eq!(back.vertices.len(), 8);
        assert_eq!(back.faces.len(), 12);
        assert!(back.is_watertight());
        assert!((back.volume() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn obj_export_structure() {
        let mesh = make_box(2.0, 2.0, 2.0).unwrap();
        let obj = export_obj(&mesh);
        let v_lines = obj.lines().filter(|l| l.starts_with("v ")).count();
        let vn_lines = obj.lines().filter(|l| l.starts_with("vn ")).count();
        let f_lines: Vec<&str> = obj.lines().filter(|l| l.starts_with("f ")).collect();
        assert_eq!(v_lines, 8);
        assert_eq!(vn_lines, 12);
        assert_eq!(f_lines.len(), 12);
        for line in &f_lines {
            assert_eq!(line.matches("//").count(), 3);
            let parts: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(parts.len(), 4);
        }
        assert!(obj.contains("o millmesh"));
    }

    #[test]
    fn ascii_stl_ignores_vertices_after_endsolid() {
        let mesh = make_box(3.0, 4.0, 5.0).unwrap();
        let mut text = export_stl_ascii(&mesh);
        // A complete stray triangle appended after the closing marker must not
        // be imported as part of the solid.
        text.push_str("vertex 100 100 100\nvertex 101 100 100\nvertex 100 101 100\n");
        let back = import_stl(text.as_bytes()).unwrap();
        assert_eq!(back.vertices.len(), 8);
        assert_eq!(back.faces.len(), 12);
        assert!(back.is_watertight());
        assert!((back.volume() - 60.0).abs() < 1e-3);
    }

    #[test]
    fn invalid_inputs_error() {
        assert!(import_stl(&[]).is_err());
        assert!(import_stl(b"not an stl").is_err());
        let mut bytes = export_stl_binary(&make_box(1.0, 1.0, 1.0).unwrap());
        bytes.pop();
        assert!(import_stl(&bytes).is_err());
        assert!(import_stl(b"solid x\nvertex 0 0 0\nendsolid x\n").is_err());
        assert!(import_stl(b"solid x\n").is_err());
    }

    #[test]
    fn binary_stl_with_solid_header_is_not_misread_as_ascii() {
        // Some exporters write ASCII-looking text into the 80-byte binary
        // header. Detection must check the exact byte count (84 + 50*n) first
        // so such a file is still routed to the binary parser.
        let mesh = make_box(10.0, 20.0, 30.0).unwrap();
        let mut bytes = export_stl_binary(&mesh);
        bytes[..22].copy_from_slice(b"solid exported by cad\n");
        let (back, format) = import_stl_with_format(&bytes).unwrap();
        assert_eq!(format, StlFormat::Binary);
        assert_eq!(back.vertices.len(), 8);
        assert_eq!(back.faces.len(), 12);
        assert!((back.volume() - 6000.0).abs() < 1e-3);
    }

    #[test]
    fn ascii_stl_with_leading_whitespace_imports() {
        // Detection trims ASCII whitespace before looking for the "solid"
        // keyword, so a text file with a blank line or indentation up front
        // must still import.
        let mesh = make_box(3.0, 4.0, 5.0).unwrap();
        let mut text = String::from("\r\n  \t\n");
        text.push_str(&export_stl_ascii(&mesh));
        let (back, format) = import_stl_with_format(text.as_bytes()).unwrap();
        assert_eq!(format, StlFormat::Ascii);
        assert_eq!(back.vertices.len(), 8);
        assert_eq!(back.faces.len(), 12);
        assert!(back.is_watertight());
        assert!((back.volume() - 60.0).abs() < 1e-3);
    }

    #[test]
    fn ascii_stl_solid_name_with_keywords_imports() {
        // The name after `solid` is free text; words such as "vertex" or
        // "endsolid" there must not be parsed as geometry keywords.
        let mesh = make_box(3.0, 4.0, 5.0).unwrap();
        let text = export_stl_ascii(&mesh);
        for name in ["vertex", "endsolid"] {
            let renamed = text
                .replacen("solid millmesh", &format!("solid {name}"), 1)
                .replacen("endsolid millmesh", &format!("endsolid {name}"), 1);
            let (back, format) = import_stl_with_format(renamed.as_bytes()).unwrap();
            assert_eq!(format, StlFormat::Ascii);
            assert_eq!(back.vertices.len(), 8);
            assert_eq!(back.faces.len(), 12);
            assert!(back.is_watertight());
            assert!((back.volume() - 60.0).abs() < 1e-3);
        }
    }
}
