---
name: noct2d
description: Use when creating, recreating, or editing a logo, app icon, favicon, monogram, UI icon, or geometric SVG mark, when tracing a simple logo from an image, or when about to hand-write SVG path coordinates.
---

# noct2d: geometric logos and icons

Compose marks from primitives, booleans, symmetry, and anchors in the Pipe DSL, then **look at the render**. Do not hand-write SVG path coordinates for a mark this DSL can build.

## 1. Check the fit first

The DSL has **no text, freeform path, line, arc, gradient, or opacity argument**.

| Need | Do this |
|---|---|
| Arc | ring, then `intersect` with a wedge (Recipe 3) |
| Line | thin `rect` or `capsule`, then `rotate` |
| Triangle | `polygon(3, r)`, points up |
| Bold geometric letter | rects + booleans (Recipe 1) |
| Leaf, petal, lens | `intersect` of two offset circles |
| Teardrop, wing, speech bubble | `circle(20) \| union(rect(20, 20) \| translate(10, -10))` has one sharp corner; then `rotate`, `scale`, `mirror_x` |
| Script or serif lettering, illustration, gradients, photos | not a fit: say so, and use real font outlines or another tool |

If only part of a reference fits, build that part and tell the user what is missing.

## 2. Workflow

1. **Concept.** Start the script with this header, filled in, before the first shape. Concepts differ in *idea*, not styling. Pick the one most specific to the brand that survives at 16px. (Recreating an image? Skip to section 5.)
   ```text
   // Concept A: <main shape> = <what it says about this brand>
   // Concept B: <main shape> = <what it says about this brand>
   // Chosen: <letter>, because <reason>
   ```
2. **Draft** the silhouette in one color. Add color only once the shape works.
3. **Look** at `size=512`, then at `size=16`. Check for unwanted holes, bulges, or nubs at joins; uneven weight; off-center balance; details that vanish at 16px.
4. **Fix and look again** until step 3 finds nothing. Fix lint issues too.
5. **Export**, then report the concept, the sizes you viewed, and any known weakness.

**`lint.ok` is not a quality check.** It catches `out_of_bounds`, `micro_sliver`, `subpixel_stroke`, `empty_shape`, `invisible_shape`, and `empty_scene`. It does not see thin gaps, lumpy joins, or an ugly mark.

### With MCP tools

`tx(action="begin")` → `eval(script=...)` → `inspect(size=512)` → `inspect(size=16)` → `tx(action="commit")` or `tx(action="rollback")` → `export(format="svg", path="logo.svg")`

The scene persists between `eval` calls, and a failed `eval` changes nothing. Start an unrelated design with `clear()`. Add `debug=true` for the grid, bounding boxes, and anchors.

### With the CLI only

The script file is the state; there is no `tx`, so copy the file before a risky change. `-f` is required: a bare filename is parsed as DSL.

```bash
noct2d inspect -f logo.noct -o big.png --size 512 --json
noct2d inspect -f logo.noct -o small.png --size 16
noct2d export -f logo.noct --format svg -o logo.svg      # svg | png | pdf | react
noct2d export -f logo.noct --preset favicon -o favicons  # 16, 32, 180, 512 PNGs
```

## 3. DSL reference

**Coordinates.** `canvas(100, 100)` puts `(0, 0)` in the center and spans `-50..50`. **Negative y is up.** Positive `rotate` is clockwise.

**Syntax.** `name = primitive | modifier | ...`, one statement per line or separated by `;`. Comments use `//`. Modifiers run left to right, and `rotate`, `scale`, mirrors, and flips act around the **canvas** origin, so `rotate | translate` differs from `translate | rotate`.

| Group | Functions |
|---|---|
| Primitives | `circle(r)` `ellipse(rx, ry)` `rect(w, h, r=0)` `polygon(sides, r)` `star(points, outer_r, inner_r)` `capsule(w, h)` |
| Booleans | `union(s)` `subtract(s)` `intersect(s)` `xor(s)`; `s` is a layer name or an inline pipe |
| Transforms | `translate(dx, dy)` `rotate(deg)` `scale(sx, sy)` `flip_x()` `flip_y()` |
| Symmetry | `mirror_x()` adds a left/right copy, `mirror_y()` a top/bottom copy, `radial_array(n)` |
| Corners | `round_corners(r)` `smooth(n)` |
| Placement | `align(anchor)` to the canvas; `snap(self_anchor, target.anchor, offset=(dx, dy))` |
| Style | `fill("#HEX")` `stroke("#HEX", width)`; `"none"` clears |
| Layers | `delete(name)` `clear()` `z_front(name)` `z_back(name)`; reassigning a name keeps its z-order |

Anchors: `center n s e w nw ne sw se`, on any layer or on `canvas`. They use the bounding box.

**Behavior to know**
- Every named shape is a visible layer, black by default. `delete()` helper shapes once they are merged.
- Booleans turn curves into many short line segments. Leave a circle or rounded rect un-booleaned when it can stand alone.
- `round_corners` suits straight-edged shapes. On curves that went through a boolean it can leave nubs, so prefer rounded primitives there.
- PNGs have a white background. SVG is transparent.

## 4. Craft rules

1. On a 100-unit canvas, keep strokes and gaps **at least 5 units** wide (0.8px at 16px). For a crisp favicon, put the main straight edges on multiples of 6.25, which are whole pixels at 16px.
2. Cut holes with `subtract`. Never paint a background-colored shape on top.
3. Overlap parts generously and `union` them into one layer. Edges that only touch leave seams, and tangent joins leave nicks: extend one part at least 3 units past the join.
4. Repeat a few values: one stroke weight, one corner radius, 1–3 colors.
5. Trust your eye over the bounding box: round and pointed shapes need to be slightly larger than square ones to look equal.

## 5. Recreating a logo from an image

1. View the image. List its shapes, symmetry, and layer order, then check the fit (section 1).
2. Read positions and exact colors from the pixels, not by guessing. For a square image `W` pixels wide on a 100-unit canvas: `units = px * 100 / W - 50`, and lengths are `px * 100 / W`. For other shapes, give the canvas the image's aspect ratio.
3. Build it, then compare with `inspect(size=512, overlay="ref.png", opacity=0.35)` (CLI: `--overlay ref.png --opacity 0.35`). Correct the largest mismatch first and repeat.
4. Look once without the overlay, which can hide defects. Then export.

**Worked example.** A 400px signal icon: dot center at `(200, 312)`, radius 40; arcs centered on the dot, one from 104 to 144px, one from 184 to 224px, each 90° wide. Dividing by 4 gives a dot of radius 10 at `(0, 28)` and rings of 26–36 and 46–56. Build it around the origin and translate last: Recipe 3.

## 6. Recipes

### Recipe 1: letterform with a true counter
```text
canvas(100, 100)
stem = rect(16, 76) | translate(-20, 0)
bowl = rect(52, 46, 23) | translate(-2, -15) | union(rect(26, 46) | translate(-15, -15))
bowl = bowl | subtract(rect(40, 16, 8) | translate(-7, -15))
leg = rect(17, 60) | rotate(-32) | translate(10, 20) | intersect(rect(80, 34) | translate(0, 21))
r = stem | union(bowl) | union(leg) | fill("#7C2D12")
delete(stem); delete(bowl); delete(leg)
```

### Recipe 2: overlapping symmetry
```text
canvas(100, 100)
heart = capsule(40, 68) | rotate(-45) | translate(-10, 2) | mirror_x() | fill("#E11D48")
```

### Recipe 3: arcs from rings and a wedge
```text
canvas(100, 100)
wedge = rect(60, 60) | translate(30, -30) | rotate(-45)
outer = circle(56) | subtract(circle(46)) | intersect(wedge)
inner = circle(36) | subtract(circle(26)) | intersect(wedge)
mark = circle(10) | union(inner) | union(outer) | translate(0, 28) | fill("#2563EB")
delete(wedge); delete(outer); delete(inner)
```
