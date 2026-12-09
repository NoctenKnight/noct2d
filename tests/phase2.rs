use noct2d::geom::{eval_script, Scene};
use noct2d::lint::lint_scene;
use noct2d::render::{render_png, RenderOptions};

#[test]
fn renders_png_with_and_without_debug_overlay() {
    let mut scene = Scene::default();
    eval_script(
        &mut scene,
        r##"
        canvas(200, 100)
        mark = circle(35) | subtract(rect(16, 50)) | fill("#0F172A")
        "##,
    )
    .unwrap();

    let clean = render_png(
        &scene,
        &RenderOptions {
            size: 256,
            debug: false,
            ..Default::default()
        },
    )
    .expect("clean render");
    assert_eq!(clean.width, 256);
    assert_eq!(clean.height, 128);
    assert!(clean.png_bytes.starts_with(b"\x89PNG\r\n\x1a\n"));

    let debug = render_png(
        &scene,
        &RenderOptions {
            size: 256,
            debug: true,
            ..Default::default()
        },
    )
    .expect("debug render");
    assert!(debug.png_bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert_ne!(clean.png_bytes, debug.png_bytes);
}

#[test]
fn linter_passes_clean_logo() {
    let mut scene = Scene::default();
    eval_script(
        &mut scene,
        r##"
        canvas(100, 100)
        ring = circle(40) | subtract(circle(22)) | fill("#0F172A")
        dot = circle(10) | fill("#38BDF8")
        "##,
    )
    .unwrap();

    let report = lint_scene(&scene);
    assert!(report.ok, "expected clean lint, got {:?}", report.issues);
    assert_eq!(report.shape_count, 2);
}

#[test]
fn linter_catches_oob_sliver_subpixel_and_empty() {
    let mut scene = Scene::default();
    eval_script(
        &mut scene,
        r##"
        canvas(100, 100)
        oob = circle(60) | fill("#111")
        sliver = rect(0.4, 0.4) | fill("#222")
        thin = circle(20) | fill("none") | stroke("#000", 1.0)
        annihilated = circle(10) | subtract(circle(30))
        invisible = rect(20, 20) | fill("none")
        "##,
    )
    .unwrap();

    let report = lint_scene(&scene);
    assert!(!report.ok);
    let codes: Vec<&str> = report.issues.iter().map(|i| i.code.as_str()).collect();
    assert!(codes.contains(&"out_of_bounds"), "missing out_of_bounds in {codes:?}");
    assert!(codes.contains(&"micro_sliver"), "missing micro_sliver in {codes:?}");
    assert!(codes.contains(&"subpixel_stroke"), "missing subpixel_stroke in {codes:?}");
    assert!(codes.contains(&"empty_shape"), "missing empty_shape in {codes:?}");
    assert!(codes.contains(&"invisible_shape"), "missing invisible_shape in {codes:?}");
}
