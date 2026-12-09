use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::float::overlay::FloatOverlay;
use kurbo::{flatten, BezPath, PathEl, Point};

const FLATTEN_TOLERANCE: f64 = 0.005;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoolOp {
    Union,
    Subtract,
    Intersect,
    Xor,
}

impl BoolOp {
    fn to_overlay_rule(self) -> OverlayRule {
        match self {
            Self::Union => OverlayRule::Union,
            Self::Subtract => OverlayRule::Difference,
            Self::Intersect => OverlayRule::Intersect,
            Self::Xor => OverlayRule::Xor,
        }
    }
}

/// Flatten a `BezPath` into closed polygon contours (`[f64; 2]`).
pub fn bezpath_to_contours(path: &BezPath, tolerance: f64) -> Vec<Vec<[f64; 2]>> {
    let mut contours: Vec<Vec<[f64; 2]>> = Vec::new();
    let mut current: Vec<[f64; 2]> = Vec::new();

    flatten(path.iter(), tolerance, |el| match el {
        PathEl::MoveTo(p) => {
            if current.len() >= 3 {
                contours.push(std::mem::take(&mut current));
            } else {
                current.clear();
            }
            current.push([p.x, p.y]);
        }
        PathEl::LineTo(p) => {
            let pt = [p.x, p.y];
            if current.last() != Some(&pt) {
                current.push(pt);
            }
        }
        PathEl::ClosePath => {
            if current.len() >= 2 && current.first() == current.last() {
                current.pop();
            }
            if current.len() >= 3 {
                contours.push(std::mem::take(&mut current));
            } else {
                current.clear();
            }
        }
        PathEl::QuadTo(_, _) | PathEl::CurveTo(_, _, _) => {
            // `flatten` emits only MoveTo, LineTo, ClosePath.
        }
    });

    if current.len() >= 3 {
        if current.first() == current.last() {
            current.pop();
        }
        if current.len() >= 3 {
            contours.push(current);
        }
    }

    contours
}

/// Convert `i_overlay` `Shapes<[f64; 2]>` back into a `kurbo::BezPath`.
pub fn shapes_to_bezpath(shapes: &[Vec<Vec<[f64; 2]>>]) -> BezPath {
    let mut path = BezPath::new();
    for shape in shapes {
        for contour in shape {
            if contour.len() < 3 {
                continue;
            }
            path.move_to(Point::new(contour[0][0], contour[0][1]));
            for pt in &contour[1..] {
                path.line_to(Point::new(pt[0], pt[1]));
            }
            path.close_path();
        }
    }
    path
}

pub fn apply_boolean(subj: &BezPath, clip: &BezPath, op: BoolOp) -> BezPath {
    let subj_contours = bezpath_to_contours(subj, FLATTEN_TOLERANCE);
    let clip_contours = bezpath_to_contours(clip, FLATTEN_TOLERANCE);

    if subj_contours.is_empty() {
        return match op {
            BoolOp::Union | BoolOp::Xor => clip.clone(),
            BoolOp::Subtract | BoolOp::Intersect => BezPath::new(),
        };
    }
    if clip_contours.is_empty() {
        return match op {
            BoolOp::Union | BoolOp::Subtract | BoolOp::Xor => subj.clone(),
            BoolOp::Intersect => BezPath::new(),
        };
    }

    let mut overlay = FloatOverlay::<[f64; 2]>::with_subj_and_clip(&subj_contours, &clip_contours);
    let result = overlay.overlay(op.to_overlay_rule(), FillRule::NonZero);
    shapes_to_bezpath(&result)
}
