use kurbo::{PathEl, Shape as _};
use noct2d::dsl::parse_program;
use noct2d::export::scene_to_svg;
use noct2d::geom::{eval_script, Scene};

#[test]
fn parses_multiline_pipe_and_comments() {
    let script = r##"
        // Define canvas
        canvas(120, 120)
        base = circle(40)
          | subtract(rect(20, 60) | rotate(45))
          | round_corners(4)
          | fill("#0F172A")
    "##;
    let prog = parse_program(script).expect("should parse");
    assert_eq!(prog.statements.len(), 2);
}

#[test]
fn center_origin_preserves_native_beziers_without_booleans() {
    let mut scene = Scene::default();
    eval_script(&mut scene, r##"c = circle(40) | fill("#0F172A")"##).unwrap();

    let node = scene.get("c").unwrap();
    let has_cubic = node
        .path
        .elements()
        .iter()
        .any(|el| matches!(el, PathEl::CurveTo(_, _, _)));
    assert!(has_cubic, "circle without booleans should keep native cubic Beziers");

    let bbox = node.bounding_box();
    assert!((bbox.x0 - (-40.0)).abs() < 1e-6);
    assert!((bbox.y0 - (-40.0)).abs() < 1e-6);
    assert!((bbox.x1 - 40.0).abs() < 1e-6);
    assert!((bbox.y1 - 40.0).abs() < 1e-6);

    let svg = scene_to_svg(&scene);
    assert!(svg.contains(r#"viewBox="0 0 100 100""#));
    assert!(svg.contains(r##"fill="#0F172A""##));
    // Shifted by (+50, +50): rightmost point of circle(40) is (90, 50)
    assert!(svg.contains("M90,50") || svg.contains("M90 50"));
}

#[test]
fn boolean_subtract_creates_ring_with_hole() {
    let mut scene = Scene::default();
    eval_script(&mut scene, r#"ring = circle(40) | subtract(circle(20))"#).unwrap();

    let node = scene.get("ring").unwrap();
    let move_count = node
        .path
        .elements()
        .iter()
        .filter(|el| matches!(el, PathEl::MoveTo(_)))
        .count();
    assert_eq!(move_count, 2, "ring should have outer contour + inner hole contour");
    // Area of pi*(40^2 - 20^2) = 1200*pi ~= 3769.91
    let area = node.path.area().abs();
    assert!((area - 3769.91).abs() < 15.0, "unexpected ring area: {area}");
}

#[test]
fn radial_array_mirror_and_round_corners() {
    let mut scene = Scene::default();
    eval_script(
        &mut scene,
        r#"
        blades = rect(10, 40) | translate(0, -20) | radial_array(4)
        rounded = rect(40, 40) | round_corners(6)
        mirrored = rect(10, 20) | translate(15, 0) | mirror_x()
        "#,
    )
    .unwrap();

    let blades = scene.get("blades").unwrap();
    let blade_moves = blades
        .path
        .elements()
        .iter()
        .filter(|el| matches!(el, PathEl::MoveTo(_)))
        .count();
    assert_eq!(blade_moves, 4);

    let rounded = scene.get("rounded").unwrap();
    assert!(rounded
        .path
        .elements()
        .iter()
        .any(|el| matches!(el, PathEl::QuadTo(_, _))));

    let mirrored = scene.get("mirrored").unwrap();
    let bbox = mirrored.bounding_box();
    assert!((bbox.x0 - (-20.0)).abs() < 1e-6);
    assert!((bbox.x1 - 20.0).abs() < 1e-6);
}

#[test]
fn z_order_preserved_on_reassignment_and_snapping_works() {
    let mut scene = Scene::default();
    eval_script(
        &mut scene,
        r##"
        bg = rect(80, 80) | fill("#111111")
        fg = circle(20) | fill("#FFFFFF")
        // Reassign bg in-place: must remain behind fg
        bg = bg | fill("#222222")
        // Snap badge to top of fg with (0, -4) offset
        badge = rect(10, 10) | snap(s, fg.n, offset=(0, -4))
        "##,
    )
    .unwrap();

    let names: Vec<&str> = scene.layers.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, vec!["bg", "fg", "badge"]);
    assert_eq!(scene.get("bg").unwrap().fill.as_deref(), Some("#222222"));

    // fg.n is (0, -20), offset (0, -4) -> badge.s should be at y = -24, so badge.y0 = -34, badge.y1 = -24
    let badge_bb = scene.get("badge").unwrap().bounding_box();
    assert!((badge_bb.y1 - (-24.0)).abs() < 1e-6);
    assert!((badge_bb.y0 - (-34.0)).abs() < 1e-6);

    eval_script(&mut scene, "z_front(bg)").unwrap();
    let names_after: Vec<&str> = scene.layers.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names_after, vec!["fg", "badge", "bg"]);
}
