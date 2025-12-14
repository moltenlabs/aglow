//! Markdown renderer.

use crate::theme::Theme;
use glyphs::style;
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

/// Render markdown to styled terminal output.
pub fn render(markdown: &str) -> String {
    render_with_theme(markdown, &Theme::default())
}

/// Render markdown with a custom theme.
pub fn render_with_theme(markdown: &str, theme: &Theme) -> String {
    let renderer = MarkdownRenderer::new(theme.clone());
    renderer.render(markdown)
}

/// Markdown renderer with configurable theme.
pub struct MarkdownRenderer {
    theme: Theme,
}

impl MarkdownRenderer {
    /// Create a new renderer.
    pub fn new(theme: Theme) -> Self {
        Self { theme }
    }

    /// Render markdown to styled string.
    pub fn render(&self, markdown: &str) -> String {
        let parser = Parser::new(markdown);
        let mut output = String::new();
        let mut in_code_block = false;
        let mut code_block_content = String::new();
        let mut in_heading = false;
        let mut heading_level = 0;
        let mut heading_content = String::new();
        let mut in_emphasis = false;
        let mut in_strong = false;
        let mut in_link = false;
        let mut in_blockquote = false;
        let mut list_depth: usize = 0;

        for event in parser {
            match event {
                Event::Start(tag) => match tag {
                    Tag::Heading { level, .. } => {
                        in_heading = true;
                        heading_level = match level {
                            HeadingLevel::H1 => 1,
                            HeadingLevel::H2 => 2,
                            HeadingLevel::H3 => 3,
                            HeadingLevel::H4 => 4,
                            HeadingLevel::H5 => 5,
                            HeadingLevel::H6 => 6,
                        };
                        heading_content.clear();
                    }
                    Tag::Paragraph => {
                        if !output.is_empty() && !output.ends_with('\n') {
                            output.push('\n');
                        }
                    }
                    Tag::CodeBlock(_) => {
                        in_code_block = true;
                        code_block_content.clear();
                    }
                    Tag::Emphasis => {
                        in_emphasis = true;
                    }
                    Tag::Strong => {
                        in_strong = true;
                    }
                    Tag::Link { .. } => {
                        in_link = true;
                    }
                    Tag::BlockQuote => {
                        in_blockquote = true;
                    }
                    Tag::List(_) => {
                        list_depth += 1;
                    }
                    Tag::Item => {
                        let indent = "  ".repeat(list_depth.saturating_sub(1));
                        output.push_str(&indent);
                        output.push_str(&style("• ").fg(self.theme.colors.bullet).to_string());
                    }
                    _ => {}
                },
                Event::End(tag) => match tag {
                    TagEnd::Heading(_) => {
                        in_heading = false;
                        let prefix = "#".repeat(heading_level);
                        let styled = style(format!("{} {}", prefix, heading_content.trim()))
                            .fg(self.theme.colors.heading)
                            .bold()
                            .to_string();
                        output.push_str(&styled);
                        output.push_str("\n\n");
                        heading_content.clear();
                    }
                    TagEnd::Paragraph => {
                        output.push_str("\n\n");
                    }
                    TagEnd::CodeBlock => {
                        in_code_block = false;
                        if self.theme.code_borders {
                            output.push_str(&style("┌").fg(self.theme.colors.rule).to_string());
                            output.push_str(
                                &style("─".repeat(self.theme.width - 2))
                                    .fg(self.theme.colors.rule)
                                    .to_string(),
                            );
                            output.push_str(&style("┐\n").fg(self.theme.colors.rule).to_string());
                        }

                        for line in code_block_content.lines() {
                            if self.theme.code_borders {
                                output.push_str(&style("│ ").fg(self.theme.colors.rule).to_string());
                            }
                            output.push_str(&style(line).fg(self.theme.colors.code).to_string());
                            if self.theme.code_borders {
                                let padding = self.theme.width.saturating_sub(line.len() + 4);
                                output.push_str(&" ".repeat(padding));
                                output.push_str(&style(" │").fg(self.theme.colors.rule).to_string());
                            }
                            output.push('\n');
                        }

                        if self.theme.code_borders {
                            output.push_str(&style("└").fg(self.theme.colors.rule).to_string());
                            output.push_str(
                                &style("─".repeat(self.theme.width - 2))
                                    .fg(self.theme.colors.rule)
                                    .to_string(),
                            );
                            output.push_str(&style("┘\n").fg(self.theme.colors.rule).to_string());
                        }
                        output.push('\n');
                    }
                    TagEnd::Emphasis => {
                        in_emphasis = false;
                    }
                    TagEnd::Strong => {
                        in_strong = false;
                    }
                    TagEnd::Link => {
                        in_link = false;
                    }
                    TagEnd::BlockQuote => {
                        in_blockquote = false;
                        output.push('\n');
                    }
                    TagEnd::List(_) => {
                        list_depth = list_depth.saturating_sub(1);
                        if list_depth == 0 {
                            output.push('\n');
                        }
                    }
                    TagEnd::Item => {
                        output.push('\n');
                    }
                    _ => {}
                },
                Event::Text(text) => {
                    let text_str = text.to_string();

                    if in_code_block {
                        code_block_content.push_str(&text_str);
                    } else if in_heading {
                        heading_content.push_str(&text_str);
                    } else if in_blockquote {
                        let styled = style(format!("│ {}", text_str))
                            .fg(self.theme.colors.quote)
                            .italic()
                            .to_string();
                        output.push_str(&styled);
                    } else {
                        let styled = if in_strong {
                            style(&text_str).fg(self.theme.colors.bold).bold().to_string()
                        } else if in_emphasis {
                            style(&text_str)
                                .fg(self.theme.colors.italic)
                                .italic()
                                .to_string()
                        } else if in_link {
                            style(&text_str)
                                .fg(self.theme.colors.link)
                                .underline()
                                .to_string()
                        } else {
                            style(&text_str).fg(self.theme.colors.text).to_string()
                        };
                        output.push_str(&styled);
                    }
                }
                Event::Code(code) => {
                    let styled = style(format!("`{}`", code))
                        .fg(self.theme.colors.code)
                        .to_string();
                    output.push_str(&styled);
                }
                Event::SoftBreak | Event::HardBreak => {
                    output.push('\n');
                }
                Event::Rule => {
                    output.push_str(
                        &style("─".repeat(self.theme.width))
                            .fg(self.theme.colors.rule)
                            .to_string(),
                    );
                    output.push_str("\n\n");
                }
                _ => {}
            }
        }

        // Trim trailing whitespace
        output.trim_end().to_string()
    }
}

impl Default for MarkdownRenderer {
    fn default() -> Self {
        Self::new(Theme::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_heading() {
        let md = "# Hello World";
        let rendered = render(md);
        assert!(rendered.contains("Hello World"));
    }

    #[test]
    fn test_render_bold() {
        let md = "This is **bold** text";
        let rendered = render(md);
        assert!(rendered.contains("bold"));
    }

    #[test]
    fn test_render_code() {
        let md = "Use `code` inline";
        let rendered = render(md);
        assert!(rendered.contains("code"));
    }
}
