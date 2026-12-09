---
name: noct2d
description: Design and recreate crisp 2D vector logos and UI icons using noct2d's Pipe DSL, CPU preview with reference overlay, geometry linter, transactional MCP, and multi-format exports.
---

# noct2d — Agent Vector Design Skill

Never write raw `<svg>` Bezier coordinates (`M 142.3 88.1 C ...`) blindfolded. Use `noct2d` to compose geometric primitives, 2D booleans, symmetry, and anchor snapping.

## 1. Mandatory Agent Loop
1. `tx(action="begin")` — checkpoint before every design pass or risky edit.
2. `eval(script=...)` — write or update named layers in Pipe DSL.
3. `inspect(size=512, debug=true)` — view the rendered PNG + grid/anchors and read `lint`.
4. Fix all `lint` issues (`out_of_bounds`, `micro_sliver`, `subpixel_stroke`, `empty_shape`, `invisible_shape`) and visual balance defects.
5. `tx(action="commit")` when clean, or `tx(action="rollback")` to revert instantly.
6. `export(...)` — output minified `"svg"`, `"png"`, vector `"pdf"`, `"react"` (`<LogoIcon />`), or `preset="favicon"` (`16/32/180/512`).

## 2. Pipe DSL Cheat Sheet
- **Canvas (center-origin `(0, 0)`)**: `canvas(100, 100)` spans `-50..50` on X and Y.
- **Primitives**: `circle(r)`, `ellipse(rx, ry)`, `rect(w, h, r=0)`, `polygon(sides, r)`, `star(points, outer_r, inner_r)`, `capsule(w, h)` / `pill(w, h)`.
- **Booleans (`i_overlay`, 0.05 tolerance)**: `subtract(shape)`, `union(shape)`, `intersect(shape)`, `xor(shape)`. Shapes without booleans keep native cubic Beziers.
- **Transforms & Symmetry**: `translate(dx, dy)`, `rotate(deg)`, `scale(sx, sy?)`, `mirror_x()`, `mirror_y()`, `flip_x()`, `flip_y()`, `radial_array(n)`, `round_corners(r)`, `smooth(n)`.
- **9-Point Anchors**: `center`, `n`, `s`, `e`, `w`, `nw`, `ne`, `sw`, `se` on any shape or `canvas`.
  - `align(anchor)` aligns shape to `canvas.<anchor>`.
  - `snap(self_anchor, target.anchor, offset=(dx, dy))` snaps relative to any shape or `canvas`.
- **Styling & Z-Order**: `fill("#HEX")` (`"none"` to clear), `stroke("#HEX", width)`. Re-assigning `base = base | ...` **preserves z-order**; use `z_front(name)` / `z_back(name)` to reorder, `delete(name)` / `clear()` to remove.

## 3. Five Golden Rules of Logo Craft
1. **Think Center-Origin**: Build around `(0, 0)` so `circle(40)`, `mirror_x()`, and `radial_array(n)` need zero coordinate math.
2. **Carve True Negative Space**: Always use `subtract(...)` for cutouts/holes—never fake holes with white or background-colored shapes.
3. **Design for 16×16 Favicons**: On a `100×100` canvas, keep strokes and negative-space gaps `>= 4` units wide so they stay legible at `16×16`.
4. **Fillet After Booleans**: Apply `round_corners(r)` *after* `subtract`/`union`/`radial_array` to soften harsh boolean intersections cleanly.
5. **Keep Palettes Tight**: Stick to 1–3 deliberate hex colors and consistent stroke/corner radii across the mark.

## 4. "Copy Any Logo from an Image" Protocol (5 Steps)
1. **Decompose**: Break the reference into primitives, booleans (`subtract`/`union`), and symmetry (`radial_array`, `mirror_x`).
2. **Sample Colors**: Extract exact hex fills/strokes from the target image.
3. **Overlay & Align**: Run `inspect(size=512, debug=true, overlay="ref.png", opacity=0.35)` and tune dimensions/radii/snaps over 2–3 `tx` iterations until primitives lock onto the ghosted reference.
4. **Verify Clean**: Run `inspect(size=512, debug=false)` without overlay; confirm `lint.ok == true` and crisp silhouette at `16×16`.
5. **Export**: Deliver production artifacts (`svg`, `pdf`, `react`, `preset="favicon"`).

## 5. Copy-Paste Recipes

### Recipe 1: Negative-Space Turbine Mark
```text
canvas(100, 100)
ring = circle(42) | subtract(circle(24)) | fill("#0F172A")
spokes = rect(7, 22) | translate(0, -32) | radial_array(6) | round_corners(2) | fill("#38BDF8")
core = circle(10) | snap(center, canvas.center) | fill("#38BDF8")
```

### Recipe 2: Geometric Monogram Emblem
```text
canvas(100, 100)
frame = polygon(6, 44) | subtract(polygon(6, 30)) | round_corners(3) | fill("#1E293B")
bar = rect(10, 44, 3) | rotate(30) | fill("#F59E0B")
```

### Recipe 3: Minimalist App Icon with Badge
```text
canvas(64, 64)
body = rect(44, 44, 12) | subtract(circle(10)) | fill("#111827")
badge = circle(7) | snap(center, body.ne, offset=(-2, 2)) | fill("#EF4444")
```
