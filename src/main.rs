use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, ValueEnum};
use netdiagram::{Options, Theme};

/// Render a JSON description of devices and connections as a PNG
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// JSON file, or `-` for standard input
    input: PathBuf,
    /// PNG file to write
    #[arg(short, long, required_unless_present = "check")]
    output: Option<PathBuf>,
    #[arg(long, value_enum, default_value_t = ThemeName::Default)]
    theme: ThemeName,
    /// Output pixels per layout pixel
    #[arg(long, default_value_t = 2.0)]
    scale: f32,
    /// Parse and validate only
    #[arg(long, conflicts_with = "output")]
    check: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum ThemeName {
    Default,
    Dark,
}

fn main() -> ExitCode {
    match run(&Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            match error.downcast::<netdiagram::Error>() {
                Ok(error) => eprintln!("{:?}", miette::Report::new(error)),
                Err(error) => eprintln!("error: {error:#}"),
            }
            ExitCode::FAILURE
        }
    }
}

fn run(cli: &Cli) -> Result<()> {
    let (name, text) = if cli.input.as_os_str() == "-" {
        let mut text = String::new();
        std::io::stdin().read_to_string(&mut text).context("cannot read standard input")?;
        ("<stdin>".to_owned(), text)
    } else {
        let name = cli.input.display().to_string();
        let text =
            std::fs::read_to_string(&cli.input).with_context(|| format!("cannot read {name}"))?;
        (name, text)
    };

    let (diagram, warnings) = netdiagram::load(&name, &text)?;
    for warning in warnings {
        eprintln!("warning: {name}: {warning}");
    }
    if let Some(output) = &cli.output {
        let theme = match cli.theme {
            ThemeName::Default => Theme::light(),
            ThemeName::Dark => Theme::dark(),
        };
        let png = netdiagram::render_png(&diagram, &Options { theme, scale: cli.scale })?;
        std::fs::write(output, png)
            .with_context(|| format!("cannot write {}", output.display()))?;
    }
    Ok(())
}
