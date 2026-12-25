//! Constructive Solid Geometry (CSG) via BSP trees.
//!
//! Why BSP instead of voxels/SDF + marching cubes?
//! * BSP splits polygons along exact intersection planes, so a box face stays
//!   flat and a 40 mm plate does not acquire a voxel grid or staircase edges.
//! * Volumes and areas track the analytic result (up to the primitives' own
//!   polygonal approximation) and the output is an indexed triangle mesh.
//! * No grid-resolution parameter to tune and no dense 3D occupancy array.
//!
//! Trade-offs, stated honestly:
//! * Coplanar faces and near-tangent surfaces are handled with a 1e-6 model
//!   unit tolerance. Meshes authored in micrometres or with wildly different
//!   scales should be scaled into millimetre-like coordinates first.
//! * Splitting can create T-junctions on some inputs. `Mesh::is_watertight`
//!   reports the truth rather than hiding it; typical primitive-vs-primitive
//!   cuts in this crate are watertight (covered by tests).
//! * BSP is recursive; extremely large, adversarial meshes can hit the stack.
//!   Practical agent scenes (tens to a few hundred primitives) are fine.
//!
//! Degenerate inputs (empty meshes, zero-area triangles, zero-volume sheets)
//! return an error. A valid but empty result (for example the intersection of
//! two disjoint solids) is returned as an empty mesh.

use crate::mesh::{quantize, Mesh, Vec3};
use std::collections::HashMap;

/// Distance from a plane within which a vertex counts as lying on the plane.
const PLANE_EPS: f64 = 1e-6;
/// Points within this Euclidean distance are welded into one output vertex.
const WELD_TOL: f64 = 2e-6;

const COPLANAR: u8 = 0;
const FRONT: u8 = 1;
const BACK: u8 = 2;
const SPANNING: u8 = 3;

#[inline]
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dist2(a: Vec3, b: Vec3) -> f64 {
    let d = sub(a, b);
    dot(d, d)
}

#[derive(Clone, Copy, Debug)]
struct Plane {
    normal: Vec3,
    w: f64,
}

impl Plane {
    fn from_triangle(a: Vec3, b: Vec3, c: Vec3) -> Option<Plane> {
        let n = cross(sub(b, a), sub(c, a));
        let len = dot(n, n).sqrt();
        if !len.is_finite() || len < 1e-12 {
            return None;
        }
        let normal = [n[0] / len, n[1] / len, n[2] / len];
        Some(Plane {
            normal,
            w: dot(normal, a),
        })
    }

    #[inline]
    fn distance(&self, p: Vec3) -> f64 {
        dot(self.normal, p) - self.w
    }

    fn flip(&mut self) {
        self.normal = [-self.normal[0], -self.normal[1], -self.normal[2]];
        self.w = -self.w;
    }
}

#[derive(Clone, Debug)]
struct Polygon {
    vertices: Vec<Vec3>,
    plane: Plane,
}

impl Polygon {
    fn flip(&mut self) {
        self.vertices.reverse();
        self.plane.flip();
    }
}

/// Build a polygon lying in `plane`, dropping duplicate and redundant
/// collinear vertices and rejecting zero-area slivers.
fn make_polygon(verts: Vec<Vec3>, plane: Plane) -> Option<Polygon> {
    if verts.len() < 3 {
        return None;
    }
    let mut cleaned: Vec<Vec3> = Vec::with_capacity(verts.len());
    for &v in &verts {
        if let Some(&last) = cleaned.last() {
            if dist2(last, v) <= 1e-20 {
                continue;
            }
        }
        cleaned.push(v);
    }
    while cleaned.len() > 1 && dist2(cleaned[0], *cleaned.last().unwrap()) <= 1e-20 {
        cleaned.pop();
    }
    if cleaned.len() < 3 {
        return None;
    }
    // Remove a vertex that sits on the straight segment between its neighbours.
    let mut changed = true;
    while changed && cleaned.len() > 3 {
        changed = false;
        let m = cleaned.len();
        for i in 0..m {
            let prev = cleaned[(i + m - 1) % m];
            let cur = cleaned[i];
            let next = cleaned[(i + 1) % m];
            let u = sub(cur, prev);
            let v = sub(next, cur);
            let cr = cross(u, v);
            let scale = (dot(u, u) * dot(v, v)).sqrt().max(1e-30);
            if dot(cr, cr).sqrt() <= 1e-12 * scale && dot(u, v) > 0.0 {
                cleaned.remove(i);
                changed = true;
                break;
            }
        }
    }
    if cleaned.len() < 3 {
        return None;
    }
    // Newell area vector: its magnitude is twice the polygon area.
    let mut n = [0.0f64; 3];
    let m = cleaned.len();
    for i in 0..m {
        let a = cleaned[i];
        let b = cleaned[(i + 1) % m];
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    if dot(n, n).sqrt() <= 1e-14 {
        return None;
    }
    Some(Polygon {
        vertices: cleaned,
        plane,
    })
}

struct SplitResult {
    coplanar_front: Vec<Polygon>,
    coplanar_back: Vec<Polygon>,
    front: Vec<Polygon>,
    back: Vec<Polygon>,
}

fn split_polygon(plane: &Plane, polygon: &Polygon) -> SplitResult {
    let mut result = SplitResult {
        coplanar_front: Vec::new(),
        coplanar_back: Vec::new(),
        front: Vec::new(),
        back: Vec::new(),
    };
    let n = polygon.vertices.len();
    let mut types = Vec::with_capacity(n);
    let mut polygon_type = COPLANAR;
    for &v in &polygon.vertices {
        let d = plane.distance(v);
        let t = if d < -PLANE_EPS {
            BACK
        } else if d > PLANE_EPS {
            FRONT
        } else {
            COPLANAR
        };
        types.push(t);
        polygon_type |= t;
    }
    if polygon_type == COPLANAR {
        if dot(plane.normal, polygon.plane.normal) > 0.0 {
            result.coplanar_front.push(polygon.clone());
        } else {
            result.coplanar_back.push(polygon.clone());
        }
        return result;
    }
    if polygon_type == FRONT {
        result.front.push(polygon.clone());
        return result;
    }
    if polygon_type == BACK {
        result.back.push(polygon.clone());
        return result;
    }

    // SPANNING: split every edge that crosses the plane.
    let mut fv: Vec<Vec3> = Vec::with_capacity(n + 2);
    let mut bv: Vec<Vec3> = Vec::with_capacity(n + 2);
    for i in 0..n {
        let j = (i + 1) % n;
        let ti = types[i];
        let tj = types[j];
        let vi = polygon.vertices[i];
        let vj = polygon.vertices[j];
        if ti != BACK {
            fv.push(vi);
        }
        if ti != FRONT {
            bv.push(vi);
        }
        if (ti | tj) == SPANNING {
            let denom = dot(plane.normal, sub(vj, vi));
            let t = if denom.abs() > f64::EPSILON {
                ((plane.w - dot(plane.normal, vi)) / denom).clamp(0.0, 1.0)
            } else {
                0.5
            };
            let p = [
                vi[0] + t * (vj[0] - vi[0]),
                vi[1] + t * (vj[1] - vi[1]),
                vi[2] + t * (vj[2] - vi[2]),
            ];
            fv.push(p);
            bv.push(p);
        }
    }
    // Split pieces stay in the parent polygon's plane, so reuse its plane
    // instead of recomputing a normal from potentially thin new vertices.
    if let Some(p) = make_polygon(fv, polygon.plane) {
        result.front.push(p);
    }
    if let Some(p) = make_polygon(bv, polygon.plane) {
        result.back.push(p);
    }
    result
}

#[derive(Clone, Debug, Default)]
struct BspNode {
    plane: Option<Plane>,
    front: Option<Box<BspNode>>,
    back: Option<Box<BspNode>>,
    polygons: Vec<Polygon>,
}

impl BspNode {
    fn new() -> Self {
        BspNode::default()
    }

    fn from_polygons(polygons: Vec<Polygon>) -> Self {
        let mut node = BspNode::new();
        node.build(polygons);
        node
    }

    fn build(&mut self, polygons: Vec<Polygon>) {
        if polygons.is_empty() {
            return;
        }
        let plane = match self.plane {
            Some(p) => p,
            None => {
                let p = polygons[0].plane;
                self.plane = Some(p);
                p
            }
        };
        let mut front = Vec::new();
        let mut back = Vec::new();
        for poly in &polygons {
            let r = split_polygon(&plane, poly);
            self.polygons.extend(r.coplanar_front);
            self.polygons.extend(r.coplanar_back);
            front.extend(r.front);
            back.extend(r.back);
        }
        if !front.is_empty() {
            if let Some(child) = &mut self.front {
                child.build(front);
            } else {
                let mut child = Box::new(BspNode::new());
                child.build(front);
                self.front = Some(child);
            }
        }
        if !back.is_empty() {
            if let Some(child) = &mut self.back {
                child.build(back);
            } else {
                let mut child = Box::new(BspNode::new());
                child.build(back);
                self.back = Some(child);
            }
        }
    }

    fn clip_polygons(&self, polygons: &[Polygon]) -> Vec<Polygon> {
        let Some(plane) = self.plane else {
            return polygons.to_vec();
        };
        let mut front = Vec::new();
        let mut back = Vec::new();
        for poly in polygons {
            let r = split_polygon(&plane, poly);
            front.extend(r.coplanar_front);
            front.extend(r.front);
            back.extend(r.coplanar_back);
            back.extend(r.back);
        }
        if let Some(child) = &self.front {
            front = child.clip_polygons(&front);
        }
        if let Some(child) = &self.back {
            back = child.clip_polygons(&back);
        } else {
            back.clear();
        }
        front.extend(back);
        front
    }

    fn invert(&mut self) {
        for p in &mut self.polygons {
            p.flip();
        }
        if let Some(plane) = &mut self.plane {
            plane.flip();
        }
        if let Some(child) = &mut self.front {
            child.invert();
        }
        if let Some(child) = &mut self.back {
            child.invert();
        }
        std::mem::swap(&mut self.front, &mut self.back);
    }

    fn clip_to(&mut self, other: &BspNode) {
        self.polygons = other.clip_polygons(&self.polygons);
        if let Some(child) = &mut self.front {
            child.clip_to(other);
        }
        if let Some(child) = &mut self.back {
            child.clip_to(other);
        }
    }

    fn all_polygons(&self, out: &mut Vec<Polygon>) {
        out.extend(self.polygons.iter().cloned());
        if let Some(child) = &self.front {
            child.all_polygons(out);
        }
        if let Some(child) = &self.back {
            child.all_polygons(out);
        }
    }
}

fn mesh_to_polygons(mesh: &Mesh, label: &str) -> Result<Vec<Polygon>, String> {
    if mesh.vertices.is_empty() || mesh.faces.is_empty() {
        return Err(format!("csg: {label} mesh is empty"));
    }
    let mut polygons = Vec::with_capacity(mesh.faces.len());
    for (fi, face) in mesh.faces.iter().enumerate() {
        let mut pts = [[0.0f64; 3]; 3];
        for (k, &vi) in face.iter().enumerate() {
            let Some(&p) = mesh.vertices.get(vi as usize) else {
                return Err(format!(
                    "csg: {label} mesh face {fi} references missing vertex {vi}"
                ));
            };
            if !p.iter().all(|c| c.is_finite()) {
                return Err(format!(
                    "csg: {label} mesh has a non-finite coordinate (face {fi})"
                ));
            }
            pts[k] = p;
        }
        let Some(plane) = Plane::from_triangle(pts[0], pts[1], pts[2]) else {
            return Err(format!(
                "csg: {label} mesh has a degenerate triangle (face {fi})"
            ));
        };
        polygons.push(Polygon {
            vertices: vec![pts[0], pts[1], pts[2]],
            plane,
        });
    }
    if polygons.len() < 4 {
        return Err(format!(
            "csg: {label} mesh is not a closed solid ({} triangles)",
            polygons.len()
        ));
    }
    let signed = mesh.signed_volume();
    if !signed.is_finite() || signed.abs() <= 1e-12 {
        return Err(format!(
            "csg: {label} mesh is degenerate (zero enclosed volume)"
        ));
    }
    Ok(polygons)
}

struct VertexWelder {
    vertices: Vec<Vec3>,
    cells: HashMap<(i64, i64, i64), Vec<u32>>,
    tol2: f64,
}

impl VertexWelder {
    fn new() -> Self {
        VertexWelder {
            vertices: Vec::new(),
            cells: HashMap::new(),
            tol2: WELD_TOL * WELD_TOL,
        }
    }

    /// Return an existing vertex within WELD_TOL (checking the 3x3x3
    /// neighbourhood so cell-boundary ties merge) or insert a new one.
    fn intern(&mut self, p: Vec3) -> u32 {
        let base = quantize(p, WELD_TOL);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let key = (base.0 + dx, base.1 + dy, base.2 + dz);
                    if let Some(bucket) = self.cells.get(&key) {
                        for &id in bucket {
                            let q = self.vertices[id as usize];
                            let d = sub(p, q);
                            if dot(d, d) <= self.tol2 {
                                return id;
                            }
                        }
                    }
                }
            }
        }
        let id = self.vertices.len() as u32;
        self.vertices.push(p);
        self.cells.entry(base).or_default().push(id);
        id
    }
}

fn polygons_to_mesh(polygons: &[Polygon]) -> Mesh {
    let mut welder = VertexWelder::new();
    let mut faces: Vec<[u32; 3]> = Vec::new();
    for poly in polygons {
        if poly.vertices.len() < 3 {
            continue;
        }
        let v0 = poly.vertices[0];
        for i in 1..poly.vertices.len() - 1 {
            let v1 = poly.vertices[i];
            let v2 = poly.vertices[i + 1];
            let cr = cross(sub(v1, v0), sub(v2, v0));
            if dot(cr, cr) <= 1e-24 {
                continue;
            }
            let a = welder.intern(v0);
            let b = welder.intern(v1);
            let c = welder.intern(v2);
            if a == b || b == c || a == c {
                continue;
            }
            faces.push([a, b, c]);
        }
    }
    let mut mesh = Mesh::new(welder.vertices, faces);
    mesh = fix_t_junctions(mesh);
    // Guarantee outward orientation even if a caller fed inverted solids.
    if mesh.faces.len() >= 4 && mesh.signed_volume() < 0.0 {
        mesh.reversed()
    } else {
        mesh
    }
}

/// BSP clipping can leave a vertex in the middle of a neighbouring triangle's
/// edge (a T-junction). STL has no topology, but our watertightness check and
/// downstream CSG care about edge pairing, so split any triangle edge that has
/// another vertex lying on it. This changes no geometry.
fn fix_t_junctions(mesh: Mesh) -> Mesh {
    use std::collections::HashMap;
    const MAX_PASSES: usize = 32;
    const TJ_TOL: f64 = 5e-6;
    let mut mesh = mesh;
    let tol2 = TJ_TOL * TJ_TOL;
    for _pass in 0..MAX_PASSES {
        // Count directed edges by vertex index. Vertices were already welded on
        // a 2e-6 grid, so exact index pairing is the right topology check here.
        let mut edge_count: HashMap<(u32, u32), u32> = HashMap::new();
        for &[a, b, c] in &mesh.faces {
            *edge_count.entry((a, b)).or_insert(0) += 1;
            *edge_count.entry((b, c)).or_insert(0) += 1;
            *edge_count.entry((c, a)).or_insert(0) += 1;
        }
        let edge_bad = |a: u32, b: u32| -> bool {
            edge_count.get(&(a, b)).copied() != Some(1)
                || edge_count.get(&(b, a)).copied() != Some(1)
        };
        let mut next: Vec<[u32; 3]> = Vec::with_capacity(mesh.faces.len() + 16);
        let mut changed = false;
        let verts = &mesh.vertices;
        for &tri in &mesh.faces {
            let mut split_done = false;
            for e in 0..3 {
                let a = tri[e];
                let b = tri[(e + 1) % 3];
                let x = tri[(e + 2) % 3];
                // Only edges that actually fail to pair with an opposite edge
                // are candidates. Splitting matched edges would be harmless in
                // exact arithmetic but causes tolerance cascades on dense meshes.
                if !edge_bad(a, b) {
                    continue;
                }
                let (Some(&pa), Some(&pb)) = (verts.get(a as usize), verts.get(b as usize)) else {
                    continue;
                };
                let ab = sub(pb, pa);
                let len2 = dot(ab, ab);
                if len2 <= tol2 {
                    continue;
                }
                let mut best: Option<(f64, u32)> = None;
                for (ci, &pc) in verts.iter().enumerate() {
                    let ci = ci as u32;
                    if ci == a || ci == b || ci == x {
                        continue;
                    }
                    // Cheap bounding-box reject before the projection test.
                    if pc[0] < pa[0].min(pb[0]) - TJ_TOL
                        || pc[0] > pa[0].max(pb[0]) + TJ_TOL
                        || pc[1] < pa[1].min(pb[1]) - TJ_TOL
                        || pc[1] > pa[1].max(pb[1]) + TJ_TOL
                        || pc[2] < pa[2].min(pb[2]) - TJ_TOL
                        || pc[2] > pa[2].max(pb[2]) + TJ_TOL
                    {
                        continue;
                    }
                    let ap = sub(pc, pa);
                    let tt = dot(ap, ab) / len2;
                    if tt <= 1e-7 || tt >= 1.0 - 1e-7 {
                        continue;
                    }
                    let proj = [pa[0] + ab[0] * tt, pa[1] + ab[1] * tt, pa[2] + ab[2] * tt];
                    let d = sub(pc, proj);
                    if dot(d, d) > tol2 {
                        continue;
                    }
                    if best.map_or(true, |(bt, _)| tt < bt) {
                        best = Some((tt, ci));
                    }
                }
                if let Some((_, c)) = best {
                    // Directed edge a->b becomes a->c followed by c->b; both
                    // replacement triangles keep the original winding.
                    next.push([a, c, x]);
                    next.push([c, b, x]);
                    split_done = true;
                    changed = true;
                    break;
                }
            }
            if !split_done {
                next.push(tri);
            }
        }
        mesh.faces = next;
        if !changed {
            break;
        }
    }
    mesh
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Union,
    Difference,
    Intersection,
}

fn boolean(a: &Mesh, b: &Mesh, op: Op) -> Result<Mesh, String> {
    let a_polys = mesh_to_polygons(a, "first operand")?;
    let b_polys = mesh_to_polygons(b, "second operand")?;
    let mut na = BspNode::from_polygons(a_polys);
    let mut nb = BspNode::from_polygons(b_polys);
    match op {
        Op::Union => {
            na.clip_to(&nb);
            nb.clip_to(&na);
            nb.invert();
            nb.clip_to(&na);
            nb.invert();
            let mut extra = Vec::new();
            nb.all_polygons(&mut extra);
            na.build(extra);
        }
        Op::Difference => {
            na.invert();
            na.clip_to(&nb);
            nb.clip_to(&na);
            nb.invert();
            nb.clip_to(&na);
            nb.invert();
            let mut extra = Vec::new();
            nb.all_polygons(&mut extra);
            na.build(extra);
            na.invert();
        }
        Op::Intersection => {
            na.invert();
            nb.clip_to(&na);
            nb.invert();
            na.clip_to(&nb);
            nb.clip_to(&na);
            let mut extra = Vec::new();
            nb.all_polygons(&mut extra);
            na.build(extra);
            na.invert();
        }
    }
    let mut out = Vec::new();
    na.all_polygons(&mut out);
    Ok(polygons_to_mesh(&out))
}

/// Union of two closed solids: everything in A or B.
pub fn union(a: &Mesh, b: &Mesh) -> Result<Mesh, String> {
    boolean(a, b, Op::Union)
}

/// Difference of two closed solids: everything in A that is not in B.
pub fn difference(a: &Mesh, b: &Mesh) -> Result<Mesh, String> {
    boolean(a, b, Op::Difference)
}

/// Intersection of two closed solids: everything in both A and B.
pub fn intersection(a: &Mesh, b: &Mesh) -> Result<Mesh, String> {
    boolean(a, b, Op::Intersection)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::{make_box, make_cylinder, make_sphere};
    use std::f64::consts::PI;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn difference_box_minus_centered_cylinder() {
        let cube = make_box(10.0, 10.0, 10.0).unwrap();
        let n = 64usize;
        // Centred on the cube's XY footprint and long enough to pierce both
        // z = 0 and z = 10, so the removed slug is 10 units tall.
        let cyl = make_cylinder(3.0, 12.0, n)
            .unwrap()
            .translated(5.0, 5.0, -1.0);
        let result = difference(&cube, &cyl).unwrap();
        // The cylinder crosses both z = -5 and z = +5, so the removed slug is
        // the 10-segment-tall polygonal cylinder.
        let poly_area = 0.5 * n as f64 * 9.0 * (2.0 * PI / n as f64).sin();
        let expected = 1000.0 - poly_area * 10.0;
        assert!(close(result.volume(), expected, 0.01));
        assert!(
            close(result.volume(), 1000.0 - 9.0 * PI * 10.0, 0.6),
            "volume was {}",
            result.volume()
        );
        assert!(result.signed_volume() > 0.0);
        assert!(result.faces.len() > cube.faces.len());
        assert!(
            result.is_watertight(),
            "difference should be watertight: {} verts, {} faces",
            result.vertices.len(),
            result.faces.len()
        );
    }

    #[test]
    fn difference_with_square_hole_is_exact() {
        let plate = make_box(20.0, 20.0, 4.0).unwrap();
        let punch = make_box(6.0, 6.0, 12.0).unwrap().translated(7.0, 7.0, 0.0);
        let result = difference(&plate, &punch).unwrap();
        assert!(close(result.volume(), 1600.0 - 144.0, 1e-6));
        assert!(result.is_watertight());
    }

    #[test]
    fn union_and_intersection_of_overlapping_boxes() {
        let a = make_box(10.0, 10.0, 10.0).unwrap();
        let b = make_box(10.0, 10.0, 10.0)
            .unwrap()
            .translated(5.0, 0.0, 0.0);
        let u = union(&a, &b).unwrap();
        assert!(close(u.volume(), 1500.0, 1e-6));
        assert!(u.is_watertight());
        let i = intersection(&a, &b).unwrap();
        assert!(close(i.volume(), 500.0, 1e-6));
        assert!(i.is_watertight());
        let (min, max) = i.bounds();
        assert!(close(min[0], 5.0, 1e-9) && close(max[0], 10.0, 1e-9));
        assert!(close(min[1], 0.0, 1e-9) && close(max[2], 10.0, 1e-9));
    }

    #[test]
    fn disjoint_solids() {
        let a = make_box(4.0, 4.0, 4.0).unwrap();
        let b = make_box(4.0, 4.0, 4.0).unwrap().translated(20.0, 0.0, 0.0);
        let u = union(&a, &b).unwrap();
        assert!(close(u.volume(), 128.0, 1e-6));
        let i = intersection(&a, &b).unwrap();
        assert!(i.faces.is_empty());
        assert_eq!(i.volume(), 0.0);
        let d = difference(&a, &b).unwrap();
        assert!(close(d.volume(), 64.0, 1e-6));
    }

    #[test]
    fn chained_csg_and_sphere_cut() {
        let cube = make_box(12.0, 12.0, 12.0).unwrap();
        let tunnel = make_cylinder(2.0, 24.0, 24)
            .unwrap()
            .rotated(0.0, 90.0, 0.0)
            .translated(0.0, 6.0, 6.0); // along X through the cube centre
        let once = difference(&cube, &tunnel).unwrap();
        let pin = make_box(2.0, 2.0, 20.0).unwrap().translated(5.0, 5.0, -4.0);
        let twice = difference(&once, &pin).unwrap();
        let removed_tunnel = 0.5 * 24.0 * 4.0 * (2.0 * PI / 24.0).sin() * 12.0;
        assert!(close(once.volume(), 1728.0 - removed_tunnel, 0.05));
        // The pin is 2 x 2 x 12 inside the cube. Where it crosses the already
        // empty tunnel (x in [5,7]) it removes nothing, so only the part of the
        // pin outside the circular tunnel is subtracted. The circular overlap
        // area is 2*sqrt(3) + 4*pi/3.
        let circle_overlap_volume = 2.0 * (2.0 * 3.0_f64.sqrt() + 4.0 * PI / 3.0);
        let expected = once.volume() - (48.0 - circle_overlap_volume);
        assert!(
            close(twice.volume(), expected, 0.2),
            "twice volume {} expected {} (once volume {})",
            twice.volume(),
            expected,
            once.volume()
        );
        assert!(twice.signed_volume() > 0.0);
        assert!(twice.is_watertight());

        // Cube with one spherical dimple centred on the +x face.
        let sphere = make_sphere(3.0, 24).unwrap().translated(12.0, 6.0, 6.0);
        let dimpled = difference(&cube, &sphere).unwrap();
        assert!(dimpled.volume() < 1685.0 && dimpled.volume() > 1660.0);
    }

    #[test]
    fn degenerate_inputs_error() {
        let cube = make_box(2.0, 2.0, 2.0).unwrap();
        let empty = Mesh::new(vec![], vec![]);
        assert!(difference(&empty, &cube).is_err());
        assert!(union(&cube, &empty).is_err());
        let flat = Mesh::new(
            vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            vec![[0, 1, 2]],
        );
        assert!(intersection(&cube, &flat).is_err());
        let mut bad = cube.clone();
        bad.vertices[1] = bad.vertices[0];
        assert!(union(&bad, &cube).is_err());
    }

    #[test]
    fn identical_difference_is_empty() {
        let a = make_box(3.0, 3.0, 3.0).unwrap();
        let d = difference(&a, &a).unwrap();
        assert!(d.faces.is_empty());
        assert_eq!(d.metrics().volume, 0.0);
    }
}
