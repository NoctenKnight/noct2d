use clap::{Parser, Subcommand};
use noct2d::export::{
    export_favicon_preset, scene_to_pdf, scene_to_react, scene_to_svg, scene_to_svg_minified,
};
use noct2d::geom::{eval_script, Scene};
use noct2d::lint::lint_scene;
use noct2d::mcp::McpServer;
use noct2d::render::{render_png, RenderOptions};
use std::fs;
use std::path::PathBuf;
use std::process;

#[derive(Parser)]
#[command(name = "noct2d", about = "Headless 2D vector & logo engine for AI agents")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Evaluate a pipe DSL script or file and export SVG
    Eval {
        /// Inline pipe DSL script
        script: Option<String>,
        /// Read script from file
        #[arg(short, long)]
        file: Option<PathBuf>,
        /// Output SVG file path (prints to stdout if omitted)
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// Render a PNG preview and run automated logo geometry linting
    Inspect {
        /// Inline pipe DSL script
        script: Option<String>,
        /// Read script from file
        #[arg(short, long)]
        file: Option<PathBuf>,
        /// Optional PNG output path
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// Output image width in pixels
        #[arg(short, long, default_value_t = 512)]
        size: u32,
        /// Draw grid, bounding boxes, and 9-point anchors overlay
        #[arg(long)]
        debug: bool,
        /// Optional reference PNG/JPG overlay path
        #[arg(long)]
        overlay: Option<PathBuf>,
        /// Opacity for reference overlay (0.0..1.0)
        #[arg(long, default_value_t = 0.35)]
        opacity: f32,
        /// Print lint report as JSON
        #[arg(long)]
        json: bool,
    },
    /// Export to SVG, PNG, PDF, React TSX, or favicon pack
    Export {
        /// Inline pipe DSL script
        script: Option<String>,
        /// Read script from file
        #[arg(short, long)]
        file: Option<PathBuf>,
        /// Output format: svg, png, pdf, react
        #[arg(long, default_value = "svg")]
        format: String,
        /// Optional preset (e.g. favicon)
        #[arg(long)]
        preset: Option<String>,
        /// Output file path (or directory for --preset favicon)
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// PNG width in pixels when --format png
        #[arg(short, long, default_value_t = 512)]
        size: u32,
    },
    /// Run stdio JSON-RPC 2.0 MCP server (eval, inspect, tx, export)
    Mcp,
}

fn load_source(script: Option<String>, file: Option<PathBuf>) -> String {
    match (script, file) {
        (Some(s), _) => s,
        (None, Some(path)) => match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(e) => {
                eprintln!("failed to read {}: {e}", path.display());
                process::exit(1);
            }
        },
        (None, None) => {
            eprintln!("provide either an inline script or --file <path>");
            process::exit(1);
        }
    }
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Eval { script, file, out } => {
            let source = load_source(script, file);
            let mut scene = Scene::default();
            if let Err(e) = eval_script(&mut scene, &source) {
                eprintln!("error: {e}");
                process::exit(1);
            }

            let svg = scene_to_svg(&scene);
            if let Some(out_path) = out {
                if let Err(e) = fs::write(&out_path, svg) {
                    eprintln!("failed to write {}: {e}", out_path.display());
                    process::exit(1);
                }
            } else {
                print!("{svg}");
            }
        }
        Commands::Inspect {
            script,
            file,
            out,
            size,
            debug,
            overlay,
            opacity,
            json,
        } => {
            let source = load_source(script, file);
            let mut scene = Scene::default();
            if let Err(e) = eval_script(&mut scene, &source) {
                eprintln!("error: {e}");
                process::exit(1);
            }

            let report = lint_scene(&scene);
            let mut render_ms = None;

            if let Some(out_path) = out {
                let opts = RenderOptions {
                    size,
                    debug,
                    overlay,
                    opacity,
                    ..Default::default()
                };
                match render_png(&scene, &opts) {
                    Ok(res) => {
                        render_ms = Some(res.render_ms);
                        if let Err(e) = fs::write(&out_path, res.png_bytes) {
                            eprintln!("failed to write {}: {e}", out_path.display());
                            process::exit(1);
                        }
                    }
                    Err(e) => {
                        eprintln!("render error: {e}");
                        process::exit(1);
                    }
                }
            }

            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&report).unwrap_or_else(|_| "{}".into())
                );
            } else {
                println!(
                    "lint: {} ({} shapes, {} issues){}",
                    if report.ok { "PASS" } else { "WARN/FAIL" },
                    report.shape_count,
                    report.issues.len(),
                    render_ms
                        .map(|ms| format!(", rendered in {ms:.2} ms"))
                        .unwrap_or_default()
                );
                for issue in &report.issues {
                    println!(
                        "  [{:?}] {} ({}): {}",
                        issue.severity, issue.code, issue.shape, issue.message
                    );
                }
            }
        }
        Commands::Export {
            script,
            file,
            format,
            preset,
            out,
            size,
        } => {
            let source = load_source(script, file);
            let mut scene = Scene::default();
            if let Err(e) = eval_script(&mut scene, &source) {
                eprintln!("error: {e}");
                process::exit(1);
            }

            if let Some(p) = preset {
                if p == "favicon" {
                    let dir = out.unwrap_or_else(|| PathBuf::from("./favicon"));
                    match export_favicon_preset(&scene, &dir) {
                        Ok(files) => {
                            for f in files {
                                println!("{}", f.display());
                            }
                        }
                        Err(e) => {
                            eprintln!("export error: {e}");
                            process::exit(1);
                        }
                    }
                    return;
                }
                eprintln!("unsupported preset '{p}'");
                process::exit(1);
            }

            match format.as_str() {
                "svg" => {
                    let svg = scene_to_svg_minified(&scene);
                    if let Some(p) = out {
                        if let Err(e) = fs::write(&p, svg) {
                            eprintln!("failed to write {}: {e}", p.display());
                            process::exit(1);
                        }
                    } else {
                        println!("{svg}");
                    }
                }
                "react" => {
                    let tsx = scene_to_react(&scene);
                    if let Some(p) = out {
                        if let Err(e) = fs::write(&p, tsx) {
                            eprintln!("failed to write {}: {e}", p.display());
                            process::exit(1);
                        }
                    } else {
                        print!("{tsx}");
                    }
                }
                "pdf" => {
                    let out_path = out.unwrap_or_else(|| PathBuf::from("logo.pdf"));
                    match scene_to_pdf(&scene) {
                        Ok(pdf) => {
                            if let Err(e) = fs::write(&out_path, pdf) {
                                eprintln!("failed to write {}: {e}", out_path.display());
                                process::exit(1);
                            }
                        }
                        Err(e) => {
                            eprintln!("export error: {e}");
                            process::exit(1);
                        }
                    }
                }
                "png" => {
                    let out_path = out.unwrap_or_else(|| PathBuf::from("logo.png"));
                    match render_png(
                        &scene,
                        &RenderOptions {
                            size,
                            debug: false,
                            ..Default::default()
                        },
                    ) {
                        Ok(res) => {
                            if let Err(e) = fs::write(&out_path, res.png_bytes) {
                                eprintln!("failed to write {}: {e}", out_path.display());
                                process::exit(1);
                            }
                        }
                        Err(e) => {
                            eprintln!("export error: {e}");
                            process::exit(1);
                        }
                    }
                }
                other => {
                    eprintln!("unsupported format '{other}' (expected svg, png, pdf, react)");
                    process::exit(1);
                }
            }
        }
        Commands::Mcp => {
            let mut server = McpServer::new();
            if let Err(e) = server.serve_stdio() {
                eprintln!("mcp server error: {e}");
                process::exit(1);
            }
        }
    }
}
