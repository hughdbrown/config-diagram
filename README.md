# netdiagram

Turns a JSON description of devices and their connections into a PNG.

[<img src="docs/video/netdiagram.jpg" width="640" alt="Play: netdiagram in 22 seconds. A JSON file on the left, the network diagram it produces on the right">](https://github.com/hughdbrown/hughdbrown.github.io/blob/main/static/video/netdiagram.mp4)

**[Watch the video](https://github.com/hughdbrown/hughdbrown.github.io/blob/main/static/video/netdiagram.mp4)** (22 seconds, with sound)

```text
netdiagram input.json -o output.png [--theme default|dark] [--scale 2]
netdiagram - < input.json -o out.png     # standard input
netdiagram --check input.json            # parse and validate only
```

`just examples` renders every `examples/NAME.json` to `examples/NAME.png`. The PNGs are not in git;
`just clean` deletes them along with the Rust build artifacts.

## Input

```json
{
  "title": "My desk",
  "nodes": [
    { "id": "lenovo", "kind": "laptop", "description": "ThinkPad X1", "properties": { "os": "Windows 11" } },
    { "id": "mon1", "kind": "monitor" }
  ],
  "connections": [
    { "from": "lenovo.usbc1", "to": "mon1.usbc", "op": "-->", "type": "usbc", "label": "90 W" }
  ],
  "groups": [{ "title": "Desk", "members": ["lenovo", "mon1"] }]
}
```

Every top-level key is optional. Misspelled keys are errors.

**Nodes**

- `id` (required): any text without a `.`.
- `kind` (required): computer, laptop, desktop, server, router, switch, firewall, phone, tablet,
  monitor, dock, printer, storage, internet or device. Any other kind becomes `device`, with a
  warning.
- `description`: the text in the node; the id is used without one. `\n` starts a new line. The
  first line is bold.
- `properties`: text values. `os`, `ip` and `speed` are shown; others are ignored.

**Connections**

- `from`, `to` (required): `"node"` or `"node.port"`. An undeclared node becomes a generic device,
  with a warning.
- `op`: `"--"` plain line (the default), `"-->"` arrow at `to`, `"<->"` arrows at both ends,
  `"~~"` dashed (wireless).
- `type`: ethernet, wifi, usb, usbc, thunderbolt, hdmi, displayport, vga, serial, bluetooth, fiber,
  power or other (the default). Any other type is drawn as `other` and shown in the label.
- `label`: text on the line.

**Groups** need a `title` and at least one entry in `members`.

Duplicate ids and empty groups are errors. A node connected to itself or in two groups gives a
warning.

## Library

```rust
let png: Vec<u8> = netdiagram::render_str(json, &netdiagram::Options::default())?;
```

`load` also returns the warnings; `render_svg` gives the SVG.

## Layout

The best-connected node is the starting point, and every other node is placed by its distance from
it. A node in `from` goes above a hub in `to`, and the other way round. Swap `from` and `to` to move a
node. Nodes are 160x90 and grow only when their content does not fit.

## Rendering: SVG, then resvg

The diagram is built as SVG with the `svg` crate and rasterized with `resvg`. SVG gives text
shaping, dashes and rounded shapes without custom drawing code, can be compared as text in tests,
and scales to any `--scale`. Text uses only the bundled DejaVu Sans fonts
([licence](assets/fonts/LICENSE)), so the result does not depend on installed fonts.

`usvg`, `tiny-skia` and `fontdb` are used through `resvg`'s re-exports, so their versions always
match. All colours and text sizes are in `src/theme.rs`.

## Development

`just` lists the recipes for linting, testing, building and installing. `just fuzz 300` fuzzes each
target in `fuzz/` for 300 seconds; it needs `cargo-fuzz`.

GitHub Actions and GitLab CI lint and test every change. To release, set the version in
`Cargo.toml`, then push a matching tag such as `v0.1.0`.

## Limitations

- Characters missing from DejaVu Sans, such as Chinese, Japanese, Korean and most emoji, are not
  drawn.
- Nodes without connections share one row, so a long list of them makes a wide image.
- Groups stand side by side in the order they are declared.
- An image side is limited to 16384 pixels.
