use noct2d::export::{
    export_favicon_preset, scene_to_pdf, scene_to_react, scene_to_svg_minified,
};
use noct2d::geom::{eval_script, Scene};
use noct2d::mcp::McpServer;
use noct2d::render::{render_png, RenderOptions};
use serde_json::{json, Value};

#[test]
fn inspect_reference_overlay_blends_centered_image() {
    let mut ref_scene = Scene::default();
    eval_script(&mut ref_scene, r##"target = rect(60, 60) | fill("#EF4444")"##).unwrap();
    let ref_png = render_png(&ref_scene, &RenderOptions::default()).unwrap();

    let tmp_dir = std::env::temp_dir().join("noct2d_test_overlay");
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let ref_path = tmp_dir.join("ref.png");
    std::fs::write(&ref_path, &ref_png.png_bytes).unwrap();

    let mut scene = Scene::default();
    eval_script(&mut scene, r##"mark = circle(25) | fill("#0F172A")"##).unwrap();

    let plain = render_png(&scene, &RenderOptions::default()).unwrap();
    let blended = render_png(
        &scene,
        &RenderOptions {
            overlay: Some(ref_path),
            opacity: 0.35,
            ..Default::default()
        },
    )
    .unwrap();

    assert!(blended.png_bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert_ne!(plain.png_bytes, blended.png_bytes);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn exports_pdf_react_minified_svg_and_favicon_pack() {
    let mut scene = Scene::default();
    eval_script(
        &mut scene,
        r##"
        canvas(100, 100)
        mark = circle(40) | subtract(circle(20)) | fill("#0F172A") | stroke("#38BDF8", 4)
        "##,
    )
    .unwrap();

    let pdf = scene_to_pdf(&scene).expect("pdf export");
    assert!(pdf.starts_with(b"%PDF-"), "expected PDF header");

    let tsx = scene_to_react(&scene);
    assert!(tsx.contains("export function LogoIcon(props: SVGProps<SVGSVGElement>)"));
    assert!(tsx.contains("strokeWidth={4}"));
    assert!(tsx.contains("{...props}"));

    let min_svg = scene_to_svg_minified(&scene);
    assert!(!min_svg.contains('\n'));
    assert!(min_svg.contains("id=\"mark\""));

    let fav_dir = std::env::temp_dir().join("noct2d_test_favicons");
    let _ = std::fs::remove_dir_all(&fav_dir);
    let files = export_favicon_preset(&scene, &fav_dir).expect("favicon preset");
    assert_eq!(files.len(), 4);

    let expected = [
        ("favicon-16x16.png", 16u32),
        ("favicon-32x32.png", 32u32),
        ("apple-touch-icon-180x180.png", 180u32),
        ("icon-512x512.png", 512u32),
    ];
    for (fname, dim) in expected {
        let img = image::open(fav_dir.join(fname)).expect("open exported favicon");
        assert_eq!(img.width(), dim);
        assert_eq!(img.height(), dim);
    }
    let _ = std::fs::remove_dir_all(&fav_dir);
}

#[test]
fn mcp_supports_react_pdf_and_favicon_exports() {
    let mut server = McpServer::new();
    let eval_req = json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": "eval", "arguments": { "script": "logo = circle(30) | fill(\"#111\")" } }
    });
    server.handle_line(&eval_req.to_string()).unwrap();

    let react_req = json!({
        "jsonrpc": "2.0", "id": 2, "method": "tools/call",
        "params": { "name": "export", "arguments": { "format": "react" } }
    });
    let react_resp: Value =
        serde_json::from_str(&server.handle_line(&react_req.to_string()).unwrap()).unwrap();
    assert!(react_resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("LogoIcon"));

    let pdf_req = json!({
        "jsonrpc": "2.0", "id": 3, "method": "tools/call",
        "params": { "name": "export", "arguments": { "format": "pdf" } }
    });
    let pdf_resp: Value =
        serde_json::from_str(&server.handle_line(&pdf_req.to_string()).unwrap()).unwrap();
    assert!(!pdf_resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .is_empty());

    let fav_dir = std::env::temp_dir().join("noct2d_mcp_favicons");
    let _ = std::fs::remove_dir_all(&fav_dir);
    let fav_req = json!({
        "jsonrpc": "2.0", "id": 4, "method": "tools/call",
        "params": { "name": "export", "arguments": { "preset": "favicon", "path": fav_dir.to_string_lossy() } }
    });
    let fav_resp: Value =
        serde_json::from_str(&server.handle_line(&fav_req.to_string()).unwrap()).unwrap();
    assert!(fav_resp["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("favicon-16x16.png"));
    let _ = std::fs::remove_dir_all(&fav_dir);
}
