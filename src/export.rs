use crate::geom::Scene;
use crate::render::{render_png, RenderOptions};
use kurbo::Affine;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use svg2pdf::usvg::{Options, Tree};
use svg2pdf::{ConversionOptions, PageOptions};

pub fn scene_to_svg(scene: &Scene) -> String {
    let mut out = String::new();
    let w = format_num(scene.width);
    let h = format_num(scene.height);
    let _ = writeln!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\">"
    );

    let offset = Affine::translate((scene.width * 0.5, scene.height * 0.5));

    for (name, node) in &scene.layers {
        let mut shifted = node.path.clone();
        shifted.apply_affine(offset);
        let d = shifted.to_svg();

        let fill = node.fill.as_deref().unwrap_or("none");
        let stroke_attrs = match &node.stroke {
            Some((color, width)) => {
                format!(
                    " stroke=\"{}\" stroke-width=\"{}\"",
                    escape_attr(color),
                    format_num(*width)
                )
            }
            None => String::new(),
        };

        let _ = writeln!(
            out,
            "  <path id=\"{}\" d=\"{}\" fill=\"{}\"{}/>",
            escape_attr(name),
            escape_attr(&d),
            escape_attr(fill),
            stroke_attrs
        );
    }

    out.push_str("</svg>\n");
    out
}

pub fn scene_to_svg_minified(scene: &Scene) -> String {
    let mut out = String::new();
    let w = format_num(scene.width);
    let h = format_num(scene.height);
    let _ = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\">"
    );

    let offset = Affine::translate((scene.width * 0.5, scene.height * 0.5));
    for (name, node) in &scene.layers {
        let mut shifted = node.path.clone();
        shifted.apply_affine(offset);
        let d = shifted.to_svg();
        let fill = node.fill.as_deref().unwrap_or("none");
        let stroke_attrs = match &node.stroke {
            Some((color, width)) => format!(
                " stroke=\"{}\" stroke-width=\"{}\"",
                escape_attr(color),
                format_num(*width)
            ),
            None => String::new(),
        };
        let _ = write!(
            out,
            "<path id=\"{}\" d=\"{}\" fill=\"{}\"{}/>",
            escape_attr(name),
            escape_attr(&d),
            escape_attr(fill),
            stroke_attrs
        );
    }
    out.push_str("</svg>");
    out
}

pub fn scene_to_pdf(scene: &Scene) -> Result<Vec<u8>, String> {
    let svg = scene_to_svg(scene);
    let opts = Options::default();
    let tree = Tree::from_str(&svg, &opts).map_err(|e| format!("usvg parse error: {e}"))?;
    svg2pdf::to_pdf(&tree, ConversionOptions::default(), PageOptions::default())
        .map_err(|e| format!("pdf export error: {e}"))
}

pub fn scene_to_react(scene: &Scene) -> String {
    let mut out = String::new();
    let w = format_num(scene.width);
    let h = format_num(scene.height);

    out.push_str("import type { SVGProps } from \"react\";\n\n");
    out.push_str("export function LogoIcon(props: SVGProps<SVGSVGElement>) {\n");
    out.push_str("  return (\n");
    let _ = writeln!(
        out,
        "    <svg\n      xmlns=\"http://www.w3.org/2000/svg\"\n      viewBox=\"0 0 {w} {h}\"\n      width={{{w}}}\n      height={{{h}}}\n      fill=\"none\"\n      {{...props}}\n    >"
    );

    let offset = Affine::translate((scene.width * 0.5, scene.height * 0.5));
    for (name, node) in &scene.layers {
        let mut shifted = node.path.clone();
        shifted.apply_affine(offset);
        let d = shifted.to_svg();
        let fill = node.fill.as_deref().unwrap_or("none");
        let stroke_attrs = match &node.stroke {
            Some((color, width)) => format!(
                " stroke=\"{}\" strokeWidth={{{}}}",
                escape_attr(color),
                format_num(*width)
            ),
            None => String::new(),
        };
        let _ = writeln!(
            out,
            "      <path id=\"{}\" d=\"{}\" fill=\"{}\"{} />",
            escape_attr(name),
            escape_attr(&d),
            escape_attr(fill),
            stroke_attrs
        );
    }

    out.push_str("    </svg>\n  );\n}\n");
    out
}

pub fn export_favicon_preset(scene: &Scene, dir: &Path) -> Result<Vec<PathBuf>, String> {
    fs::create_dir_all(dir)
        .map_err(|e| format!("failed to create directory '{}': {e}", dir.display()))?;

    let specs = [
        (16u32, "favicon-16x16.png"),
        (32u32, "favicon-32x32.png"),
        (180u32, "apple-touch-icon-180x180.png"),
        (512u32, "icon-512x512.png"),
    ];

    let mut written = Vec::with_capacity(specs.len());
    for (size, filename) in specs {
        let rendered = render_png(
            scene,
            &RenderOptions {
                size,
                debug: false,
                background: None,
                overlay: None,
                opacity: 0.35,
            },
        )?;
        let out_path = dir.join(filename);
        fs::write(&out_path, rendered.png_bytes)
            .map_err(|e| format!("failed to write '{}': {e}", out_path.display()))?;
        written.push(out_path);
    }
    Ok(written)
}

fn format_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{v:.4}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn escape_attr(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
