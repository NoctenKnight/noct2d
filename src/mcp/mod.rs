use crate::export::{
    export_favicon_preset, scene_to_pdf, scene_to_react, scene_to_svg_minified,
};
use crate::lint::lint_scene;
use crate::render::{render_png, RenderOptions};
use crate::tx::TxManager;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde_json::{json, Value};
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

pub struct McpServer {
    tx: TxManager,
}

impl Default for McpServer {
    fn default() -> Self {
        Self::new()
    }
}

impl McpServer {
    pub fn new() -> Self {
        Self {
            tx: TxManager::new(),
        }
    }

    pub fn serve_stdio(&mut self) -> io::Result<()> {
        let stdin = io::stdin();
        let stdout = io::stdout();
        let mut out = io::BufWriter::new(stdout.lock());

        for line in stdin.lock().lines() {
            let line = line?;
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(resp) = self.handle_line(trimmed) {
                writeln!(out, "{resp}")?;
                out.flush()?;
            }
        }
        Ok(())
    }

    pub fn handle_line(&mut self, line: &str) -> Option<String> {
        let req: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                return Some(
                    json!({
                        "jsonrpc": "2.0",
                        "id": Value::Null,
                        "error": { "code": -32700, "message": format!("parse error: {e}") }
                    })
                    .to_string(),
                );
            }
        };

        let id = req.get("id").cloned();
        let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let params = req.get("params").cloned().unwrap_or(Value::Null);

        let id = match id {
            Some(id) if !id.is_null() => id,
            _ => return None,
        };

        let result = match method {
            "initialize" => Ok(json!({
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": {} },
                "serverInfo": {
                    "name": "noct2d",
                    "version": env!("CARGO_PKG_VERSION")
                }
            })),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({ "tools": tool_definitions() })),
            "tools/call" => self.handle_tool_call(&params),
            other => Err((-32601, format!("method not found: {other}"))),
        };

        let resp = match result {
            Ok(val) => json!({ "jsonrpc": "2.0", "id": id, "result": val }),
            Err((code, msg)) => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": code, "message": msg }
            }),
        };
        Some(resp.to_string())
    }

    fn handle_tool_call(&mut self, params: &Value) -> Result<Value, (i32, String)> {
        let name = params
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or((-32602, "missing tool name".to_string()))?;
        let args = params
            .get("arguments")
            .cloned()
            .unwrap_or_else(|| json!({}));

        let outcome = match name {
            "eval" => self.tool_eval(&args),
            "inspect" => self.tool_inspect(&args),
            "tx" => self.tool_tx(&args),
            "export" => self.tool_export(&args),
            other => return Err((-32602, format!("unknown tool '{other}'"))),
        };

        match outcome {
            Ok(content) => Ok(json!({ "content": content })),
            Err(err_msg) => Ok(json!({
                "content": [{ "type": "text", "text": err_msg }],
                "isError": true
            })),
        }
    }

    fn tool_eval(&mut self, args: &Value) -> Result<Value, String> {
        let script = args
            .get("script")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "missing required string argument 'script'".to_string())?;

        self.tx.eval(script)?;
        let scene = self.tx.scene();
        let shapes: Vec<Value> = scene
            .layers
            .iter()
            .map(|(name, node)| {
                let bb = node.bounding_box();
                json!({
                    "name": name,
                    "bbox": [bb.x0, bb.y0, bb.x1, bb.y1],
                    "fill": node.fill,
                    "stroke": node.stroke.as_ref().map(|(c, w)| json!([c, w])),
                })
            })
            .collect();

        let summary = json!({
            "canvas": [scene.width, scene.height],
            "tx_depth": self.tx.depth(),
            "shapes": shapes,
        });

        Ok(json!([{ "type": "text", "text": serde_json::to_string_pretty(&summary).unwrap() }]))
    }

    fn tool_inspect(&self, args: &Value) -> Result<Value, String> {
        let size = args
            .get("size")
            .and_then(|v| v.as_u64())
            .unwrap_or(512)
            .clamp(16, 2048) as u32;
        let debug = args
            .get("debug")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let overlay = args
            .get("overlay")
            .and_then(|v| v.as_str())
            .map(PathBuf::from);
        let opacity = args
            .get("opacity")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.35) as f32;

        let scene = self.tx.scene();
        let report = lint_scene(scene);
        let rendered = render_png(
            scene,
            &RenderOptions {
                size,
                debug,
                overlay,
                opacity,
                ..Default::default()
            },
        )?;

        let b64 = BASE64.encode(&rendered.png_bytes);
        let meta = json!({
            "width": rendered.width,
            "height": rendered.height,
            "render_ms": (rendered.render_ms * 100.0).round() / 100.0,
            "lint": report,
        });

        Ok(json!([
            {
                "type": "image",
                "data": b64,
                "mimeType": "image/png"
            },
            {
                "type": "text",
                "text": serde_json::to_string_pretty(&meta).unwrap()
            }
        ]))
    }

    fn tool_tx(&mut self, args: &Value) -> Result<Value, String> {
        let action = args
            .get("action")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "missing required string argument 'action'".to_string())?;

        let depth = match action {
            "begin" => self.tx.begin(),
            "commit" => self.tx.commit()?,
            "rollback" => self.tx.rollback()?,
            other => {
                return Err(format!(
                    "invalid tx action '{other}' (expected begin, commit, rollback)"
                ))
            }
        };

        let summary = json!({
            "action": action,
            "depth": depth,
            "shape_count": self.tx.scene().layers.len(),
        });
        Ok(json!([{ "type": "text", "text": serde_json::to_string_pretty(&summary).unwrap() }]))
    }

    fn tool_export(&self, args: &Value) -> Result<Value, String> {
        let preset = args.get("preset").and_then(|v| v.as_str());
        let format = args
            .get("format")
            .and_then(|v| v.as_str())
            .unwrap_or("svg");
        let path = args.get("path").and_then(|v| v.as_str());
        let scene = self.tx.scene();

        if let Some(p) = preset {
            if p == "favicon" {
                let dir = Path::new(path.unwrap_or("./favicon"));
                let files = export_favicon_preset(scene, dir)?;
                let names: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
                return Ok(json!([{
                    "type": "text",
                    "text": serde_json::to_string_pretty(&json!({
                        "preset": "favicon",
                        "files": names
                    })).unwrap()
                }]));
            }
            return Err(format!("unsupported preset '{p}' (expected 'favicon')"));
        }

        match format {
            "svg" => {
                let svg = scene_to_svg_minified(scene);
                if let Some(p) = path {
                    fs::write(p, &svg).map_err(|e| format!("failed to write {p}: {e}"))?;
                    Ok(json!([{
                        "type": "text",
                        "text": format!("exported SVG ({} bytes) to {p}", svg.len())
                    }]))
                } else {
                    Ok(json!([{ "type": "text", "text": svg }]))
                }
            }
            "react" => {
                let tsx = scene_to_react(scene);
                if let Some(p) = path {
                    fs::write(p, &tsx).map_err(|e| format!("failed to write {p}: {e}"))?;
                    Ok(json!([{
                        "type": "text",
                        "text": format!("exported React component ({} bytes) to {p}", tsx.len())
                    }]))
                } else {
                    Ok(json!([{ "type": "text", "text": tsx }]))
                }
            }
            "pdf" => {
                let pdf = scene_to_pdf(scene)?;
                if let Some(p) = path {
                    fs::write(p, &pdf).map_err(|e| format!("failed to write {p}: {e}"))?;
                    Ok(json!([{
                        "type": "text",
                        "text": format!("exported PDF ({} bytes) to {p}", pdf.len())
                    }]))
                } else {
                    let b64 = BASE64.encode(&pdf);
                    Ok(json!([{
                        "type": "text",
                        "text": b64
                    }]))
                }
            }
            "png" => {
                let size = args
                    .get("size")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(512)
                    .clamp(16, 4096) as u32;
                let rendered = render_png(
                    scene,
                    &RenderOptions {
                        size,
                        debug: false,
                        ..Default::default()
                    },
                )?;
                if let Some(p) = path {
                    fs::write(p, &rendered.png_bytes)
                        .map_err(|e| format!("failed to write {p}: {e}"))?;
                    Ok(json!([{
                        "type": "text",
                        "text": format!("exported PNG ({}x{}, {} bytes) to {p}", rendered.width, rendered.height, rendered.png_bytes.len())
                    }]))
                } else {
                    let b64 = BASE64.encode(&rendered.png_bytes);
                    Ok(json!([{
                        "type": "image",
                        "data": b64,
                        "mimeType": "image/png"
                    }]))
                }
            }
            other => Err(format!(
                "unsupported export format '{other}' (expected svg, png, pdf, react)"
            )),
        }
    }
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "eval",
            "description": "Evaluate declarative pipe DSL statements against the active 2D scene atomically.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "script": {
                        "type": "string",
                        "description": "Pipe DSL script (e.g. 'canvas(100, 100)\\nlogo = circle(40) | subtract(rect(20, 60)) | fill(\"#0F172A\")')."
                    }
                },
                "required": ["script"]
            }
        },
        {
            "name": "inspect",
            "description": "Render an instant CPU PNG preview (with optional reference image overlay) and run the automated logo geometry linter.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "size": {
                        "type": "integer",
                        "description": "Preview width in pixels (default 512).",
                        "default": 512
                    },
                    "debug": {
                        "type": "boolean",
                        "description": "Overlay 10-unit grid, center axes, bounding boxes, and 9-point anchors.",
                        "default": false
                    },
                    "overlay": {
                        "type": "string",
                        "description": "Optional file path to a reference PNG/JPG image blended centered onto the canvas."
                    },
                    "opacity": {
                        "type": "number",
                        "description": "Opacity of the reference overlay image in 0.0..1.0 (default 0.35).",
                        "default": 0.35
                    }
                }
            }
        },
        {
            "name": "tx",
            "description": "Manage scene transaction snapshots for safe experimentation and instant undo.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": {
                        "type": "string",
                        "enum": ["begin", "commit", "rollback"],
                        "description": "Transaction action."
                    }
                },
                "required": ["action"]
            }
        },
        {
            "name": "export",
            "description": "Export the current scene as minified SVG, PNG, vector PDF, React <LogoIcon /> TSX component, or a multi-size favicon pack.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "format": {
                        "type": "string",
                        "enum": ["svg", "png", "pdf", "react"],
                        "default": "svg"
                    },
                    "preset": {
                        "type": "string",
                        "enum": ["favicon"],
                        "description": "If set to 'favicon', exports 16x16, 32x32, 180x180, and 512x512 PNGs into 'path' directory."
                    },
                    "path": {
                        "type": "string",
                        "description": "Output file path (or directory path when preset='favicon')."
                    },
                    "size": {
                        "type": "integer",
                        "description": "PNG width in pixels when format is 'png' (default 512).",
                        "default": 512
                    }
                }
            }
        }
    ])
}
