use crate::export::scene_to_svg;
use crate::geom::{Anchor, Scene};
use kurbo::Rect;
use resvg::usvg::{Options, Transform, Tree};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use tiny_skia::{BlendMode, Color, FilterQuality, IntSize, Pixmap, PixmapPaint};

#[derive(Debug, Clone)]
pub struct RenderOptions {
    pub size: u32,
    pub debug: bool,
    pub background: Option<Color>,
    pub overlay: Option<PathBuf>,
    pub opacity: f32,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            size: 512,
            debug: false,
            background: Some(Color::WHITE),
            overlay: None,
            opacity: 0.35,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RenderResult {
    pub png_bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub render_ms: f64,
}

pub fn render_png(scene: &Scene, opts: &RenderOptions) -> Result<RenderResult, String> {
    let start = std::time::Instant::now();

    let aspect = if scene.width > 0.0 {
        scene.height / scene.width
    } else {
        1.0
    };
    let px_w = opts.size.max(1);
    let px_h = ((px_w as f64) * aspect).round().max(1.0) as u32;

    let mut svg = scene_to_svg(scene);
    if opts.debug {
        svg = inject_debug_overlay(&svg, scene);
    }

    let usvg_opts = Options::default();
    let tree = Tree::from_str(&svg, &usvg_opts).map_err(|e| format!("usvg parse error: {e}"))?;

    let mut pixmap =
        Pixmap::new(px_w, px_h).ok_or_else(|| "failed to allocate pixmap".to_string())?;
    if let Some(bg) = opts.background {
        pixmap.fill(bg);
    }

    let sx = (px_w as f32) / (scene.width.max(1e-6) as f32);
    let sy = (px_h as f32) / (scene.height.max(1e-6) as f32);
    let transform = Transform::from_scale(sx, sy);

    resvg::render(&tree, transform, &mut pixmap.as_mut());

    if let Some(ref overlay_path) = opts.overlay {
        blend_reference_overlay(&mut pixmap, overlay_path, opts.opacity)?;
    }

    let png_bytes = pixmap
        .encode_png()
        .map_err(|e| format!("PNG encode error: {e}"))?;

    Ok(RenderResult {
        png_bytes,
        width: px_w,
        height: px_h,
        render_ms: start.elapsed().as_secs_f64() * 1000.0,
    })
}

fn blend_reference_overlay(dst: &mut Pixmap, path: &Path, opacity: f32) -> Result<(), String> {
    let img = image::open(path)
        .map_err(|e| format!("failed to open overlay '{}': {e}", path.display()))?
        .to_rgba8();
    let (rw, rh) = img.dimensions();
    if rw == 0 || rh == 0 {
        return Err("overlay image has zero dimensions".into());
    }

    // tiny-skia expects premultiplied RGBA8 bytes
    let mut premul = img.into_raw();
    for px in premul.chunks_exact_mut(4) {
        let a = px[3] as f32 / 255.0;
        px[0] = (px[0] as f32 * a).round() as u8;
        px[1] = (px[1] as f32 * a).round() as u8;
        px[2] = (px[2] as f32 * a).round() as u8;
    }

    let size = IntSize::from_wh(rw, rh).ok_or_else(|| "invalid overlay size".to_string())?;
    let ref_pix = Pixmap::from_vec(premul, size)
        .ok_or_else(|| "failed to build overlay pixmap".to_string())?;

    let dw = dst.width() as f32;
    let dh = dst.height() as f32;
    let scale = (dw / rw as f32).min(dh / rh as f32);
    let tx = (dw - rw as f32 * scale) * 0.5;
    let ty = (dh - rh as f32 * scale) * 0.5;

    let transform = Transform::from_scale(scale, scale).post_translate(tx, ty);
    let paint = PixmapPaint {
        opacity: opacity.clamp(0.0, 1.0),
        blend_mode: BlendMode::SourceOver,
        quality: FilterQuality::Bilinear,
    };
    dst.draw_pixmap(0, 0, ref_pix.as_ref(), &paint, transform, None);
    Ok(())
}

fn inject_debug_overlay(svg: &str, scene: &Scene) -> String {
    let mut overlay = String::from("  <g id=\"__noct2d_debug\" pointer-events=\"none\">\n");
    let w = scene.width;
    let h = scene.height;
    let hw = w * 0.5;
    let hh = h * 0.5;

    let step = 10.0;
    let stroke_unit = (w.max(h) / 512.0).max(0.15);

    let mut x = 0.0;
    while x <= hw {
        for gx in [hw - x, hw + x] {
            let _ = writeln!(
                overlay,
                "    <line x1=\"{gx:.3}\" y1=\"0\" x2=\"{gx:.3}\" y2=\"{h:.3}\" stroke=\"#CBD5E1\" stroke-width=\"{stroke_unit:.3}\" stroke-opacity=\"0.55\"/>"
            );
        }
        x += step;
    }

    let mut y = 0.0;
    while y <= hh {
        for gy in [hh - y, hh + y] {
            let _ = writeln!(
                overlay,
                "    <line x1=\"0\" y1=\"{gy:.3}\" x2=\"{w:.3}\" y2=\"{gy:.3}\" stroke=\"#CBD5E1\" stroke-width=\"{stroke_unit:.3}\" stroke-opacity=\"0.55\"/>"
            );
        }
        y += step;
    }

    let _ = writeln!(
        overlay,
        "    <line x1=\"{hw:.3}\" y1=\"0\" x2=\"{hw:.3}\" y2=\"{h:.3}\" stroke=\"#64748B\" stroke-width=\"{:.3}\" stroke-dasharray=\"{:.2},{:.2}\"/>",
        stroke_unit * 1.3,
        stroke_unit * 4.0,
        stroke_unit * 3.0
    );
    let _ = writeln!(
        overlay,
        "    <line x1=\"0\" y1=\"{hh:.3}\" x2=\"{w:.3}\" y2=\"{hh:.3}\" stroke=\"#64748B\" stroke-width=\"{:.3}\" stroke-dasharray=\"{:.2},{:.2}\"/>",
        stroke_unit * 1.3,
        stroke_unit * 4.0,
        stroke_unit * 3.0
    );

    let anchors = [
        Anchor::Center,
        Anchor::N,
        Anchor::S,
        Anchor::E,
        Anchor::W,
        Anchor::Nw,
        Anchor::Ne,
        Anchor::Sw,
        Anchor::Se,
    ];
    let dot_r = stroke_unit * 2.2;

    for (_name, node) in &scene.layers {
        let bb: Rect = node.bounding_box();
        if bb.width() <= 0.0 && bb.height() <= 0.0 {
            continue;
        }
        let x0 = bb.x0 + hw;
        let y0 = bb.y0 + hh;
        let bw = bb.width();
        let bh = bb.height();
        let _ = writeln!(
            overlay,
            "    <rect x=\"{x0:.3}\" y=\"{y0:.3}\" width=\"{bw:.3}\" height=\"{bh:.3}\" fill=\"none\" stroke=\"#EF4444\" stroke-width=\"{:.3}\" stroke-dasharray=\"{:.2},{:.2}\"/>",
            stroke_unit * 1.4,
            stroke_unit * 3.5,
            stroke_unit * 2.5
        );
        for a in anchors {
            let pt = a.point_on(bb);
            let px = pt.x + hw;
            let py = pt.y + hh;
            let fill = if a == Anchor::Center { "#EF4444" } else { "#2563EB" };
            let _ = writeln!(
                overlay,
                "    <circle cx=\"{px:.3}\" cy=\"{py:.3}\" r=\"{dot_r:.3}\" fill=\"{fill}\"/>"
            );
        }
    }

    overlay.push_str("  </g>\n</svg>\n");
    if let Some(pos) = svg.rfind("</svg>") {
        let mut out = svg[..pos].to_string();
        out.push_str(&overlay);
        out
    } else {
        svg.to_string()
    }
}
