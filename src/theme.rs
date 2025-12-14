//! Markdown rendering themes.

use glyphs::Color;

/// Colors for markdown rendering.
#[derive(Debug, Clone)]
pub struct ThemeColors {
    /// Heading color.
    pub heading: Color,
    /// Bold text color.
    pub bold: Color,
    /// Italic text color.
    pub italic: Color,
    /// Code color.
    pub code: Color,
    /// Code block background.
    pub code_bg: Color,
    /// Link color.
    pub link: Color,
    /// Blockquote color.
    pub quote: Color,
    /// List bullet color.
    pub bullet: Color,
    /// Horizontal rule color.
    pub rule: Color,
    /// Normal text color.
    pub text: Color,
}

impl Default for ThemeColors {
    fn default() -> Self {
        Self {
            heading: Color::from_hex("#F97316"),    // Molten orange
            bold: Color::from_hex("#FAFAFA"),       // White
            italic: Color::from_hex("#A1A1AA"),     // Gray
            code: Color::from_hex("#10B981"),       // Green
            code_bg: Color::from_hex("#18181B"),    // Dark
            link: Color::from_hex("#3B82F6"),       // Blue
            quote: Color::from_hex("#71717A"),      // Dim
            bullet: Color::from_hex("#7C3AED"),     // Purple
            rule: Color::from_hex("#3F3F46"),       // Border
            text: Color::from_hex("#E4E4E7"),       // Light gray
        }
    }
}

/// A rendering theme.
#[derive(Debug, Clone)]
pub struct Theme {
    /// Color scheme.
    pub colors: ThemeColors,
    /// Width for wrapping.
    pub width: usize,
    /// Indent for nested content.
    pub indent: usize,
    /// Show code block borders.
    pub code_borders: bool,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            colors: ThemeColors::default(),
            width: 80,
            indent: 2,
            code_borders: true,
        }
    }
}

impl Theme {
    /// Create a new theme.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set width.
    #[must_use]
    pub fn width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }

    /// Set colors.
    #[must_use]
    pub fn colors(mut self, colors: ThemeColors) -> Self {
        self.colors = colors;
        self
    }

    /// Dark theme (default).
    pub fn dark() -> Self {
        Self::default()
    }

    /// Light theme.
    pub fn light() -> Self {
        Self {
            colors: ThemeColors {
                heading: Color::from_hex("#EA580C"),
                bold: Color::from_hex("#0A0A0A"),
                italic: Color::from_hex("#525252"),
                code: Color::from_hex("#059669"),
                code_bg: Color::from_hex("#F4F4F5"),
                link: Color::from_hex("#2563EB"),
                quote: Color::from_hex("#71717A"),
                bullet: Color::from_hex("#7C3AED"),
                rule: Color::from_hex("#D4D4D8"),
                text: Color::from_hex("#18181B"),
            },
            ..Default::default()
        }
    }

    /// Molten brand theme.
    pub fn molten() -> Self {
        Self {
            colors: ThemeColors {
                heading: Color::from_hex("#F97316"),
                bold: Color::from_hex("#FAFAFA"),
                italic: Color::from_hex("#FB923C"),
                code: Color::from_hex("#7C3AED"),
                code_bg: Color::from_hex("#0F0F1A"),
                link: Color::from_hex("#F97316"),
                quote: Color::from_hex("#71717A"),
                bullet: Color::from_hex("#F97316"),
                rule: Color::from_hex("#F97316"),
                text: Color::from_hex("#E4E4E7"),
            },
            ..Default::default()
        }
    }
}
