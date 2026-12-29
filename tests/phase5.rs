use kurbo::{Point, Shape as _};
use noct2d::geom::{eval_script, Scene};

fn eval(script: &str) -> Result<Scene, String> {
    let mut scene = Scene::default();
    eval_script(&mut scene, script)?;
    Ok(scene)
}

#[test]
fn mirror_keeps_overlap_filled() {
    for script in [
        "a = circle(20) | translate(10, 0) | mirror_x()",
        "a = circle(20) | translate(0, 10) | mirror_y()",
        "a = circle(20) | translate(10, 10) | mirror_x() | mirror_y()",
    ] {
        let scene = eval(script).unwrap();
        let path = &scene.get("a").unwrap().path;
        assert_ne!(path.winding(Point::ORIGIN), 0, "overlap became a hole: {script}");
    }
}

#[test]
fn mirror_preserves_real_holes() {
    let scene =
        eval("a = circle(10) | subtract(circle(5)) | translate(20, 0) | mirror_x()").unwrap();
    let path = &scene.get("a").unwrap().path;
    for x in [-20.0, 20.0] {
        assert_eq!(path.winding(Point::new(x, 0.0)), 0);
        assert_ne!(path.winding(Point::new(x + 7.5, 0.0)), 0);
    }
}

#[test]
fn rejects_invalid_colors() {
    for script in [
        r##"a = circle(20) | fill("notacolor")"##,
        r##"a = circle(20) | fill("#12")"##,
        r##"a = circle(20) | stroke("notacolor", 4)"##,
        r##"a = circle(20) | fill("url(#grad)")"##,
    ] {
        let err = eval(script).expect_err(script);
        assert!(err.contains("invalid color"), "{script}: {err}");
    }
}

#[test]
fn accepts_valid_colors() {
    for color in ["#000", "#0F172A", "#00000080", "red", "rgb(1, 2, 3)", "currentColor", "none"] {
        let script = format!(r##"a = circle(20) | fill("{color}") | stroke("{color}", 4)"##);
        eval(&script).unwrap_or_else(|e| panic!("{color}: {e}"));
    }
}

#[test]
fn rejects_unknown_and_surplus_arguments() {
    for script in [
        r##"a = circle(20) | fill("#000", opacity=0.2)"##,
        "a = circle(20, 5)",
        "a = circle(radius=20)",
        "a = rect(20, 10, radius=3)",
        "a = circle(20) | mirror_x(5)",
        "a = circle(20) | snap(center, canvas.n, ofset=(1, 2))",
        "canvas(100, 100, 5)",
        "a = circle(20); clear(a)",
    ] {
        let err = eval(script).expect_err(script);
        assert!(err.contains("argument"), "{script}: {err}");
    }
}

#[test]
fn accepts_documented_named_arguments() {
    eval(
        r##"
        canvas(width=100, height=100)
        a = rect(w=20, h=10, r=3) | fill(color="#000") | stroke("#000", width=4)
        b = circle(r=5) | snap(center, a.ne, offset=(-2, 2)) | scale(2)
        c = star(5, 20, inner_r=8) | radial_array(n=3) | smooth()
        "##,
    )
    .unwrap();
}
