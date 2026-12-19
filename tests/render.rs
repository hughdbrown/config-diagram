use netdiagram::{Error, Options, Theme, load, render_str, render_svg};
use resvg::tiny_skia::Pixmap;

const LENOVO: &str = include_str!("../examples/lenovo-connection-setup.json");
const HOME: &str = include_str!("../examples/home-network-with-thunderbolt-desk.json");

#[test]
fn ast_snapshot() {
    insta::assert_debug_snapshot!(load("home-network-with-thunderbolt-desk.json", HOME).unwrap());
}

#[test]
fn svg_snapshot() {
    let (diagram, _) = load("lenovo.json", LENOVO).unwrap();
    insta::assert_snapshot!(render_svg(&diagram, &Theme::dark()));
}

#[test]
fn error_report_shows_the_line_and_a_caret() {
    let error =
        load("bad.json", "{\n  \"nodes\": [\n    { \"id\": \"a\", \"knd\": \"laptop\" }\n  ]\n}\n")
            .unwrap_err();
    let mut report = String::new();
    miette::GraphicalReportHandler::new_themed(miette::GraphicalTheme::unicode_nocolor())
        .render_report(&mut report, &error)
        .unwrap();
    insta::assert_snapshot!(report);
}

#[test]
fn png_is_valid_and_not_blank() {
    for text in [LENOVO, HOME] {
        let png = render_str(text, &Options::default()).unwrap();
        let image = Pixmap::decode_png(&png).unwrap();
        assert!(image.width() > 0 && image.height() > 0);
        assert!(image.pixels().iter().any(|p| (p.red(), p.green(), p.blue()) != (255, 255, 255)));
    }
}

#[test]
fn rendering_is_deterministic_and_scales() {
    let render = |scale| render_str(HOME, &Options { scale, ..Options::default() }).unwrap();
    assert_eq!(render(1.0), render(1.0));
    let (one, two) = (render(1.0), render(2.0));
    let width = |png: &[u8]| Pixmap::decode_png(png).unwrap().width();
    assert_eq!(width(&two), 2 * width(&one));
}

#[test]
fn unusable_scales_are_errors() {
    for scale in [0.0, -1.0, f32::NAN, f32::INFINITY, 1e6] {
        let result = render_str(
            r#"{"nodes": [{"id": "a", "kind": "laptop"}]}"#,
            &Options { scale, ..Options::default() },
        );
        assert!(matches!(result, Err(Error::ImageSize { .. })), "{scale}");
    }
}

#[test]
fn markup_and_control_characters_in_text_are_harmless() {
    let json = r#"{
        "title": "<T> & 'co'\nnext \u0001\uffff",
        "nodes": [{"id": "a", "kind": "laptop", "description": "<b> & \"c\"", "properties": {"os": "</text>"}}],
        "connections": [{"from": "a.<p>", "to": "b", "type": "usb", "label": "1 < 2\u0000"}]
    }"#;
    assert!(render_str(json, &Options::default()).is_ok());
}

#[test]
fn empty_input_renders_a_blank_canvas() {
    assert!(render_str("{}", &Options::default()).is_ok());
}

#[test]
fn every_example_loads_without_warnings() {
    let mut count = 0;
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/examples")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "json") {
            let (_, warnings) = load("example", &std::fs::read_to_string(&path).unwrap()).unwrap();
            assert!(warnings.is_empty(), "{path:?}: {warnings:?}");
            count += 1;
        }
    }
    assert!(count > 0);
}
