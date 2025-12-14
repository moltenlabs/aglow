//! Ember CLI - Render Markdown in the terminal.

use clap::Parser;
use aglow::{render_with_theme, Theme};
use std::fs;
use std::io::{self, Read};

#[derive(Parser)]
#[command(name = "ember")]
#[command(about = "Render Markdown beautifully in the terminal 🔥")]
#[command(version)]
struct Cli {
    /// Markdown file to render (use - for stdin)
    #[arg(default_value = "-")]
    file: String,

    /// Theme (dark, light, molten)
    #[arg(short, long, default_value = "dark")]
    theme: String,

    /// Width for wrapping
    #[arg(short, long, default_value = "80")]
    width: usize,
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    // Read markdown
    let markdown = if cli.file == "-" {
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer)?;
        buffer
    } else {
        fs::read_to_string(&cli.file)?
    };

    // Select theme
    let mut theme = match cli.theme.to_lowercase().as_str() {
        "light" => Theme::light(),
        "molten" => Theme::molten(),
        _ => Theme::dark(),
    };

    theme = theme.width(cli.width);

    // Render and print
    let rendered = render_with_theme(&markdown, &theme);
    println!("{}", rendered);

    Ok(())
}
