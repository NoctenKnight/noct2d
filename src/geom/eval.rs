use super::anchor::Anchor;
use super::booleans::{apply_boolean, BoolOp};
use super::ops::{
    duplicate_mirrored, make_circle, make_ellipse, make_polygon, make_rect, make_star,
    radial_array, round_corners, smooth_path,
};
use super::scene::{Scene, ShapeNode};
use crate::dsl::{parse_program, Arg, PipeExpr, Stage, Statement, ValueExpr};
use kurbo::{Affine, Vec2};
use svgtypes::Paint;

pub fn eval_script(scene: &mut Scene, script: &str) -> Result<(), String> {
    let program = parse_program(script).map_err(|e| e.to_string())?;
    for stmt in program.statements {
        match stmt {
            Statement::Assign { name, expr, .. } => {
                if name == "canvas" {
                    return Err("'canvas' is a reserved identifier".into());
                }
                let node = eval_pipe_expr(scene, &expr)?;
                scene.upsert(name, node);
            }
            Statement::Expr { expr, .. } => {
                eval_command_or_expr(scene, &expr)?;
            }
        }
    }
    Ok(())
}

fn eval_command_or_expr(scene: &mut Scene, expr: &PipeExpr) -> Result<(), String> {
    if expr.stages.len() == 1 {
        if let Stage::Call { name, args, .. } = &expr.stages[0] {
            check_args(name, args)?;
            match name.as_str() {
                "canvas" => {
                    let w = get_number(args, 0, Some("width"))?;
                    let h = get_optional_number(args, 1, Some("height"))?.unwrap_or(w);
                    if w <= 0.0 || h <= 0.0 {
                        return Err("canvas dimensions must be positive".into());
                    }
                    scene.width = w;
                    scene.height = h;
                    return Ok(());
                }
                "delete" => {
                    let target = get_ident_or_string(args, 0)?;
                    if !scene.delete(&target) {
                        return Err(format!("unknown shape '{target}'"));
                    }
                    return Ok(());
                }
                "clear" => {
                    scene.clear();
                    return Ok(());
                }
                "z_front" => {
                    let target = get_ident_or_string(args, 0)?;
                    return scene.z_front(&target);
                }
                "z_back" => {
                    let target = get_ident_or_string(args, 0)?;
                    return scene.z_back(&target);
                }
                _ => {}
            }
        }
    }
    let _ = eval_pipe_expr(scene, expr)?;
    Ok(())
}

fn eval_pipe_expr(scene: &Scene, expr: &PipeExpr) -> Result<ShapeNode, String> {
    let mut stages = expr.stages.iter();
    let first = stages
        .next()
        .ok_or_else(|| "empty pipe expression".to_string())?;

    let mut node = match first {
        Stage::Ident { name, .. } => scene
            .get(name)
            .cloned()
            .ok_or_else(|| format!("unknown shape '{name}'"))?,
        Stage::Call { name, args, .. } => eval_primitive(name, args)?,
    };

    for stage in stages {
        match stage {
            Stage::Call { name, args, .. } => {
                apply_modifier(scene, &mut node, name, args)?;
            }
            Stage::Ident { name, .. } => {
                return Err(format!(
                    "pipe stage '{name}' must be a function call like '{name}()'"
                ));
            }
        }
    }

    Ok(node)
}

fn eval_primitive(name: &str, args: &[Arg]) -> Result<ShapeNode, String> {
    check_args(name, args)?;
    let path = match name {
        "circle" => {
            let r = get_number(args, 0, Some("r"))?;
            make_circle(r)
        }
        "ellipse" => {
            let rx = get_number(args, 0, Some("rx"))?;
            let ry = get_number(args, 1, Some("ry"))?;
            make_ellipse(rx, ry)
        }
        "rect" => {
            let w = get_number(args, 0, Some("w"))?;
            let h = get_optional_number(args, 1, Some("h"))?.unwrap_or(w);
            let r = get_optional_number(args, 2, Some("r"))?.unwrap_or(0.0);
            make_rect(w, h, r)
        }
        "polygon" => {
            let sides = get_number(args, 0, Some("sides"))? as usize;
            let radius = get_number(args, 1, Some("r"))?;
            make_polygon(sides, radius)
        }
        "star" => {
            let points = get_number(args, 0, Some("points"))? as usize;
            let outer_r = get_number(args, 1, Some("outer_r"))?;
            let inner_r = get_optional_number(args, 2, Some("inner_r"))?.unwrap_or(outer_r * 0.5);
            make_star(points, outer_r, inner_r)
        }
        "capsule" | "pill" => {
            let w = get_number(args, 0, Some("w"))?;
            let h = get_number(args, 1, Some("h"))?;
            make_rect(w, h, w.min(h) * 0.5)
        }
        other => return Err(format!("unknown primitive '{other}'")),
    };
    Ok(ShapeNode::new(path))
}

fn apply_modifier(scene: &Scene, node: &mut ShapeNode, name: &str, args: &[Arg]) -> Result<(), String> {
    check_args(name, args)?;
    match name {
        "union" | "subtract" | "intersect" | "xor" => {
            let op = match name {
                "union" => BoolOp::Union,
                "subtract" => BoolOp::Subtract,
                "intersect" => BoolOp::Intersect,
                "xor" => BoolOp::Xor,
                _ => unreachable!(),
            };
            let other = get_shape_arg(scene, args, 0)?;
            node.path = apply_boolean(&node.path, &other.path, op);
        }
        "translate" | "move" => {
            let dx = get_number(args, 0, Some("dx"))?;
            let dy = get_optional_number(args, 1, Some("dy"))?.unwrap_or(0.0);
            node.path.apply_affine(Affine::translate((dx, dy)));
        }
        "rotate" => {
            let deg = get_number(args, 0, Some("deg"))?;
            node.path.apply_affine(Affine::rotate(deg.to_radians()));
        }
        "scale" => {
            let sx = get_number(args, 0, Some("sx"))?;
            let sy = get_optional_number(args, 1, Some("sy"))?.unwrap_or(sx);
            node.path.apply_affine(Affine::scale_non_uniform(sx, sy));
        }
        "mirror_x" => {
            node.path = duplicate_mirrored(&node.path, Affine::scale_non_uniform(-1.0, 1.0));
        }
        "mirror_y" => {
            node.path = duplicate_mirrored(&node.path, Affine::scale_non_uniform(1.0, -1.0));
        }
        "flip_x" => {
            node.path.apply_affine(Affine::scale_non_uniform(-1.0, 1.0));
        }
        "flip_y" => {
            node.path.apply_affine(Affine::scale_non_uniform(1.0, -1.0));
        }
        "radial_array" => {
            let count = get_number(args, 0, Some("n"))? as usize;
            node.path = radial_array(&node.path, count);
        }
        "round_corners" => {
            let r = get_number(args, 0, Some("r"))?;
            node.path = round_corners(&node.path, r);
        }
        "smooth" => {
            let n = get_optional_number(args, 0, Some("n"))?.unwrap_or(2.0) as usize;
            node.path = smooth_path(&node.path, n);
        }
        "align" => {
            let anchor_name = get_ident_or_string(args, 0)?;
            let anchor = Anchor::parse(&anchor_name)?;
            let self_pt = anchor.point_on(node.bounding_box());
            let target_pt = anchor.point_on(scene.canvas_rect());
            let delta = target_pt - self_pt;
            node.path.apply_affine(Affine::translate(delta));
        }
        "snap" => {
            let self_anchor_name = get_ident_or_string(args, 0)?;
            let self_anchor = Anchor::parse(&self_anchor_name)?;
            let (target_obj, target_field) = get_member_arg(args, 1)?;
            let target_pt = scene.resolve_anchor(&target_obj, &target_field)?;
            let offset = get_optional_vec2(args, 2, Some("offset"))?.unwrap_or(Vec2::ZERO);
            let self_pt = self_anchor.point_on(node.bounding_box());
            let delta = (target_pt + offset) - self_pt;
            node.path.apply_affine(Affine::translate(delta));
        }
        "fill" => {
            let color = get_string(args, 0, Some("color"))?;
            if color.eq_ignore_ascii_case("none") {
                node.fill = None;
            } else {
                node.fill = Some(check_color(color)?);
            }
        }
        "stroke" => {
            let color = get_string(args, 0, Some("color"))?;
            let width = get_optional_number(args, 1, Some("width"))?.unwrap_or(1.0);
            if color.eq_ignore_ascii_case("none") || width <= 0.0 {
                node.stroke = None;
            } else {
                node.stroke = Some((check_color(color)?, width));
            }
        }
        other => return Err(format!("unknown modifier '{other}'")),
    }
    Ok(())
}

/// Reject surplus or misspelled arguments instead of silently ignoring them.
/// `<...>` marks positional-only parameters. Unknown functions are reported by the caller.
fn check_args(func: &str, args: &[Arg]) -> Result<(), String> {
    let params: &[&str] = match func {
        "canvas" => &["width", "height"],
        "delete" | "z_front" | "z_back" => &["<name>"],
        "clear" | "mirror_x" | "mirror_y" | "flip_x" | "flip_y" => &[],
        "circle" | "round_corners" => &["r"],
        "ellipse" => &["rx", "ry"],
        "rect" => &["w", "h", "r"],
        "polygon" => &["sides", "r"],
        "star" => &["points", "outer_r", "inner_r"],
        "capsule" | "pill" => &["w", "h"],
        "union" | "subtract" | "intersect" | "xor" => &["<shape>"],
        "translate" | "move" => &["dx", "dy"],
        "rotate" => &["deg"],
        "scale" => &["sx", "sy"],
        "radial_array" | "smooth" => &["n"],
        "align" => &["<anchor>"],
        "snap" => &["<self_anchor>", "<target.anchor>", "offset"],
        "fill" => &["color"],
        "stroke" => &["color", "width"],
        _ => return Ok(()),
    };
    let usage = || format!("usage: {func}({})", params.join(", "));
    for name in args.iter().filter_map(|a| a.name.as_deref()) {
        if !params.contains(&name) {
            return Err(format!("unknown argument '{name}' for '{func}'; {}", usage()));
        }
    }
    if args.len() > params.len() {
        return Err(format!("too many arguments for '{func}'; {}", usage()));
    }
    Ok(())
}

fn check_color(color: String) -> Result<String, String> {
    match Paint::from_str(&color) {
        Ok(Paint::Color(_) | Paint::CurrentColor) => Ok(color),
        _ => Err(format!(
            "invalid color '{color}' (expected \"#HEX\", a CSS color name, or \"none\")"
        )),
    }
}

fn find_arg<'a>(args: &'a [Arg], pos: usize, name: Option<&str>) -> Option<&'a Arg> {
    if let Some(key) = name {
        if let Some(found) = args.iter().find(|a| a.name.as_deref() == Some(key)) {
            return Some(found);
        }
    }
    args.get(pos).filter(|a| a.name.is_none())
}

fn get_number(args: &[Arg], pos: usize, name: Option<&str>) -> Result<f64, String> {
    get_optional_number(args, pos, name)?
        .ok_or_else(|| format!("missing numeric argument #{}", pos + 1))
}

fn get_optional_number(args: &[Arg], pos: usize, name: Option<&str>) -> Result<Option<f64>, String> {
    match find_arg(args, pos, name) {
        None => Ok(None),
        Some(arg) => match &arg.value {
            ValueExpr::Number(n) => Ok(Some(*n)),
            other => Err(format!("expected number, found {other:?}")),
        },
    }
}

fn get_string(args: &[Arg], pos: usize, name: Option<&str>) -> Result<String, String> {
    let arg = find_arg(args, pos, name)
        .ok_or_else(|| format!("missing string argument #{}", pos + 1))?;
    match &arg.value {
        ValueExpr::String(s) => Ok(s.clone()),
        other => Err(format!("expected string, found {other:?}")),
    }
}

fn get_ident_or_string(args: &[Arg], pos: usize) -> Result<String, String> {
    let arg = args
        .get(pos)
        .ok_or_else(|| format!("missing argument #{}", pos + 1))?;
    match &arg.value {
        ValueExpr::Ident(s) | ValueExpr::String(s) => Ok(s.clone()),
        other => Err(format!("expected identifier or string, found {other:?}")),
    }
}

fn get_member_arg(args: &[Arg], pos: usize) -> Result<(String, String), String> {
    let arg = args
        .get(pos)
        .ok_or_else(|| format!("missing target.anchor argument #{}", pos + 1))?;
    match &arg.value {
        ValueExpr::Member { object, field } => Ok((object.clone(), field.clone())),
        other => Err(format!("expected target.anchor, found {other:?}")),
    }
}

fn get_optional_vec2(args: &[Arg], pos: usize, name: Option<&str>) -> Result<Option<Vec2>, String> {
    match find_arg(args, pos, name) {
        None => Ok(None),
        Some(arg) => match &arg.value {
            ValueExpr::Tuple(items) if items.len() == 2 => {
                let x = match items[0] {
                    ValueExpr::Number(n) => n,
                    _ => return Err("offset tuple x must be a number".into()),
                };
                let y = match items[1] {
                    ValueExpr::Number(n) => n,
                    _ => return Err("offset tuple y must be a number".into()),
                };
                Ok(Some(Vec2::new(x, y)))
            }
            _ => Err("offset must be a 2-number tuple like (dx, dy)".into()),
        },
    }
}

fn get_shape_arg(scene: &Scene, args: &[Arg], pos: usize) -> Result<ShapeNode, String> {
    let arg = args
        .get(pos)
        .ok_or_else(|| format!("missing shape argument #{}", pos + 1))?;
    match &arg.value {
        ValueExpr::Ident(name) => scene
            .get(name)
            .cloned()
            .ok_or_else(|| format!("unknown shape '{name}'")),
        ValueExpr::Pipe(pipe) => eval_pipe_expr(scene, pipe),
        other => Err(format!("expected shape expression, found {other:?}")),
    }
}
