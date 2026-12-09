<p align="center">
  <img src="assets/noct2d_logo.png" width="128" alt="noct2d logo"/>
</p>
<p align="center">
  <em>Logo designed with <code>noct2d</code> Pipe DSL &amp; verified with <a href="https://github.com/noctenknight/opensight">Opensight</a>.</em>
</p>

# noct2d

**A headless, pure-Rust 2D vector and logo design engine built for AI agents.**

Instead of forcing LLMs to write raw `<svg>` XML and calculate Bezier coordinates blindfolded, `noct2d` gives AI agents a declarative Pipe DSL, deterministic 2D boolean CSG, 9-point anchor snapping, instant CPU PNG previews with automated geometry linting, and transactional undo—all in a single lightweight binary.

## Features

- **Declarative Pipe DSL**: Write `circle(40) | subtract(rect(20, 60)) | radial_array(4) | round_corners(4) | fill("#0F172A")` instead of raw path coordinates.
- **Center-Origin `(0, 0)` Workspace**: Symmetry (`radial_array`, `mirror_x`) and centering require zero coordinate math; `export` shifts to `viewBox="0 0 W H"` automatically.
- **Native Beziers + 2D Booleans**: Keeps native `kurbo::BezPath` cubic curves when no booleans are used, and uses `i_overlay` (`0.05` tolerance) for `union`, `subtract`, `intersect`, and `xor`.
- **9-Point Anchor Snapping**: Every shape and `canvas` exposes `center`, `n`, `s`, `e`, `w`, `nw`, `ne`, `sw`, `se` for `align(...)` and `snap(self_anchor, target.anchor, offset=(dx, dy))`.
- **Instant CPU Preview & Linter (`inspect`)**: Renders PNGs in milliseconds via `resvg` + `tiny-skia` (with optional `--debug` grid, bounding boxes, and anchors) and flags `out_of_bounds`, `micro_sliver`, `subpixel_stroke`, `empty_shape`, and `invisible_shape`.
- **Transactional MCP Server (`eval`, `inspect`, `tx`, `export`)**: Stdio JSON-RPC 2.0 server with atomic `eval` and snapshot `begin` / `commit` / `rollback`.

## One-Liner Agent Setup Prompt

Paste this directly into **Claude Code, Cursor, Antigravity, or any MCP-capable AI agent** and it will handle building, installing, configuring MCP, and learning the DSL:

```text
Clone https://github.com/noctenknight/noct2d, run `cargo install --path .`, read its SKILL.md, register `noct2d mcp` as a stdio MCP server, and use the tx -> eval -> inspect -> export loop for all vector logos and UI icons.
```

## Quick Start

### 1. Install Binary
**macOS / Linux (Pre-Built Binary — ~1.7 MB, zero dependencies):**
```bash
curl -fsSL https://raw.githubusercontent.com/noctenknight/noct2d/main/install.sh | sh
```

**Or via Cargo (crates.io):**
```bash
cargo install noct2d
```

**Or from local clone:**
```bash
cargo install --path .
```

### 2. Install `SKILL.md` for Your AI Agent
```bash
mkdir -p ~/.claude/skills/noct2d && curl -fsSL https://raw.githubusercontent.com/noctenknight/noct2d/main/SKILL.md -o ~/.claude/skills/noct2d/SKILL.md
```

### 3. MCP Server Setup (Claude Code / Cursor / Antigravity / Windsurf)
**Zero-install via `npx` (recommended):**
```json
{
  "mcpServers": {
    "noct2d": {
      "command": "npx",
      "args": ["-y", "noct2d", "mcp"]
    }
  }
}
```

**Or using the installed binary directly:**
```json
{
  "mcpServers": {
    "noct2d": {
      "command": "noct2d",
      "args": ["mcp"]
    }
  }
}
```

### CLI Usage
```bash
# Export minified SVG
noct2d export 'canvas(100, 100); logo = circle(42) | subtract(circle(24)) | fill("#0F172A")' --format svg --out logo.svg

# Render PNG preview with debug overlay + lint report
noct2d inspect 'canvas(100, 100); logo = circle(42) | subtract(circle(24)) | fill("#0F172A")' --out preview.png --debug --size 512

# Export vector PDF, React <LogoIcon /> TSX, or multi-size favicon pack
noct2d export 'canvas(100, 100); logo = circle(42) | subtract(circle(24)) | fill("#0F172A")' --format pdf --out logo.pdf
noct2d export 'canvas(100, 100); logo = circle(42) | subtract(circle(24)) | fill("#0F172A")' --format react --out LogoIcon.tsx
noct2d export 'canvas(100, 100); logo = circle(42) | subtract(circle(24)) | fill("#0F172A")' --preset favicon --out ./favicons
```

See [SKILL.md](SKILL.md) for the agent prompt guide and full Pipe DSL reference.

## Geometric Benchmark Chart (Actual Logo vs. `noct2d`)

Below are four iconic geometric marks reconstructed in a few lines of `noct2d` Pipe DSL, compared side-by-side against their reference logos (each exported as clean vector `.svg` and rendered to `512×512` `.png` in ~6–8 ms with `lint: PASS` and `opensight: pass`):

| Logo | Actual Reference | `noct2d` Output | Render Time | Lint & Opensight | Vector Output |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **Target Bullseye** | <img src="assets/ref_target.png" width="110" alt="Target Reference"/> | <img src="assets/bench_target.png" width="110" alt="Target noct2d"/> | `7.79 ms` | `PASS` (0 issues) | [SVG](assets/bench_target.svg) |
| **Mitsubishi Three-Diamond** | <img src="assets/ref_mitsubishi.png" width="110" alt="Mitsubishi Reference"/> | <img src="assets/bench_mitsubishi.png" width="110" alt="Mitsubishi noct2d"/> | `6.46 ms` | `PASS` (0 issues) | [SVG](assets/bench_mitsubishi.svg) |
| **Instagram Camera Glyph** | <img src="assets/ref_instagram.png" width="110" alt="Instagram Reference"/> | <img src="assets/bench_instagram.png" width="110" alt="Instagram noct2d"/> | `8.19 ms` | `PASS` (0 issues) | [SVG](assets/bench_instagram.svg) |
| **Figma 5-Shape Mark** | <img src="assets/ref_figma.png" width="110" alt="Figma Reference"/> | <img src="assets/bench_figma.png" width="110" alt="Figma noct2d"/> | `7.12 ms` | `PASS` (0 issues) | [SVG](assets/bench_figma.svg) |

<details>
<summary>Pipe DSL scripts for all 4 benchmarks</summary>

**Target Bullseye**
```text
canvas(100, 100)
outer = circle(42) | subtract(circle(28)) | fill("#CC0000")
core = circle(14) | fill("#CC0000")
```

**Mitsubishi Three-Diamond**
```text
canvas(100, 100)
diamond = polygon(4, 22) | scale(0.65, 1.0) | translate(0, -22) | radial_array(3) | fill("#E60012")
```

**Instagram Camera Glyph**
```text
canvas(100, 100)
body = rect(78, 78, 22) | subtract(rect(62, 62, 16)) | fill("#E1306C")
lens = circle(19) | subtract(circle(11.5)) | fill("#E1306C")
flash = circle(5) | translate(19, -19) | fill("#E1306C")
```

**Figma 5-Shape Mark**
```text
canvas(100, 100)
tl = rect(26, 26, 13) | union(rect(13, 26) | translate(6.5, 0)) | translate(-13, -26) | fill("#F24E1E")
tr = rect(26, 26, 13) | union(rect(13, 26) | translate(-6.5, 0)) | translate(13, -26) | fill("#FF7262")
ml = rect(26, 26, 13) | union(rect(13, 26) | translate(6.5, 0)) | translate(-13, 0) | fill("#A259FF")
mr = circle(13) | translate(13, 0) | fill("#1ABCFE")
bl = rect(26, 26, 13) | union(rect(13, 13) | translate(6.5, -6.5)) | translate(-13, 26) | fill("#0ACF83")
```

</details>

> **Trademark Notice**: The benchmark examples above are provided strictly for non-commercial technical evaluation and educational demonstration of `noct2d`'s geometric capabilities. All trademarks, logos, and brand names are the property of their respective owners and do not imply endorsement or affiliation.

## Supercharge Your Agent Loop with Opensight

Pairing `noct2d` with **[Opensight](https://github.com/noctenknight/opensight)** gives AI agents a complete automated visual verification and regression-diffing loop:

1. Generate and lint vector geometry in `noct2d` (`eval` → `inspect --overlay` → `export`).
2. Run `opensight inspect logo.png --compare reference.png --brief --json` (or `--compare-last` across iterations) to catch visual regressions, pixel diffs, and layout/contrast issues automatically before shipping.

## Contact & Collaboration

For questions, feedback, or collaboration: **contact@kartikchadra.com**

## License

Apache-2.0 — see [LICENSE](LICENSE) and [NOTICE](NOTICE).
