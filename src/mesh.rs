//! Indexed triangle mesh, transforms and geometric measurements.

use crate::json::Json;
use std::collections::HashMap;

pub type Vec3 = [f64; 3];

/// An indexed triangle mesh. Faces are counter-clockwise when viewed from
/// outside the solid (right-hand rule), so closed solids have positive signed
/// volume. Normals are computed on demand from the geometry: no cached normal
/// data can go stale after a transform or CSG operation.
#[derive(Clone, Debug, PartialEq)]
pub struct Mesh {
    pub vertices: Vec<Vec3>,
    pub faces: Vec<[u32; 3]>,
}

/// Measurements for a mesh. All lengths are in model units (millimetres by
/// convention); volume is cubic model units and area is square model units.
#[derive(Clone, Debug, PartialEq)]
pub struct Metrics {
    pub volume: f64,
    pub surface_area: f64,
    pub triangles: usize,
    pub vertices: usize,
    pub watertight: bool,
    pub bbox_min: Vec3,
    pub bbox_max: Vec3,
}

impl Metrics {
    pub fn to_json(&self) -> Json {
        let size = [
            self.bbox_max[0] - self.bbox_min[0],
            self.bbox_max[1] - self.bbox_min[1],
            self.bbox_max[2] - self.bbox_min[2],
        ];
        Json::obj(vec![
            ("volume", Json::Num(self.volume)),
            ("surface_area", Json::Num(self.surface_area)),
            ("triangles", Json::Num(self.triangles as f64)),
            ("vertices", Json::Num(self.vertices as f64)),
            ("watertight", Json::Bool(self.watertight)),
            (
                "bounding_box",
                Json::obj(vec![
                    (
                        "min",
                        Json::arr(self.bbox_min.iter().map(|v| Json::Num(*v)).collect()),
                    ),
                    (
                        "max",
                        Json::arr(self.bbox_max.iter().map(|v| Json::Num(*v)).collect()),
                    ),
                    (
                        "size",
                        Json::arr(size.iter().map(|v| Json::Num(*v)).collect()),
                    ),
                ]),
            ),
        ])
    }
}

#[inline]
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn length(a: Vec3) -> f64 {
    dot(a, a).sqrt()
}

#[inline]
fn normalize(a: Vec3) -> Vec3 {
    let len = length(a);
    if len > 0.0 {
        [a[0] / len, a[1] / len, a[2] / len]
    } else {
        [0.0, 0.0, 0.0]
    }
}

/// Quantize a point to an integer grid. Used as a spatial hash key for
/// tolerant vertex welding and edge matching.
pub fn quantize(p: Vec3, tol: f64) -> (i64, i64, i64) {
    (
        (p[0] / tol).round() as i64,
        (p[1] / tol).round() as i64,
        (p[2] / tol).round() as i64,
    )
}

/// Canonicalize points onto representative indices, merging any two points
/// within Euclidean distance `tol`. A spatial hash with 27-neighbour lookup is
/// used instead of plain grid-cell equality so that points which straddle a
/// cell boundary (e.g. 4.0390625 and 4.039062499999999) still merge reliably.
pub fn canonicalize_within(points: &[Vec3], tol: f64) -> Vec<u32> {
    let tol = if tol > 0.0 { tol } else { 1e-9 };
    let tol2 = tol * tol;
    let mut reps: Vec<Vec3> = Vec::new();
    let mut ids: Vec<u32> = Vec::with_capacity(points.len());
    let mut cells: HashMap<(i64, i64, i64), Vec<u32>> = HashMap::new();
    for &p in points {
        let base = quantize(p, tol);
        let mut found: Option<u32> = None;
        'search: for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let key = (base.0 + dx, base.1 + dy, base.2 + dz);
                    if let Some(bucket) = cells.get(&key) {
                        for &id in bucket {
                            let q = reps[id as usize];
                            let d = [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
                            if dot(d, d) <= tol2 {
                                found = Some(id);
                                break 'search;
                            }
                        }
                    }
                }
            }
        }
        let id = match found {
            Some(id) => id,
            None => {
                let id = reps.len() as u32;
                reps.push(p);
                cells.entry(base).or_default().push(id);
                id
            }
        };
        ids.push(id);
    }
    ids
}

impl Mesh {
    pub fn new(vertices: Vec<Vec3>, faces: Vec<[u32; 3]>) -> Self {
        Mesh { vertices, faces }
    }

    pub fn is_empty(&self) -> bool {
        self.faces.is_empty()
    }

    /// Raw (unnormalized) face normal: cross(v1-v0, v2-v0). Its length is
    /// twice the triangle area. A zero vector means a degenerate triangle.
    pub fn face_cross(&self, face: [u32; 3]) -> Option<Vec3> {
        let a = *self.vertices.get(face[0] as usize)?;
        let b = *self.vertices.get(face[1] as usize)?;
        let c = *self.vertices.get(face[2] as usize)?;
        Some(cross(sub(b, a), sub(c, a)))
    }

    /// Unit normal per triangle, or [0,0,0] for a degenerate face.
    pub fn face_normals(&self) -> Vec<Vec3> {
        self.faces
            .iter()
            .map(|f| self.face_cross(*f).map(normalize).unwrap_or([0.0; 3]))
            .collect()
    }

    /// Area-weighted smooth vertex normals. Hard edges are not split in the
    /// indexed representation; flat shading is available via `face_normals`.
    pub fn vertex_normals(&self) -> Vec<Vec3> {
        let mut acc = vec![[0.0; 3]; self.vertices.len()];
        for f in &self.faces {
            let [a, b, c] = *f;
            if let Some(n) = self.face_cross(*f) {
                if let Some(v) = acc.get_mut(a as usize) {
                    *v = add(*v, n);
                }
                if let Some(v) = acc.get_mut(b as usize) {
                    *v = add(*v, n);
                }
                if let Some(v) = acc.get_mut(c as usize) {
                    *v = add(*v, n);
                }
            }
        }
        acc.into_iter().map(normalize).collect()
    }

    /// Signed volume via the divergence theorem: sum of signed tetrahedron
    /// volumes, dot(v0, cross(v1, v2)) / 6. Positive for outward-facing CCW.
    pub fn signed_volume(&self) -> f64 {
        let mut total = 0.0;
        for f in &self.faces {
            let (Some(a), Some(b), Some(c)) = (
                self.vertices.get(f[0] as usize),
                self.vertices.get(f[1] as usize),
                self.vertices.get(f[2] as usize),
            ) else {
                continue;
            };
            total += dot(*a, cross(*b, *c));
        }
        total / 6.0
    }

    /// Absolute enclosed volume.
    pub fn volume(&self) -> f64 {
        self.signed_volume().abs()
    }

    pub fn surface_area(&self) -> f64 {
        self.faces
            .iter()
            .filter_map(|f| self.face_cross(*f))
            .map(|n| length(n) * 0.5)
            .sum()
    }

    /// Axis-aligned bounding box as (min, max). An empty mesh returns zeros.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        if self.vertices.is_empty() {
            return ([0.0; 3], [0.0; 3]);
        }
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for v in &self.vertices {
            for k in 0..3 {
                if v[k] < min[k] {
                    min[k] = v[k];
                }
                if v[k] > max[k] {
                    max[k] = v[k];
                }
            }
        }
        (min, max)
    }

    /// Watertight manifold check. Vertices are welded on a tolerance grid
    /// (`tol`); every directed triangle edge must occur exactly once and have
    /// exactly one opposite edge. Degenerate triangles are rejected.
    pub fn is_watertight_with_tol(&self, tol: f64) -> bool {
        if self.vertices.is_empty() || self.faces.len() < 4 {
            return false;
        }
        let keys = canonicalize_within(&self.vertices, tol);
        let mut directed: HashMap<(u32, u32), u32> = HashMap::new();
        let mut valid = 0usize;
        for f in &self.faces {
            let (Some(&ka), Some(&kb), Some(&kc)) = (
                keys.get(f[0] as usize),
                keys.get(f[1] as usize),
                keys.get(f[2] as usize),
            ) else {
                return false;
            };
            let Some(cross) = self.face_cross(*f) else {
                return false;
            };
            if length(cross) < 1e-15 {
                return false;
            }
            if ka == kb || kb == kc || kc == ka {
                return false;
            }
            *directed.entry((ka, kb)).or_insert(0) += 1;
            *directed.entry((kb, kc)).or_insert(0) += 1;
            *directed.entry((kc, ka)).or_insert(0) += 1;
            valid += 1;
        }
        if valid != self.faces.len() {
            return false;
        }
        directed
            .iter()
            .all(|(&(a, b), &count)| count == 1 && directed.get(&(b, a)) == Some(&1))
    }

    /// Watertight check with the default 2e-6 welding tolerance (matching the
    /// CSG vertex-welding tolerance so valid CSG output is not over-merged).
    pub fn is_watertight(&self) -> bool {
        self.is_watertight_with_tol(2e-6)
    }

    pub fn metrics(&self) -> Metrics {
        let (min, max) = self.bounds();
        Metrics {
            volume: self.volume(),
            surface_area: self.surface_area(),
            triangles: self.faces.len(),
            vertices: self.vertices.len(),
            watertight: self.is_watertight(),
            bbox_min: min,
            bbox_max: max,
        }
    }

    /// Reverse every triangle's winding, keeping vertex positions.
    pub fn reversed(&self) -> Mesh {
        Mesh {
            vertices: self.vertices.clone(),
            faces: self.faces.iter().map(|f| [f[0], f[2], f[1]]).collect(),
        }
    }

    pub fn translated(&self, tx: f64, ty: f64, tz: f64) -> Mesh {
        Mesh {
            vertices: self
                .vertices
                .iter()
                .map(|v| [v[0] + tx, v[1] + ty, v[2] + tz])
                .collect(),
            faces: self.faces.clone(),
        }
    }

    /// Rotate about X, then Y, then Z (fixed world axes), angles in degrees.
    pub fn rotated(&self, rx: f64, ry: f64, rz: f64) -> Mesh {
        let (sx, cx) = rx.to_radians().sin_cos();
        let (sy, cy) = ry.to_radians().sin_cos();
        let (sz, cz) = rz.to_radians().sin_cos();
        let vertices = self
            .vertices
            .iter()
            .map(|&[x, y, z]| {
                // R = Rz * Ry * Rx
                let x1 = x;
                let y1 = cx * y - sx * z;
                let z1 = sx * y + cx * z;
                let x2 = cy * x1 + sy * z1;
                let y2 = y1;
                let z2 = -sy * x1 + cy * z1;
                [cz * x2 - sz * y2, sz * x2 + cz * y2, z2]
            })
            .collect();
        Mesh {
            vertices,
            faces: self.faces.clone(),
        }
    }

    /// Scale about the origin. Negative factors are allowed; a mirror
    /// (negative determinant) reverses winding so normals stay outward.
    pub fn scaled(&self, sx: f64, sy: f64, sz: f64) -> Result<Mesh, String> {
        if !sx.is_finite() || !sy.is_finite() || !sz.is_finite() {
            return Err("scale factors must be finite".into());
        }
        if sx.abs() < 1e-12 || sy.abs() < 1e-12 || sz.abs() < 1e-12 {
            return Err("scale factors must be non-zero".into());
        }
        let vertices = self
            .vertices
            .iter()
            .map(|v| [v[0] * sx, v[1] * sy, v[2] * sz])
            .collect();
        let faces = if sx * sy * sz < 0.0 {
            self.faces.iter().map(|f| [f[0], f[2], f[1]]).collect()
        } else {
            self.faces.clone()
        };
        Ok(Mesh { vertices, faces })
    }

    /// Mirror across the plane through the origin with the given normal.
    /// Winding is reversed because reflection has determinant -1.
    pub fn mirrored(&self, normal: Vec3) -> Result<Mesh, String> {
        if !normal.iter().all(|v| v.is_finite()) {
            return Err("mirror normal must be finite".into());
        }
        // Scale by the largest component first so tiny or huge normals do not
        // underflow/overflow to a zero vector in the length computation.
        let scale = normal.iter().map(|v| v.abs()).fold(0.0_f64, f64::max);
        if scale == 0.0 {
            return Err("mirror normal must be non-zero".into());
        }
        let scaled = [normal[0] / scale, normal[1] / scale, normal[2] / scale];
        let n = normalize(scaled);
        let vertices = self
            .vertices
            .iter()
            .map(|&p| {
                let k = 2.0 * dot(p, n);
                [p[0] - k * n[0], p[1] - k * n[1], p[2] - k * n[2]]
            })
            .collect();
        let faces = self.faces.iter().map(|f| [f[0], f[2], f[1]]).collect();
        Ok(Mesh { vertices, faces })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube() -> Mesh {
        crate::primitives::make_box(2.0, 4.0, 6.0).unwrap()
    }

    #[test]
    fn metrics_of_box() {
        let m = cube();
        let met = m.metrics();
        assert!((met.volume - 48.0).abs() < 1e-9);
        assert!((met.surface_area - 88.0).abs() < 1e-9);
        assert_eq!(met.triangles, 12);
        assert_eq!(met.vertices, 8);
        assert!(met.watertight);
        assert_eq!(met.bbox_min, [0.0, 0.0, 0.0]);
        assert_eq!(met.bbox_max, [2.0, 4.0, 6.0]);
    }

    #[test]
    fn transforms_preserve_volume() {
        let m = cube();
        let moved = m.translated(5.0, -2.0, 7.0);
        assert!((moved.volume() - 48.0).abs() < 1e-9);
        assert_eq!(moved.bounds().0, [5.0, -2.0, 7.0]);

        let turned = m.rotated(0.0, 0.0, 90.0);
        assert!((turned.volume() - 48.0).abs() < 1e-9);
        let (min, max) = turned.bounds();
        // [0,2] x [0,4] rotated 90 degrees about Z becomes [-4,0] x [0,2].
        assert!((max[0] - 0.0).abs() < 1e-9 && (max[1] - 2.0).abs() < 1e-9);
        assert!((min[0] + 4.0).abs() < 1e-9 && (min[1] - 0.0).abs() < 1e-9);

        let scaled = m.scaled(2.0, 0.5, -1.0).unwrap();
        assert!((scaled.volume() - 48.0).abs() < 1e-9);
        assert!(scaled.signed_volume() > 0.0);
        assert!(scaled.is_watertight());

        let mirrored = m.mirrored([1.0, 0.0, 0.0]).unwrap();
        assert!((mirrored.volume() - 48.0).abs() < 1e-9);
        assert!(mirrored.signed_volume() > 0.0);
        assert!(mirrored.is_watertight());

        assert!(m.scaled(0.0, 1.0, 1.0).is_err());
        assert!(m.mirrored([0.0, 0.0, 0.0]).is_err());
    }

    #[test]
    fn normals_are_computed() {
        let m = cube();
        let normals = m.face_normals();
        assert_eq!(normals.len(), 12);
        for n in normals {
            assert!((length(n) - 1.0).abs() < 1e-9);
        }
        let vn = m.vertex_normals();
        assert_eq!(vn.len(), 8);
        for n in vn {
            assert!((length(n) - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn open_mesh_is_not_watertight() {
        let mut m = cube();
        m.faces.pop();
        assert!(!m.is_watertight());
    }

    #[test]
    fn empty_mesh_metrics_are_zero() {
        let m = Mesh::new(vec![], vec![]);
        let met = m.metrics();
        assert_eq!(met.volume, 0.0);
        assert_eq!(met.surface_area, 0.0);
        assert_eq!(met.triangles, 0);
        assert!(!met.watertight);
        assert_eq!(met.bbox_min, [0.0; 3]);
    }

    #[test]
    fn rejects_invalid_geometry_and_non_finite_input() {
        // bounds() on an empty mesh must give zeros on both ends, not infinities.
        let empty = Mesh::new(vec![], vec![]);
        assert_eq!(empty.bounds(), ([0.0; 3], [0.0; 3]));

        // reversed() flips the signed volume but keeps the enclosed volume.
        let m = cube();
        let flipped = m.reversed();
        assert!((flipped.signed_volume() + m.signed_volume()).abs() < 1e-9);
        assert!((flipped.volume() - m.volume()).abs() < 1e-9);
        assert!(flipped.is_watertight());

        // Non-finite scale factors and mirror normals are errors, not NaN geometry.
        assert!(m.scaled(f64::NAN, 1.0, 1.0).is_err());
        assert!(m.scaled(1.0, f64::INFINITY, 1.0).is_err());
        assert!(m.mirrored([f64::NAN, 0.0, 0.0]).is_err());

        // Tiny and huge finite normals point the same way as [1, 0, 0] instead
        // of collapsing to zero in the length computation.
        let unit = m.mirrored([1.0, 0.0, 0.0]).unwrap();
        for normal in [[1e-200, 0.0, 0.0], [1e200, 0.0, 0.0]] {
            let far = m.mirrored(normal).unwrap();
            assert_eq!(far.vertices.len(), unit.vertices.len());
            for (a, b) in far.vertices.iter().zip(unit.vertices.iter()) {
                for k in 0..3 {
                    assert!(
                        (a[k] - b[k]).abs() < 1e-12,
                        "normal {normal:?} gave {a:?}, expected {b:?}"
                    );
                }
            }
        }
        assert!(m.mirrored([0.0, 0.0, 0.0]).is_err());

        // A face pointing past the vertex list fails the watertight check instead of panicking.
        let mut bad = cube();
        bad.faces.push([0, 1, 99]);
        assert!(!bad.is_watertight());

        // Collapsing a vertex to zero area must also fail the watertight check.
        let mut collapsed = cube();
        collapsed.vertices[1] = collapsed.vertices[0];
        assert!(!collapsed.is_watertight());
    }

    #[test]
    fn canonicalize_merges_across_cell_boundaries() {
        // Two points straddling a rounding boundary in the quantized grid must
        // still weld, as called out in the canonicalize_within docs.
        let pts = [
            [4.0390625, 0.0, 0.0],
            [4.039062499999999, 0.0, 0.0],
            [9.0, 0.0, 0.0],
        ];
        let ids = canonicalize_within(&pts, 1e-6);
        assert_eq!(ids[0], ids[1]);
        assert_ne!(ids[0], ids[2]);
        assert_eq!(ids[2], 1);

        // Points just outside the tolerance stay separate.
        let far = canonicalize_within(&[[0.0, 0.0, 0.0], [2.5e-6, 0.0, 0.0]], 1e-6);
        assert_ne!(far[0], far[1]);

        // A non-positive tolerance falls back to the 1e-9 default instead of
        // dividing by zero.
        let fallback = canonicalize_within(&[[0.0, 0.0, 0.0], [5e-10, 0.0, 0.0]], 0.0);
        assert_eq!(fallback[0], fallback[1]);
        assert!(canonicalize_within(&[], 1e-6).is_empty());
    }

    #[test]
    fn rotation_follows_x_then_y_then_z_order() {
        // A single vertex pins down the composition order documented on
        // rotated(): Rx(90) maps [0,1,0] -> [0,0,1], then Ry(90) maps that
        // -> [1,0,0]. Applying X last would leave the vertex at [0,0,1].
        let p = Mesh::new(vec![[0.0, 1.0, 0.0]], vec![])
            .rotated(90.0, 90.0, 0.0)
            .vertices[0];
        assert!((p[0] - 1.0).abs() < 1e-12);
        assert!(p[1].abs() < 1e-12);
        assert!(p[2].abs() < 1e-12);

        // An arbitrary combined rotation is rigid: volume, area and
        // watertightness of the box are unchanged.
        let m = cube();
        let turned = m.rotated(30.0, 40.0, 50.0);
        assert!((turned.volume() - 48.0).abs() < 1e-9);
        assert!((turned.surface_area() - 88.0).abs() < 1e-9);
        assert!(turned.is_watertight());
    }

    #[test]
    fn bad_or_degenerate_faces_yield_zero_normals() {
        let m = Mesh::new(
            vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [1.0, 1.0, 0.0],
            ],
            vec![[0, 1, 2], [0, 1, 1], [0, 1, 99]],
        );
        // A face indexing past the vertex list has no cross product.
        assert!(m.face_cross([0, 1, 99]).is_none());

        // Degenerate (zero-area) and out-of-range faces get a [0,0,0] normal
        // instead of NaN, while the valid triangle keeps its unit normal.
        let normals = m.face_normals();
        assert_eq!(normals.len(), 3);
        assert!((normals[0][2] - 1.0).abs() < 1e-12);
        assert_eq!(normals[1], [0.0, 0.0, 0.0]);
        assert_eq!(normals[2], [0.0, 0.0, 0.0]);

        // surface_area skips bad faces and counts only the unit right triangle.
        assert!((m.surface_area() - 0.5).abs() < 1e-12);

        // vertex_normals leaves the unreferenced fourth vertex at zero.
        let vn = m.vertex_normals();
        assert_eq!(vn.len(), 4);
        assert!((length(vn[0]) - 1.0).abs() < 1e-12);
        assert_eq!(vn[3], [0.0, 0.0, 0.0]);
    }
}
