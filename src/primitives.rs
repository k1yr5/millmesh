//! Parametric primitives. Every constructor returns a closed, watertight mesh
//! with counter-clockwise outward faces and shares vertices where possible so
//! the result stays compact.
//!
//! Conventions: model units are millimetres by convention, Z is up.
//! `box`, `cylinder`, `cone`, `wedge` and `extrude` are grounded: their
//! footprint starts at the origin and grows into +X, +Y and +Z (OpenSCAD
//! style), so `translate(x, y, 0)` places them on the XY build plate.
//! `sphere` and `torus` are centred on the origin. `revolve` rotates a 2D
//! `(r, z)` profile around the Z axis and keeps the profile's own z values.

use crate::mesh::Mesh;
use std::f64::consts::PI;

type V2 = [f64; 2];

fn positive(ctx: &str, name: &str, value: f64) -> Result<f64, String> {
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        Err(format!(
            "{}(): {} must be a positive finite number, got {}",
            ctx, name, value
        ))
    }
}

fn valid_segments(ctx: &str, segments: usize) -> Result<usize, String> {
    if (3..=4096).contains(&segments) {
        Ok(segments)
    } else {
        Err(format!(
            "{}(): segments must be between 3 and 4096, got {}",
            ctx, segments
        ))
    }
}

/// Axis-aligned box with one corner at the origin: x in [0, w], y in [0, d],
/// z in [0, h].
pub fn make_box(w: f64, d: f64, h: f64) -> Result<Mesh, String> {
    let w = positive("box", "width", w)?;
    let d = positive("box", "depth", d)?;
    let h = positive("box", "height", h)?;
    let vertices = vec![
        [0.0, 0.0, 0.0],
        [w, 0.0, 0.0],
        [w, d, 0.0],
        [0.0, d, 0.0],
        [0.0, 0.0, h],
        [w, 0.0, h],
        [w, d, h],
        [0.0, d, h],
    ];
    let faces = vec![
        [0, 3, 2],
        [0, 2, 1], // bottom -z
        [4, 5, 6],
        [4, 6, 7], // top +z
        [0, 1, 5],
        [0, 5, 4], // -y
        [1, 2, 6],
        [1, 6, 5], // +x
        [2, 3, 7],
        [2, 7, 6], // +y
        [3, 0, 4],
        [3, 4, 7], // -x
    ];
    Ok(Mesh::new(vertices, faces))
}

/// UV sphere centred at the origin. `segments` is the number of meridians
/// (longitudes); the number of latitude bands is `max(2, segments / 2)`.
pub fn make_sphere(r: f64, segments: usize) -> Result<Mesh, String> {
    let r = positive("sphere", "radius", r)?;
    let seg = valid_segments("sphere", segments)?;
    let stacks = (seg / 2).max(2);
    let mut vertices = Vec::with_capacity(2 + (stacks - 1) * seg);
    vertices.push([0.0, 0.0, r]); // north pole: index 0
    for k in 1..stacks {
        let theta = PI * (k as f64) / (stacks as f64);
        let (st, ct) = theta.sin_cos();
        for i in 0..seg {
            let phi = 2.0 * PI * (i as f64) / (seg as f64);
            let (sp, cp) = phi.sin_cos();
            vertices.push([r * st * cp, r * st * sp, r * ct]);
        }
    }
    let south = vertices.len() as u32;
    vertices.push([0.0, 0.0, -r]);

    let ring = |k: usize, i: usize| -> u32 { 1 + ((k - 1) * seg + (i % seg)) as u32 };
    let mut faces = Vec::with_capacity(2 * seg * (stacks - 1));
    for i in 0..seg {
        let j = i + 1;
        faces.push([0, ring(1, i), ring(1, j)]);
    }
    for k in 1..stacks - 1 {
        for i in 0..seg {
            let j = i + 1;
            let a = ring(k, i);
            let b = ring(k, j);
            let c = ring(k + 1, j);
            let d = ring(k + 1, i);
            faces.push([a, d, c]);
            faces.push([a, c, b]);
        }
    }
    let last = stacks - 1;
    for i in 0..seg {
        let j = i + 1;
        faces.push([south, ring(last, j), ring(last, i)]);
    }
    Ok(Mesh::new(vertices, faces))
}

/// Regular n-gon cylinder along Z, centred on the Z axis with its base at
/// z = 0 and top at z = h.
pub fn make_cylinder(r: f64, h: f64, segments: usize) -> Result<Mesh, String> {
    let r = positive("cylinder", "radius", r)?;
    let h = positive("cylinder", "height", h)?;
    let n = valid_segments("cylinder", segments)?;
    let (z0, z1) = (0.0, h);
    let mut vertices = Vec::with_capacity(2 * n + 2);
    for &z in &[z0, z1] {
        for i in 0..n {
            let a = 2.0 * PI * (i as f64) / (n as f64);
            vertices.push([r * a.cos(), r * a.sin(), z]);
        }
    }
    let bottom_center = vertices.len() as u32;
    vertices.push([0.0, 0.0, z0]);
    let top_center = vertices.len() as u32;
    vertices.push([0.0, 0.0, z1]);

    let b = |i: usize| -> u32 { (i % n) as u32 };
    let t = |i: usize| -> u32 { (n + i % n) as u32 };
    let mut faces = Vec::with_capacity(4 * n);
    for i in 0..n {
        let j = i + 1;
        faces.push([b(i), b(j), t(j)]);
        faces.push([b(i), t(j), t(i)]);
        faces.push([top_center, t(i), t(j)]);
        faces.push([bottom_center, b(j), b(i)]);
    }
    Ok(Mesh::new(vertices, faces))
}

/// Cone with base radius `r` at z = 0 and apex at z = h.
pub fn make_cone(r: f64, h: f64, segments: usize) -> Result<Mesh, String> {
    let r = positive("cone", "radius", r)?;
    let h = positive("cone", "height", h)?;
    let n = valid_segments("cone", segments)?;
    let (z0, z1) = (0.0, h);
    let mut vertices = Vec::with_capacity(n + 2);
    for i in 0..n {
        let a = 2.0 * PI * (i as f64) / (n as f64);
        vertices.push([r * a.cos(), r * a.sin(), z0]);
    }
    let center = vertices.len() as u32;
    vertices.push([0.0, 0.0, z0]);
    let apex = vertices.len() as u32;
    vertices.push([0.0, 0.0, z1]);
    let mut faces = Vec::with_capacity(2 * n);
    for i in 0..n {
        let j = (i + 1) % n;
        faces.push([i as u32, j as u32, apex]);
        faces.push([center, j as u32, i as u32]);
    }
    Ok(Mesh::new(vertices, faces))
}

/// Torus around the Z axis: major radius `major_r`, tube radius `minor_r`,
/// `seg_major` segments around the ring and `seg_minor` around the tube.
pub fn make_torus(
    major_r: f64,
    minor_r: f64,
    seg_major: usize,
    seg_minor: usize,
) -> Result<Mesh, String> {
    let big = positive("torus", "major radius", major_r)?;
    let small = positive("torus", "minor radius", minor_r)?;
    if small >= big {
        return Err(format!(
            "torus(): minor radius must be smaller than major radius, got {} >= {}",
            small, big
        ));
    }
    let sm = valid_segments("torus", seg_major)?;
    let sn = valid_segments("torus", seg_minor)?;
    let mut vertices = Vec::with_capacity(sm * sn);
    for i in 0..sm {
        let u = 2.0 * PI * (i as f64) / (sm as f64);
        let (su, cu) = u.sin_cos();
        for j in 0..sn {
            let v = 2.0 * PI * (j as f64) / (sn as f64);
            let (sv, cv) = v.sin_cos();
            let rr = big + small * cv;
            vertices.push([rr * cu, rr * su, small * sv]);
        }
    }
    let idx = |i: usize, j: usize| -> u32 { ((i % sm) * sn + (j % sn)) as u32 };
    let mut faces = Vec::with_capacity(2 * sm * sn);
    for i in 0..sm {
        for j in 0..sn {
            let a = idx(i, j);
            let b = idx(i + 1, j);
            let c = idx(i + 1, j + 1);
            let d = idx(i, j + 1);
            faces.push([a, b, d]);
            faces.push([b, c, d]);
        }
    }
    Ok(Mesh::new(vertices, faces))
}

/// Right triangular prism ("wedge"): footprint w (x) by d (y), height h (z),
/// grounded at the origin. The cross-section in YZ is a right triangle with
/// full height at y = 0 and zero height at y = d. Volume = w*d*h/2.
pub fn make_wedge(w: f64, d: f64, h: f64) -> Result<Mesh, String> {
    let w = positive("wedge", "width", w)?;
    let d = positive("wedge", "depth", d)?;
    let h = positive("wedge", "height", h)?;
    let (x, y, z) = (w, d, h);
    let vertices = vec![
        [0.0, 0.0, 0.0], // 0
        [0.0, 0.0, z],   // 1
        [0.0, y, 0.0],   // 2
        [x, 0.0, 0.0],   // 3
        [x, 0.0, z],     // 4
        [x, y, 0.0],     // 5
    ];
    let faces = vec![
        [0, 1, 2], // -x triangular side
        [3, 5, 4], // +x triangular side
        [0, 2, 5],
        [0, 5, 3], // bottom -z
        [0, 3, 4],
        [0, 4, 1], // back -y
        [1, 4, 5],
        [1, 5, 2], // sloped face
    ];
    Ok(Mesh::new(vertices, faces))
}

fn cross2(a: V2, b: V2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn sub2(a: V2, b: V2) -> V2 {
    [a[0] - b[0], a[1] - b[1]]
}

fn dist2(a: V2, b: V2) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    (dx * dx + dy * dy).sqrt()
}

fn signed_area(poly: &[V2]) -> f64 {
    let n = poly.len();
    let mut sum = 0.0;
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        sum += a[0] * b[1] - b[0] * a[1];
    }
    sum * 0.5
}

fn on_segment(a: V2, b: V2, p: V2) -> bool {
    let eps = 1e-12;
    p[0] >= a[0].min(b[0]) - eps
        && p[0] <= a[0].max(b[0]) + eps
        && p[1] >= a[1].min(b[1]) - eps
        && p[1] <= a[1].max(b[1]) + eps
}

fn segments_intersect(a: V2, b: V2, c: V2, d: V2) -> bool {
    let eps = 1e-12;
    let o1 = cross2(sub2(b, a), sub2(c, a));
    let o2 = cross2(sub2(b, a), sub2(d, a));
    let o3 = cross2(sub2(d, c), sub2(a, c));
    let o4 = cross2(sub2(d, c), sub2(b, c));
    if ((o1 > eps && o2 < -eps) || (o1 < -eps && o2 > eps))
        && ((o3 > eps && o4 < -eps) || (o3 < -eps && o4 > eps))
    {
        return true;
    }
    (o1.abs() <= eps && on_segment(a, b, c))
        || (o2.abs() <= eps && on_segment(a, b, d))
        || (o3.abs() <= eps && on_segment(c, d, a))
        || (o4.abs() <= eps && on_segment(c, d, b))
}

fn is_simple(poly: &[V2]) -> bool {
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        for j in i + 1..n {
            // Adjacent edges share an endpoint and are allowed to touch there.
            if j == i || j == (i + 1) % n || (j + 1) % n == i {
                continue;
            }
            let c = poly[j];
            let d = poly[(j + 1) % n];
            if segments_intersect(a, b, c, d) {
                return false;
            }
        }
    }
    true
}

/// Remove duplicate and redundant collinear points from a closed polygon.
fn clean_polygon(input: &[V2], ctx: &str) -> Result<Vec<V2>, String> {
    for p in input {
        if !p[0].is_finite() || !p[1].is_finite() {
            return Err(format!("{}(): polygon points must be finite", ctx));
        }
    }
    let mut pts: Vec<V2> = Vec::with_capacity(input.len());
    for &p in input {
        if let Some(last) = pts.last() {
            if dist2(*last, p) <= 1e-12 {
                continue;
            }
        }
        pts.push(p);
    }
    while pts.len() > 1 && dist2(pts[0], *pts.last().unwrap()) <= 1e-12 {
        pts.pop();
    }
    if pts.len() < 3 {
        return Err(format!(
            "{}(): polygon needs at least 3 distinct points",
            ctx
        ));
    }
    // Drop points that lie on a straight segment between their neighbours.
    let mut changed = true;
    while changed && pts.len() > 3 {
        changed = false;
        let n = pts.len();
        for i in 0..n {
            let prev = pts[(i + n - 1) % n];
            let cur = pts[i];
            let next = pts[(i + 1) % n];
            let u = sub2(cur, prev);
            let v = sub2(next, cur);
            let scale = (dist2(prev, cur) * dist2(cur, next)).max(1e-18);
            if cross2(u, v).abs() <= 1e-12 * scale && u[0] * v[0] + u[1] * v[1] > 0.0 {
                pts.remove(i);
                changed = true;
                break;
            }
        }
    }
    Ok(pts)
}

fn normalize_ccw(mut poly: Vec<V2>, ctx: &str) -> Result<Vec<V2>, String> {
    let area = signed_area(&poly);
    if !area.is_finite() || area.abs() <= 1e-12 {
        return Err(format!("{}(): polygon has zero area", ctx));
    }
    if !is_simple(&poly) {
        return Err(format!("{}(): polygon is self-intersecting", ctx));
    }
    if area < 0.0 {
        poly.reverse();
    }
    Ok(poly)
}

fn point_in_triangle(p: V2, a: V2, b: V2, c: V2) -> bool {
    let eps = 1e-12;
    let d1 = cross2(sub2(b, a), sub2(p, a));
    let d2 = cross2(sub2(c, b), sub2(p, b));
    let d3 = cross2(sub2(a, c), sub2(p, c));
    d1 >= -eps && d2 >= -eps && d3 >= -eps
}

/// Ear-clipping triangulation of a simple counter-clockwise polygon.
/// Returns triangles as indices into `poly`.
fn triangulate_ccw(poly: &[V2], ctx: &str) -> Result<Vec<[usize; 3]>, String> {
    let n = poly.len();
    let mut remaining: Vec<usize> = (0..n).collect();
    let mut tris = Vec::with_capacity(n - 2);
    while remaining.len() > 3 {
        let m = remaining.len();
        let mut found: Option<(usize, [usize; 3])> = None;
        for pos in 0..m {
            let ia = remaining[(pos + m - 1) % m];
            let ib = remaining[pos];
            let ic = remaining[(pos + 1) % m];
            let (a, b, c) = (poly[ia], poly[ib], poly[ic]);
            if cross2(sub2(b, a), sub2(c, a)) <= 1e-12 {
                continue;
            }
            let mut blocked = false;
            for &ik in &remaining {
                if ik == ia || ik == ib || ik == ic {
                    continue;
                }
                if point_in_triangle(poly[ik], a, b, c) {
                    blocked = true;
                    break;
                }
            }
            if !blocked {
                found = Some((pos, [ia, ib, ic]));
                break;
            }
        }
        let Some((pos, tri)) = found else {
            return Err(format!(
                "{}(): polygon is self-intersecting or degenerate",
                ctx
            ));
        };
        tris.push(tri);
        remaining.remove(pos);
    }
    let (ia, ib, ic) = (remaining[0], remaining[1], remaining[2]);
    if cross2(sub2(poly[ib], poly[ia]), sub2(poly[ic], poly[ia])) <= 1e-12 {
        return Err(format!("{}(): polygon is degenerate", ctx));
    }
    tris.push([ia, ib, ic]);
    Ok(tris)
}

/// Extrude a simple 2D polygon along Z from z = 0 to z = height.
/// Concave polygons are supported via ear clipping.
pub fn make_extrude(polygon: &[V2], height: f64) -> Result<Mesh, String> {
    let h = positive("extrude", "height", height)?;
    let clean = clean_polygon(polygon, "extrude")?;
    let poly = normalize_ccw(clean, "extrude")?;
    let tris = triangulate_ccw(&poly, "extrude")?;
    let n = poly.len();
    let (z0, z1) = (0.0, h);
    let mut vertices = Vec::with_capacity(2 * n);
    for &[x, y] in &poly {
        vertices.push([x, y, z0]);
    }
    for &[x, y] in &poly {
        vertices.push([x, y, z1]);
    }
    let top = |i: usize| -> u32 { (n + i) as u32 };
    let mut faces = Vec::with_capacity(4 * n - 4);
    for &[ia, ib, ic] in &tris {
        faces.push([top(ia), top(ib), top(ic)]); // +z cap
        faces.push([ic as u32, ib as u32, ia as u32]); // -z cap
    }
    for i in 0..n {
        let j = (i + 1) % n;
        let (bi, bj, ti, tj) = (i as u32, j as u32, top(i), top(j));
        faces.push([bi, bj, tj]);
        faces.push([bi, tj, ti]);
    }
    Ok(Mesh::new(vertices, faces))
}

/// Alias for `make_extrude`: a prism with an arbitrary simple polygon base.
pub fn make_prism(polygon: &[V2], height: f64) -> Result<Mesh, String> {
    make_extrude(polygon, height)
}

/// Revolve a closed simple 2D profile in the `(r, z)` half-plane around the Z
/// axis. Points with r = 0 collapse onto the axis (allowing solid forms such
/// as a vase with a closed floor); profile vertices keep their own z values.
pub fn make_revolve(profile: &[V2], segments: usize) -> Result<Mesh, String> {
    let n = valid_segments("revolve", segments)?;
    let clean = clean_polygon(profile, "revolve")?;
    let mut pts = clean;
    for p in &mut pts {
        if p[0] < -1e-9 {
            return Err(format!(
                "revolve(): profile radius must be non-negative, got {}",
                p[0]
            ));
        }
        if p[0] < 0.0 {
            p[0] = 0.0;
        }
    }
    let poly = normalize_ccw(pts, "revolve")?;
    let m = poly.len();
    let mut vertices: Vec<[f64; 3]> = Vec::new();
    let mut idx = vec![vec![0u32; m]; n];
    for (j, &[r, z]) in poly.iter().enumerate() {
        if r <= 1e-9 {
            let id = vertices.len() as u32;
            vertices.push([0.0, 0.0, z]);
            for ring in &mut idx {
                ring[j] = id;
            }
        } else {
            for (i, ring) in idx.iter_mut().enumerate() {
                let a = 2.0 * PI * (i as f64) / (n as f64);
                ring[j] = vertices.len() as u32;
                vertices.push([r * a.cos(), r * a.sin(), z]);
            }
        }
    }
    let mut faces: Vec<[u32; 3]> = Vec::with_capacity(2 * n * m);
    let mut push_tri = |tri: [u32; 3]| {
        if tri[0] == tri[1] || tri[1] == tri[2] || tri[0] == tri[2] {
            return;
        }
        let (a, b, c) = (
            vertices[tri[0] as usize],
            vertices[tri[1] as usize],
            vertices[tri[2] as usize],
        );
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cr = [
            ab[1] * ac[2] - ab[2] * ac[1],
            ab[2] * ac[0] - ab[0] * ac[2],
            ab[0] * ac[1] - ab[1] * ac[0],
        ];
        if cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2] > 1e-24 {
            faces.push(tri);
        }
    };
    for i in 0..n {
        let i1 = (i + 1) % n;
        for j in 0..m {
            let j1 = (j + 1) % m;
            let a = idx[i][j];
            let b = idx[i][j1];
            let c = idx[i1][j1];
            let d = idx[i1][j];
            push_tri([a, d, c]);
            push_tri([a, c, b]);
        }
    }
    Ok(Mesh::new(vertices, faces))
}

/// Area of a simple polygon, useful for tests and profile authoring.
pub fn polygon_area(polygon: &[V2]) -> f64 {
    signed_area(polygon).abs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn close(a: f64, b: f64, rel: f64) -> bool {
        (a - b).abs() <= rel * b.abs().max(1.0)
    }

    #[test]
    fn box_counts_volume_area() {
        let m = make_box(3.0, 4.0, 5.0).unwrap();
        assert_eq!(m.vertices.len(), 8);
        assert_eq!(m.faces.len(), 12);
        assert!(close(m.volume(), 60.0, 1e-12));
        assert!(close(m.surface_area(), 94.0, 1e-12));
        assert!(m.is_watertight());
        assert!(m.signed_volume() > 0.0);
        assert_eq!(m.bounds().0, [0.0, 0.0, 0.0]);
        assert_eq!(m.bounds().1, [3.0, 4.0, 5.0]);
    }

    #[test]
    fn sphere_accuracy_and_counts() {
        let r = 10.0;
        let seg = 32;
        let m = make_sphere(r, seg).unwrap();
        let stacks = (seg / 2).max(2);
        assert_eq!(m.vertices.len(), 2 + (stacks - 1) * seg);
        assert_eq!(m.faces.len(), 2 * seg * (stacks - 1));
        assert!(m.is_watertight());
        assert!(m.signed_volume() > 0.0);
        assert!(close(m.volume(), 4.0 / 3.0 * PI * r * r * r, 0.02));
        assert!(close(m.surface_area(), 4.0 * PI * r * r, 0.02));
        let degenerate = make_sphere(0.0, 32);
        assert!(degenerate.is_err());
        assert!(make_sphere(1.0, 2).is_err());
    }

    #[test]
    fn cylinder_accuracy_and_counts() {
        let (r, h, n) = (5.0, 12.0, 32usize);
        let m = make_cylinder(r, h, n).unwrap();
        assert_eq!(m.vertices.len(), 2 * n + 2);
        assert_eq!(m.faces.len(), 4 * n);
        assert!(m.is_watertight());
        assert!(m.signed_volume() > 0.0);
        let poly_vol = 0.5 * n as f64 * r * r * (2.0 * PI / n as f64).sin() * h;
        let poly_area = n as f64 * r * r * (2.0 * PI / n as f64).sin()
            + 2.0 * n as f64 * r * (PI / n as f64).sin() * h;
        assert!(close(m.volume(), poly_vol, 1e-10));
        assert!(close(m.surface_area(), poly_area, 1e-10));
        assert!(close(m.volume(), PI * r * r * h, 0.01));
        assert_eq!(m.bounds().0[2], 0.0);
        assert_eq!(m.bounds().1[2], h);
        assert!((m.bounds().0[0] + r).abs() < 1e-12);
    }

    #[test]
    fn cone_accuracy_and_counts() {
        let (r, h, n) = (4.0, 9.0, 48usize);
        let m = make_cone(r, h, n).unwrap();
        assert_eq!(m.vertices.len(), n + 2);
        assert_eq!(m.faces.len(), 2 * n);
        assert!(m.is_watertight());
        assert!(m.signed_volume() > 0.0);
        let base_area = 0.5 * n as f64 * r * r * (2.0 * PI / n as f64).sin();
        assert!(close(m.volume(), base_area * h / 3.0, 1e-10));
        let l = (r * r + h * h).sqrt();
        let chord = 2.0 * r * (PI / n as f64).sin();
        let side_one = 0.25 * chord * (4.0 * l * l - chord * chord).sqrt();
        assert!(close(
            m.surface_area(),
            base_area + n as f64 * side_one,
            1e-10
        ));
        assert!(close(m.volume(), PI * r * r * h / 3.0, 0.01));
    }

    #[test]
    fn torus_accuracy_and_counts() {
        let (big, small, sm, sn) = (10.0, 2.0, 48usize, 24usize);
        let m = make_torus(big, small, sm, sn).unwrap();
        assert_eq!(m.vertices.len(), sm * sn);
        assert_eq!(m.faces.len(), 2 * sm * sn);
        assert!(m.is_watertight());
        assert!(m.signed_volume() > 0.0);
        assert!(close(m.volume(), 2.0 * PI * PI * big * small * small, 0.02));
        assert!(close(m.surface_area(), 4.0 * PI * PI * big * small, 0.02));
        assert!(make_torus(10.0, 2.0, 2, 12).is_err());
        // A tube at least as wide as the ring radius self-intersects and is not
        // a closed torus, so it must be rejected just like a degenerate radius.
        assert!(make_torus(10.0, 10.0, 24, 12).is_err());
        assert!(make_torus(2.0, 10.0, 24, 12).is_err());
    }

    #[test]
    fn wedge_counts_volume_area() {
        let (w, d, h) = (3.0, 4.0, 5.0);
        let m = make_wedge(w, d, h).unwrap();
        assert_eq!(m.vertices.len(), 6);
        assert_eq!(m.faces.len(), 8);
        assert!(m.is_watertight());
        assert!(m.signed_volume() > 0.0);
        assert!(close(m.volume(), w * d * h / 2.0, 1e-12));
        let expected_area = w * d + w * h + w * (d * d + h * h).sqrt() + d * h;
        assert!(close(m.surface_area(), expected_area, 1e-12));
    }

    #[test]
    fn extrude_square_and_concave_polygon() {
        let sq = [[-5.0, -2.5], [5.0, -2.5], [5.0, 2.5], [-5.0, 2.5]];
        let m = make_extrude(&sq, 4.0).unwrap();
        assert_eq!(m.vertices.len(), 8);
        assert_eq!(m.faces.len(), 12);
        assert!(m.is_watertight());
        assert!(close(m.volume(), 200.0, 1e-12));
        assert!(close(m.surface_area(), 220.0, 1e-12));
        assert!(m.signed_volume() > 0.0);

        // L-shape, area 12, perimeter 16, extruded height 3.
        let l = [
            [0.0, 0.0],
            [4.0, 0.0],
            [4.0, 2.0],
            [2.0, 2.0],
            [2.0, 4.0],
            [0.0, 4.0],
        ];
        let lm = make_extrude(&l, 3.0).unwrap();
        assert_eq!(lm.vertices.len(), 12);
        assert_eq!(lm.faces.len(), 20);
        assert!(lm.is_watertight());
        assert!(close(lm.volume(), 36.0, 1e-12));
        assert!(close(lm.surface_area(), 72.0, 1e-12));
        assert!(close(polygon_area(&l), 12.0, 1e-12));

        // Clockwise input is normalised; extra collinear points are allowed.
        let cw = [[0.0, 0.0], [0.0, 2.0], [1.0, 2.0], [2.0, 2.0], [2.0, 0.0]];
        let cm = make_extrude(&cw, 1.0).unwrap();
        assert!(cm.is_watertight());
        assert!(close(cm.volume(), 4.0, 1e-12));
        assert!(cm.signed_volume() > 0.0);
    }

    #[test]
    fn extrude_rejects_degenerate_polygons() {
        let bowtie = [[0.0, 0.0], [2.0, 2.0], [2.0, 0.0], [0.0, 2.0]];
        assert!(make_extrude(&bowtie, 1.0).is_err());
        let line = [[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]];
        assert!(make_extrude(&line, 1.0).is_err());
        let tri = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
        assert!(make_extrude(&tri, 0.0).is_err());
        assert!(make_extrude(&tri, -1.0).is_err());
        assert!(make_extrude(&[[0.0, 0.0], [1.0, 0.0]], 1.0).is_err());
    }

    #[test]
    fn revolve_solid_and_hollow_vase() {
        // Revolving the profile of a 1 x 2 rectangle touching the axis yields
        // a closed cylinder-like solid with fan caps.
        let seg = 32usize;
        let solid_profile = [[0.0, 0.0], [1.0, 0.0], [1.0, 2.0], [0.0, 2.0]];
        let solid = make_revolve(&solid_profile, seg).unwrap();
        assert_eq!(solid.vertices.len(), 2 * seg + 2);
        assert_eq!(solid.faces.len(), 4 * seg);
        assert!(solid.is_watertight());
        assert!(solid.signed_volume() > 0.0);
        let vol = 0.5 * seg as f64 * (2.0 * PI / seg as f64).sin() * 2.0;
        assert!(close(solid.volume(), vol, 1e-9));

        // Hollow vase: solid floor, outer wall, rim, inner wall.
        let vase = [
            [0.0, 0.0],
            [6.0, 0.0],
            [8.0, 2.0],
            [10.0, 8.0],
            [9.0, 14.0],
            [7.5, 18.0],
            [7.5, 20.0],
            [6.5, 20.0],
            [6.5, 18.0],
            [8.0, 14.0],
            [9.0, 8.0],
            [7.0, 3.0],
            [5.0, 2.0],
            [0.0, 2.0],
        ];
        let vm = make_revolve(&vase, 48).unwrap();
        assert!(vm.is_watertight());
        assert!(vm.signed_volume() > 0.0);
        assert!(vm.volume() > 100.0 && vm.volume() < 1600.0);
        assert!(make_revolve(&[[0.0, 0.0], [-1.0, 1.0], [1.0, 2.0]], 8).is_err());
        assert!(make_revolve(&solid_profile, 2).is_err());
    }
}
