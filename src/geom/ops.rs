use kurbo::{Affine, BezPath, Circle, Ellipse, PathEl, Point, Rect, RoundedRect, Shape as _};
use std::f64::consts::PI;

pub fn make_circle(radius: f64) -> BezPath {
    Circle::new(Point::ZERO, radius.max(0.0)).to_path(0.1)
}

pub fn make_ellipse(rx: f64, ry: f64) -> BezPath {
    Ellipse::new(Point::ZERO, (rx.max(0.0), ry.max(0.0)), 0.0).to_path(0.1)
}

pub fn make_rect(w: f64, h: f64, radius: f64) -> BezPath {
    let hw = w * 0.5;
    let hh = h * 0.5;
    let rect = Rect::new(-hw, -hh, hw, hh);
    if radius > 0.0 {
        RoundedRect::from_rect(rect, radius.min(hw.min(hh))).to_path(0.1)
    } else {
        rect.to_path(0.1)
    }
}

pub fn make_polygon(sides: usize, radius: f64) -> BezPath {
    let n = sides.max(3);
    let mut path = BezPath::new();
    for i in 0..n {
        let angle = -PI * 0.5 + (2.0 * PI * (i as f64)) / (n as f64);
        let p = Point::new(radius * angle.cos(), radius * angle.sin());
        if i == 0 {
            path.move_to(p);
        } else {
            path.line_to(p);
        }
    }
    path.close_path();
    path
}

pub fn make_star(points: usize, outer_r: f64, inner_r: f64) -> BezPath {
    let n = points.max(3);
    let total = n * 2;
    let mut path = BezPath::new();
    for i in 0..total {
        let r = if i % 2 == 0 { outer_r } else { inner_r };
        let angle = -PI * 0.5 + (2.0 * PI * (i as f64)) / (total as f64);
        let p = Point::new(r * angle.cos(), r * angle.sin());
        if i == 0 {
            path.move_to(p);
        } else {
            path.line_to(p);
        }
    }
    path.close_path();
    path
}

/// Append a mirrored copy of `path`. A reflection flips winding direction, so the copy is
/// reversed; otherwise overlapping halves cancel into a hole under non-zero fill.
pub fn duplicate_mirrored(path: &BezPath, affine: Affine) -> BezPath {
    let mut out = path.clone();
    let mut mirrored = path.clone();
    mirrored.apply_affine(affine);
    for el in mirrored.reverse_subpaths().elements() {
        out.push(*el);
    }
    out
}

pub fn radial_array(path: &BezPath, count: usize) -> BezPath {
    let n = count.max(1);
    let mut out = BezPath::new();
    for i in 0..n {
        let angle = (2.0 * PI * (i as f64)) / (n as f64);
        let mut copy = path.clone();
        copy.apply_affine(Affine::rotate(angle));
        for el in copy.elements() {
            out.push(*el);
        }
    }
    out
}

/// Round sharp polygon corners (`MoveTo` / `LineTo` / `ClosePath`) with quadratic fillets.
/// Non-polygonal curve segments are preserved as-is.
pub fn round_corners(path: &BezPath, radius: f64) -> BezPath {
    if radius <= 0.0 {
        return path.clone();
    }

    let mut out = BezPath::new();
    let mut subpaths: Vec<(Vec<Point>, bool)> = Vec::new();
    let mut current_pts: Vec<Point> = Vec::new();
    let mut has_curves = false;

    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                if !current_pts.is_empty() {
                    subpaths.push((std::mem::take(&mut current_pts), false));
                }
                current_pts.push(p);
            }
            PathEl::LineTo(p) => {
                if current_pts.last().copied() != Some(p) {
                    current_pts.push(p);
                }
            }
            PathEl::ClosePath => {
                if current_pts.len() >= 2 && current_pts.first() == current_pts.last() {
                    current_pts.pop();
                }
                if !current_pts.is_empty() {
                    subpaths.push((std::mem::take(&mut current_pts), true));
                }
            }
            PathEl::QuadTo(_, _) | PathEl::CurveTo(_, _, _) => {
                has_curves = true;
                break;
            }
        }
    }
    if !current_pts.is_empty() {
        subpaths.push((current_pts, false));
    }

    if has_curves {
        // Fallback: flatten only if curves are present when round_corners is explicitly requested
        let contours = super::booleans::bezpath_to_contours(path, 0.05);
        for pts in contours {
            append_rounded_polygon(&mut out, &pts.into_iter().map(|[x, y]| Point::new(x, y)).collect::<Vec<_>>(), true, radius);
        }
        return out;
    }

    for (pts, closed) in subpaths {
        append_rounded_polygon(&mut out, &pts, closed, radius);
    }
    out
}

fn append_rounded_polygon(out: &mut BezPath, pts: &[Point], closed: bool, radius: f64) {
    let n = pts.len();
    if n < 3 || !closed {
        if let Some(&first) = pts.first() {
            out.move_to(first);
            for &p in &pts[1..] {
                out.line_to(p);
            }
            if closed {
                out.close_path();
            }
        }
        return;
    }

    let mut first_moved = false;
    for i in 0..n {
        let prev = pts[(i + n - 1) % n];
        let curr = pts[i];
        let next = pts[(i + 1) % n];

        let v1 = prev - curr;
        let v2 = next - curr;
        let len1 = v1.hypot();
        let len2 = v2.hypot();
        if len1 < 1e-6 || len2 < 1e-6 {
            continue;
        }

        // Only fillet vertices with a real corner (turning angle > ~18 deg).
        // Smooth flattened curve vertices have collinear-ish tangents and are preserved as-is.
        let cos_angle = (v1.x * v2.x + v1.y * v2.y) / (len1 * len2);
        if cos_angle < -0.95 {
            if !first_moved {
                out.move_to(curr);
                first_moved = true;
            } else {
                out.line_to(curr);
            }
            continue;
        }

        let d = radius.min(len1 * 0.45).min(len2 * 0.45);
        let p_in = curr + v1 * (d / len1);
        let p_out = curr + v2 * (d / len2);

        if !first_moved {
            out.move_to(p_in);
            first_moved = true;
        } else {
            out.line_to(p_in);
        }
        out.quad_to(curr, p_out);
    }
    if first_moved {
        out.close_path();
    }
}

/// Smooth a path using Chaikin's corner-cutting algorithm (`iterations` passes, clamped 1..=5).
pub fn smooth_path(path: &BezPath, iterations: usize) -> BezPath {
    let iters = iterations.clamp(1, 5);
    let mut contours = super::booleans::bezpath_to_contours(path, 0.05);
    for _ in 0..iters {
        contours = contours
            .into_iter()
            .map(|pts| {
                let n = pts.len();
                if n < 3 {
                    return pts;
                }
                let mut next = Vec::with_capacity(n * 2);
                for i in 0..n {
                    let a = pts[i];
                    let b = pts[(i + 1) % n];
                    next.push([0.75 * a[0] + 0.25 * b[0], 0.75 * a[1] + 0.25 * b[1]]);
                    next.push([0.25 * a[0] + 0.75 * b[0], 0.25 * a[1] + 0.75 * b[1]]);
                }
                next
            })
            .collect();
    }
    let mut out = BezPath::new();
    for pts in contours {
        if pts.len() < 3 {
            continue;
        }
        out.move_to(Point::new(pts[0][0], pts[0][1]));
        for p in &pts[1..] {
            out.line_to(Point::new(p[0], p[1]));
        }
        out.close_path();
    }
    out
}
