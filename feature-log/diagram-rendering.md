# Diagram Rendering — Research & Design

**Date:** 2026-03-24
**Status:** Research complete, implementation not started

## Context

sysmod needs to render interactive architecture diagrams from catalog data. The inspiration is [Ilograph](https://www.ilograph.com/) — nested zone containers, animated connection highlighting on hover, smooth perspective switching between views. The key constraints:

- **Not a diagramming tool** — catalogs are authored in TOML, not through a GUI
- **Template-driven** — data is materialized against a template to produce a diagram
- **Interactive** — hover, click, animated transitions, perspective switching
- **Exportable** — from the rendered diagram, users can export to SVG/PDF or take it to another tool (Visio, Lucidchart) for further customization

## Recommendation: ELK.js (layout) + Cytoscape.js (rendering)

### Architecture

```
TOML catalog --> sysmod CLI (Rust) --> resolved JSON graph
                                         |
                     +-------------------+-------------------+
                     |                   |                   |
               HTML viewer         Mermaid export       DOT export
            (ELK + Cytoscape)        (.mmd)              (.dot)
```

The Rust CLI resolves the catalog (base + overlay), validates, and emits a JSON representation of the graph. A bundled single-file HTML viewer (similar to how `cargo doc` produces browseable HTML) loads the JSON and renders interactively. No server required — just open in a browser.

**CLI surface:**
- `sysmod view` — generates and opens the HTML viewer in the default browser
- `sysmod export --format html` — produces a standalone HTML file
- `sysmod export --format mermaid` — generates `.mmd` file for Markdown embedding
- `sysmod export --format dot` — generates graphviz DOT for static SVG/PNG
- `sysmod export --format svg` — static SVG (from Cytoscape export or Rust-native SVG generation for CI/headless)

### Why ELK.js

ELK (Eclipse Layout Kernel) is the gold standard for hierarchical, layered layouts with nested groups. Its `layered` algorithm (Sugiyama-style) produces the clean top-to-bottom or left-to-right layouts that architecture diagrams need. It handles compound nodes (nested containers) natively, routes edges to avoid overlaps, and supports port constraints for controlling where connections attach.

- Designed for exactly this problem — hierarchical directed graphs with nested groups
- Mature (decades of development in Eclipse ecosystem)
- JS port (elkjs) is well-maintained, ~500k weekly npm downloads
- EPL-2.0 license — fine for a CLI that generates JSON consumed by a JS viewer

### Why Cytoscape.js

Cytoscape provides first-class compound node support — nodes can have parent nodes, rendered as nested containers. This maps directly to the zone model (a "supabase" zone containing supabase-auth, supabase-db, supabase-storage). It has the `elk` layout extension for integrating ELK.js directly.

- Compound node rendering maps directly to zones containing resources
- Event system (tap, mouseover, mouseout) supports hover-to-highlight-connections
- Animated layout transitions (`cy.layout(...).run()` with animation options)
- Style manipulation for highlighting, filtering, perspective switching
- Built-in SVG/PNG/JPG export
- MIT licensed, very mature, active maintenance

### Ilograph-style interactions via this stack

**Perspective switching:** Filter the graph (show/hide nodes based on perspective config), re-run ELK layout on the visible subgraph, and Cytoscape animates nodes to their new positions with smooth transitions.

**Connection highlighting on hover:** Cytoscape style change triggered by `mouseover` events — highlight the hovered node's connections with animated dashes showing flow direction.

**Nested zone containers:** ELK computes the layout respecting containment, sizes parent nodes to fit children, routes edges cleanly between hierarchy levels. Cytoscape renders compound nodes with styled backgrounds, borders, and labels.

## Template System

Templates are TOML files defining three concerns:

### 1. Layout config (maps to ELK parameters)

```toml
[layout]
algorithm = "layered"
direction = "DOWN"       # or RIGHT, UP, LEFT
spacing = 40
node_size = [160, 60]
```

### 2. Style config (maps to Cytoscape stylesheets)

```toml
[style]
zone_colors = { internet = "#e8e8e8", supabase = "#3ecf8e33", vercel = "#00000011" }
node_shape = "roundrectangle"
connection_style = "bezier"     # or "taxi" (orthogonal), "straight"
highlight_color = "#3b82f6"
```

### 3. Perspective definitions (named filtered views)

```toml
[perspective.default]
title = "Full Infrastructure"
include_zones = "all"
include_connections = "all"

[perspective.data-flow]
title = "Data Flow"
exclude_zones = ["github"]
exclude_actors = true
highlight_protocols = ["postgres-5432"]

[perspective.cicd]
title = "CI/CD Pipeline"
include_zones = ["github"]
include_resources = ["github-repo", "github-actions", "console", "landing", "api"]
```

Templates are files on disk, versionable in git, community-contributable. Ship sensible defaults; let users override. Community packs could provide opinionated styles (e.g., "aws-dark", "minimal-light", "c4-model").

## Alternatives Evaluated

### D3.js — Not recommended

Low-level SVG/Canvas rendering library. No auto-layout (only force-directed, which produces organic blobs — wrong for architecture diagrams). No concept of compound nodes or containers. You would be computing bounding boxes for zone groups, drawing background rects, routing edges around containers. Hundreds of hours to build what ELK + Cytoscape give you. Too low-level — you'd be building a diagramming engine.

### React Flow / Svelte Flow — Not recommended

Designed for editable node-based editors (drag to move, drag to connect). No built-in layout — you'd need ELK anyway. Optimized for the wrong interaction model (diagram editor vs. interactive document). Adds React as a dependency for a CLI-generated HTML file. Complexity without solving the core problems.

### GoJS — Eliminated on licensing

Best visual results with least effort. Excellent built-in hierarchical layout, first-class group support, best-in-class interaction. But $2,995+ per developer for redistribution. Commercial license is a non-starter for an open-source CLI tool.

### JointJS / Rappid — Not recommended

Open-source JointJS (MPL-2.0) is less capable than Cytoscape for compound nodes. The good stuff (better layout, interaction, export) is in commercial Rappid (~$5k/year). Cytoscape does everything JointJS does and more, with better licensing.

### Mermaid — Useful as export target only

No interactivity (static SVG output). Layout quality degrades at catalog scale (30+ resources produce cluttered diagrams). Useful as a secondary export format for embedding in docs/wikis, not as the primary rendering engine.

### Sigma.js — Wrong scale

WebGL-based, designed for thousands of nodes. Overkill and wrong visual style for 20-50 node architecture diagrams.

### Pure Rust / WASM — Not recommended

Would mean reimplementing what ELK + Cytoscape already do well. No Rust ELK bindings exist. Calling elkjs from WASM means JavaScript calling JavaScript through Rust. Interesting technically, wrong pragmatically.

### Graphviz (DOT) — Useful as static export only

Mature layout algorithms, but output is static with no interactive behaviors. Visual style ceiling is "academic paper figure." Useful as a static export target alongside Mermaid. The Rust CLI can use petgraph internally for graph operations and emit DOT format.

## Rust-Side Internals

- **petgraph** — use as the internal graph representation for validation, cycle detection, reachability analysis
- **`svg` crate** — viable for static SVG export from Rust directly (headless/CI environments without a browser)
- **JSON intermediate format** — the canonical generator interface; all output formats (HTML viewer, Mermaid, DOT, SVG) consume the same resolved JSON model

## Excalidraw as Intermediate Authoring Layer

Excalidraw is not just an export target — it serves as an **intermediate authoring layer** in a round-trip workflow. The catalog owns the structured data; the `.excalidraw` file captures human presentation choices and annotations.

### Workflow

```
catalog (TOML)  ──→  sysmod generate  ──→  .excalidraw (generated)
                                                │
                                           user edits in Excalidraw
                                          (notes, layout tweaks,
                                           decorations, emphasis)
                                                │
                                          .excalidraw (customized)
                                           ╱              ╲
                              re-import into          Excalidraw's own
                              interactive viewer      export (PNG, SVG, etc.)
```

1. `sysmod` generates `.excalidraw` files from catalog data + template/preset (layout computed via ELK, then mapped to Excalidraw elements with absolute positions)
2. User opens in Excalidraw (web, desktop, or VS Code extension) and customizes — adds text notes, callout annotations, visual decorations, adjusts layout positions, adds emphasis
3. From there, two paths:
   - Export directly from Excalidraw (PNG, SVG, etc.) for documents/presentations
   - Re-import back into sysmod's interactive viewer/renderer — round-trip

### Format Mapping

The `.excalidraw` format is plain JSON, fully generatable from Rust:

| Catalog concept | Excalidraw element |
|---|---|
| Zone | `frame` element with `children` array |
| Resource / Actor | `rectangle` element with label text |
| Connection | `arrow` element with `startBinding`/`endBinding` referencing element IDs |
| Nested zones | Nested `frame` elements or `groupIds` hierarchy |
| Metadata | `customData` field on any element |

Key properties: every element has `x`, `y`, `width`, `height` (manual positioning — no auto-layout in the format), styling (`strokeColor`, `backgroundColor`, `fillStyle`, `strokeStyle`, `roughness`), and a `customData` record for arbitrary metadata.

### Managed vs. User-Owned Elements

The round-trip requires distinguishing **sysmod-managed elements** (generated from catalog, safe to regenerate) from **user-owned elements** (annotations, decorations — must survive regeneration).

Convention: sysmod-managed elements carry a `customData` tag:

```json
{
  "type": "rectangle",
  "id": "resource-api",
  "customData": {
    "sysmod": {
      "entity": "resources.api",
      "managed": true
    }
  }
}
```

On re-generate from an updated catalog:
- **Managed elements** (`sysmod.managed: true`) are updated or removed to match the current catalog state. Positions are preserved from the existing file if the element still exists; new elements get ELK-computed positions.
- **User-owned elements** (no `sysmod` tag, or `managed: false`) are left untouched — annotations, sticky notes, freehand drawings, decorative elements all survive.
- **Deleted catalog entities** — the corresponding managed element is removed, but any user-owned elements that were visually near it remain (orphaned annotations are the user's problem to clean up).

### What Excalidraw Supports

- **Frames** — first-class container element with `children` array. Maps to zones.
- **Arrow bindings** — arrows bind to elements by ID with fixed-point anchors (`[0.5, 0]` = top center). Supports elbowed (orthogonal) routing.
- **Labels on arrows** — connection descriptions render as arrow labels.
- **Groups** — `groupIds` array supports nested group hierarchies.
- **Styling** — `strokeColor`, `backgroundColor`, `fillStyle` (hachure, cross-hatch, solid, zigzag), `roughness` (hand-drawn vs. clean), `strokeStyle` (solid, dashed, dotted).
- **`customData`** — arbitrary key-value record on every element, opaque to Excalidraw, perfect for sysmod metadata.

### What Excalidraw Does Not Support

- **No auto-layout** — all positioning is absolute `x, y`. Layout must be computed before generation (ELK).
- **No interactivity beyond the editor** — hover highlighting, perspective switching, animated transitions are not part of the format. Those belong to the Cytoscape-based interactive viewer.
- **No headless renderer** — rendering to SVG/PNG requires a browser environment. Static export from Rust would use the `svg` crate or graphviz, not Excalidraw.

## Deferred

- **Visio/Lucidchart native export** — proprietary formats, painful to implement. SVG import covers this use case in practice. Only build `.vsdx` export if someone specifically asks.
- **WASM viewer** — if there is later demand for "no JS dependencies," could compile layout logic to WASM. Not worth the complexity now.
- **Server-based viewer** — the single-file HTML approach is sufficient. A dev server with hot-reload could be added later for template development workflows.
