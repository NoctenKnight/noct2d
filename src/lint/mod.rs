use crate::geom::Scene;
use kurbo::{BezPath, PathEl, Shape as _};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LintIssue {
    pub severity: Severity,
    pub code: String,
    pub shape: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LintReport {
    pub ok: bool,
    pub shape_count: usize,
    pub canvas: [f64; 2],
    pub issues: Vec<LintIssue>,
}

pub fn lint_scene(scene: &Scene) -> LintReport {
    let mut issues = Vec::new();
    let canvas_rect = scene.canvas_rect();
    let canvas_area = (scene.width * scene.height).max(1.0);
    let sliver_threshold = (canvas_area * 0.0001).max(0.25);

    if scene.layers.is_empty() {
        issues.push(LintIssue {
            severity: Severity::Warning,
            code: "empty_scene".into(),
            shape: "canvas".into(),
            message: "scene has no shapes".into(),
        });
    }

    for (name, node) in &scene.layers {
        if node.path.elements().is_empty() {
            issues.push(LintIssue {
                severity: Severity::Error,
                code: "empty_shape".into(),
                shape: name.clone(),
                message: format!("shape '{name}' has an empty path (e.g. boolean annihilated geometry)"),
            });
            continue;
        }

        if node.fill.is_none() && node.stroke.is_none() {
            issues.push(LintIssue {
                severity: Severity::Warning,
                code: "invisible_shape".into(),
                shape: name.clone(),
                message: format!("shape '{name}' has neither fill nor stroke"),
            });
        }

        let stroke_pad = node
            .stroke
            .as_ref()
            .map(|(_, w)| w * 0.5)
            .unwrap_or(0.0);
        let bb = node.bounding_box();
        let eps = 1e-4;
        if bb.x0 - stroke_pad < canvas_rect.x0 - eps
            || bb.x1 + stroke_pad > canvas_rect.x1 + eps
            || bb.y0 - stroke_pad < canvas_rect.y0 - eps
            || bb.y1 + stroke_pad > canvas_rect.y1 + eps
        {
            issues.push(LintIssue {
                severity: Severity::Warning,
                code: "out_of_bounds".into(),
                shape: name.clone(),
                message: format!(
                    "shape '{name}' extends outside canvas ({:.2}..{:.2}, {:.2}..{:.2}) vs ({:.2}..{:.2}, {:.2}..{:.2})",
                    bb.x0 - stroke_pad,
                    bb.x1 + stroke_pad,
                    bb.y0 - stroke_pad,
                    bb.y1 + stroke_pad,
                    canvas_rect.x0,
                    canvas_rect.x1,
                    canvas_rect.y0,
                    canvas_rect.y1,
                ),
            });
        }

        // Check individual closed subpaths for micro-slivers
        for (idx, sub) in split_subpaths(&node.path).into_iter().enumerate() {
            let area = sub.area().abs();
            if area > 0.0 && area < sliver_threshold {
                issues.push(LintIssue {
                    severity: Severity::Warning,
                    code: "micro_sliver".into(),
                    shape: name.clone(),
                    message: format!(
                        "shape '{name}' subpath #{idx} has tiny area {area:.4} (< {sliver_threshold:.2}), possible boolean sliver"
                    ),
                });
            }
        }

        // Check stroke visibility at 16x16 favicon scale
        if let Some((_, width)) = &node.stroke {
            let max_dim = scene.width.max(scene.height).max(1.0);
            let px_at_16 = width * (16.0 / max_dim);
            if px_at_16 < 0.75 {
                issues.push(LintIssue {
                    severity: Severity::Warning,
                    code: "subpixel_stroke".into(),
                    shape: name.clone(),
                    message: format!(
                        "shape '{name}' stroke width {width:.2} scales to {px_at_16:.2}px at 16x16 (< 0.75px)"
                    ),
                });
            }
        }
    }

    let ok = issues.is_empty();
    LintReport {
        ok,
        shape_count: scene.layers.len(),
        canvas: [scene.width, scene.height],
        issues,
    }
}

fn split_subpaths(path: &BezPath) -> Vec<BezPath> {
    let mut subs = Vec::new();
    let mut current = BezPath::new();
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                if !current.elements().is_empty() {
                    subs.push(std::mem::take(&mut current));
                }
                current.move_to(p);
            }
            other => current.push(other),
        }
    }
    if !current.elements().is_empty() {
        subs.push(current);
    }
    subs
}
