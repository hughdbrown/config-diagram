Prompt: Rust DSL and renderer for device and network diagrams (PNG)
Copy everything below the line into your coding LLM. I wrote it from your description without calling any tools. I haven't seen the example image or the two skills, so the prompt tells the LLM how to handle both being unreachable.

# Role and skills
You are a senior Rust developer. Use the /hdb-rust-developer skill and the ponytail:ponytail skill for conventions, workflow and style. If either skill is unavailable, say so in one line and continue with idiomatic Rust (2021 edition or later, cargo fmt, cargo clippy -D warnings, no unsafe).

# Reference image
The example diagram is at /Users/hughbrown/Downloads/lenovo-connection-setup.png.

Try to open and inspect it first. Use it to infer the visual style: node shapes, icons or labels, line styles, connection labels, and layout.

If you cannot reach the file, say so explicitly, then continue. Do not stop and do not invent details about the image. Use the visual spec below, which is a reasonable default for a "connection setup" diagram: boxes for devices, labeled lines for links, and port labels at the line ends.

Keep the style in one Theme struct so it is easy to retune once the image can be compared.

# Goal
Build a CLI application, netdiagram, in Rust. It reads a small text language that describes computers, devices and the connections between them. It renders the description as a PNG.

``` text
netdiagram input.nd -o output.png [--theme default|dark] [--scale 2]
netdiagram - < input.nd -o out.png     # stdin support
netdiagram --check input.nd            # parse and validate only
```

# Language design
The language is line-oriented, with # comments. It has no nesting beyond optional groups. Keep the grammar tiny and document it in GRAMMAR.md as EBNF.

Declarations have the form kind id "Description"? { key: value, ... }?.

``` text
# devices
laptop   lenovo   "Lenovo ThinkPad X1"   { os: "Windows 11" }
monitor  mon1     "Dell U2723QE"
dock     dock1    "Thunderbolt 4 Dock"
router   rt1      "Home Router"          { ip: 192.168.1.1 }
switch   sw1
server   nas      "Synology NAS"
phone    pixel
internet cloud

# connections: <endpoint> <-> <endpoint> : <type> "label"?
lenovo.usbc1 <-> dock1.tb        : thunderbolt "40 Gbps"
dock1.hdmi   --> mon1.hdmi1     : hdmi
lenovo.wifi  ~~  rt1             : wifi "5 GHz"
rt1.wan      <-> cloud           : ethernet
sw1.p1       --  nas.eth0        : ethernet "1 GbE"

group "Desk" { lenovo, dock1, mon1 }
```

# Rules

Known kinds: computer, laptop, desktop, server, router, switch, firewall, phone, tablet, monitor, dock, printer, storage, internet, device (generic).

Unknown kinds fall back to device with a warning. They are not an error.

Identification: a node is identified by its id, which is an identifier matching [A-Za-z_][A-Za-z0-9_-]*. Its optional quoted description is the display label. If there is no description, the label is the id.

Implicit nodes: an id used in a connection but never declared is created as a generic device, with a warning.

Endpoints: node or node.port. A port is a free-form label, drawn at the line end.

Connection operators:
<-> is a bidirectional arrow.
--> is a directed arrow.
-- is a plain line.
~~ is a wireless, dashed line.

Connection types: ethernet, wifi, usb, usbc, thunderbolt, hdmi, displayport, vga, serial, bluetooth, fiber, power, other. Each type gets a distinct color and dash style. Unknown types are accepted as other with the text shown as the label.

Properties: { key: value }. Values are bare words, numbers, or quoted strings. Show ip, os and speed as small secondary text in the node. Keep other keys in the AST and ignore them when rendering.

Groups: group "Title" { id, id } draws a labeled rounded rectangle around the members.

Parse errors must carry line and column. Show the source line with a caret, using miette or ariadne.

# Parser
Prefer a simple hand-written, line-based parser, or winnow/nom if it stays under about 300 lines. Do not use a heavy parser generator.

Produce an AST, Diagram { nodes, edges, groups }.

Validate it separately: duplicate ids, empty groups, and self-loops (warn only).

Unit-test the parser with #[test] cases and add snapshot tests with insta.

# Layout
Use the petgraph crate for the graph.

Implement a simple, deterministic layered layout:

Rank nodes by BFS depth from the nodes with the highest degree.

Space the layers evenly, and order nodes within a layer to reduce crossings (a barycenter heuristic is enough).

Place grouped nodes adjacent to each other.

Use a fixed node size, about 160×90 px, with generous margins.

Draw parallel edges between the same pair of nodes with a perpendicular offset.

Route edges as straight lines, or as orthogonal polylines if that is cheap.

The same input must always produce the same output.

# Rendering
Choose one of these approaches and justify the choice in a short comment in README.md:

A (preferred): generate SVG with the svg crate, then rasterize it with resvg, usvg and tiny-skia. Save the PNG with tiny-skia's save_png or the png crate. For text, load the fonts with fontdb and bundle one open font (for example DejaVu Sans or Inter, OFL licensed) with include_bytes!. This gives portable output with no system-font dependency.

B: draw directly with tiny-skia and ab_glyph or cosmic-text.

Visual spec (the fallback if the reference image is unreachable):

White background, or a dark theme when --theme dark is given.

Nodes are rounded rectangles with a simple icon per kind. Use vector shapes you draw yourself, such as a laptop outline or a monitor with a stand. Show the label in bold and the properties in small gray text.

Edges:

They run from the node border, not the node center.

They use the type color and dash style.

They carry arrowheads according to the operator.

The connection label sits at the midpoint on a white pill background.

Port labels sit near each end.

Draw a legend of the connection types actually used in the bottom-right corner.

The canvas auto-sizes to the content plus a 40 px margin. --scale sets the pixel ratio, default 2.

# Project structure
``` text
netdiagram/
  Cargo.toml
  README.md  GRAMMAR.md
  examples/lenovo-connection-setup.nd   # recreates the reference image as closely as possible
  src/
    main.rs        # clap CLI
    lib.rs
    ast.rs
    parser.rs
    validate.rs
    layout.rs
    theme.rs
    render/{mod.rs, svg.rs, icons.rs}
    error.rs       # thiserror + miette
  tests/           # insta snapshots, plus a PNG smoke test
  assets/fonts/
```

# Crates

- clap (derive)
- thiserror
- miette
- petgraph
- svg
- resvg, usvg, tiny-skia
- fontdb
- insta (dev)
- anyhow for main only

Keep dependencies minimal and pin the versions.

# Quality requirements
Keep the library separate from the CLI, so render_str(&str, &Options) -> Result<Vec<u8>> is public.

Write no unwrap or expect outside tests.

Use cargo fmt and cargo clippy -- -D warnings, and make sure cargo test passes.

The PNG smoke test must check three things: the file is a valid PNG, its dimensions are above zero, and it is not all-white.

Build examples/lenovo-connection-setup.nd from the reference image, if you can read it. Otherwise write a plausible laptop, dock, monitor, router and cloud setup. Render it to examples/lenovo-connection-setup.png.

# Workflow
Check the skills and the reference image, and state what you could and couldn't access.

Propose the final grammar in a short plan. Then implement in this order: AST and parser with tests, then validation, then layout, then SVG and PNG rendering, then the CLI, then the docs.

Run the build, tests and clippy after each stage.

Finish with a summary covering what was built, the known limitations, and where the rendered output differs from the reference image.
