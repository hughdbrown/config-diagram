//! Any text is either rejected with a printable error or can be drawn.
#![no_main]

use libfuzzer_sys::fuzz_target;
use netdiagram::{Theme, load, render_svg};

fuzz_target!(|text: &str| {
    match load("fuzz", text) {
        Ok((diagram, _)) => drop(render_svg(&diagram, &Theme::dark())),
        // The report slices the source text at the error position.
        Err(error) => drop(format!("{:?}", miette::Report::new(error))),
    }
});
