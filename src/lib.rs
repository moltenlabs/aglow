//! # Ember
//!
//! Render Markdown beautifully in the terminal.
//!
//! Ember is the Rust equivalent of [glow](https://github.com/charmbracelet/glow)
//! from Charmbracelet. It renders Markdown with syntax highlighting and styling.
//!
//! ## Quick Start
//!
//! ```rust
//! use ember::render;
//!
//! let markdown = "# Hello\n\nThis is **bold** and *italic*.";
//! let rendered = render(markdown);
//! println!("{}", rendered);
//! ```

#![warn(missing_docs)]
#![warn(clippy::all)]
#![deny(unsafe_code)]

mod renderer;
mod theme;

pub use renderer::{render, render_with_theme, MarkdownRenderer};
pub use theme::{Theme, ThemeColors};

/// Prelude for convenient imports.
pub mod prelude {
    pub use crate::{render, render_with_theme, MarkdownRenderer, Theme, ThemeColors};
}
