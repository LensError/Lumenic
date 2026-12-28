pub use lumenic_md::SyntaxPalette;
use lumenic_md::{
    highlight_code_spans, highlight_code_spans_with_palette, parse_inline_markdown,
    parse_markdown_blocks, prepend_line_numbers, MarkdownBlock,
};

use super::*;
use crate::ui::context::BoxStyle;

/// Configure-before-build monospace code block card with optional syntax highlighting,
/// custom syntax palette, line numbers, and copy-to-clipboard header.
pub struct CodeBlock<'a> {
    code: &'a str,
    lang: Option<&'a str>,
    line_numbers: bool,
    copyable: bool,
    palette: Option<SyntaxPalette>,
    copy_btn_style: Option<BoxStyle>,
}

impl<'a> CodeBlock<'a> {
    /// Creates a plain monospace code block.
    pub fn new(code: &'a str) -> Self {
        Self {
            code,
            lang: None,
            line_numbers: false,
            copyable: false,
            palette: None,
            copy_btn_style: None,
        }
    }

    /// Enables syntax highlighting for `lang` (e.g. `"rust"`, `"js"`, `"json"`, `"glsl"`, `"python"`, `"toml"`, `"sh"`).
    pub fn lang(mut self, lang: &'a str) -> Self {
        self.lang = if lang.is_empty() { None } else { Some(lang) };
        self
    }

    /// Alias for [`Self::lang`]: enables syntax highlighting for `lang`.
    pub fn highlight(self, lang: &'a str) -> Self {
        self.lang(lang)
    }

    /// Prepends aligned line numbers (` 1 | ...`) when `true`.
    pub fn line_numbers(mut self, enabled: bool) -> Self {
        self.line_numbers = enabled;
        self
    }

    /// Adds a header bar with language tag and a one-click `Copy` button when `true`.
    pub fn copyable(mut self, enabled: bool) -> Self {
        self.copyable = enabled;
        self
    }

    /// Overrides the syntax highlighting color palette.
    pub fn palette(mut self, palette: SyntaxPalette) -> Self {
        self.palette = Some(palette);
        self
    }

    /// Applies a custom [`BoxStyle`] to the header `Copy` button when [`Self::copyable`] is enabled.
    pub fn copy_btn_style(mut self, style: BoxStyle) -> Self {
        self.copy_btn_style = Some(style);
        self
    }

    /// Emits this code block into `ui`.
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let theme = ui.theme;
        let bg = theme.surface_alt;
        let bd = theme.border;
        let r = theme.radius;
        let fg = theme.text;
        let lang_norm = self.lang.map(str::to_ascii_lowercase);
        let code = self.code;
        let with_lines = self.line_numbers;
        let copyable = self.copyable;
        let palette = self.palette;
        let copy_btn_style = self.copy_btn_style;

        ui.col(|ui| {
            if copyable {
                let copy_id = ui.ids.id("__code_copy__");
                let now = ui.elapsed_time_s();
                let copied_at = ui.code_copy_feedback.get(&copy_id).copied();
                let show_copied = copied_at.is_some_and(|t| now - t < 1.5);
                if let Some(t) = copied_at {
                    let rem = 1.5 - (now - t);
                    if rem > 0.0 {
                        ui.request_wake_in(rem);
                    }
                }
                let lang_label = lang_norm.as_deref().unwrap_or("code");
                let copy_label = if show_copied { "Copied!" } else { "Copy" };
                let copy_fg = if show_copied {
                    theme.primary
                } else {
                    copy_btn_style
                        .as_ref()
                        .and_then(|s| s.fg)
                        .unwrap_or(theme.text)
                };
                ui.row(|ui| {
                    ui.txt(lang_label)
                        .mono()
                        .sz(11.0)
                        .fg(theme.text_muted)
                        .grow(1.0);
                    let mut copy_btn = ui
                        .btn_with("__code_copy__", |ui| {
                            ui.txt(copy_label).sz(11.0).fg(copy_fg);
                        })
                        .px(8.0)
                        .py(2.0)
                        .bg(theme.background)
                        .hover_bg(theme.surface)
                        .bd(1.0, theme.border)
                        .r(4.0);
                    if let Some(ref st) = copy_btn_style {
                        copy_btn = copy_btn.apply(st);
                    }
                    let clicked = copy_btn.clicked();
                    if clicked {
                        crate::os::clipboard::set_text(code);
                        ui.code_copy_feedback.insert(copy_id, now);
                        ui.request_wake_in(1.5);
                    }
                })
                .gap(8.0)
                .align_center()
                .pb(4.0)
                .bd_bottom(1.0, theme.border);
            }

            if lang_norm.is_none() && !with_lines {
                let plain_fg = palette.map_or(fg, |p| p.text);
                ui.txt(code)
                    .mono()
                    .sz(13.0)
                    .fg(plain_fg)
                    .wrap()
                    .selectable();
            } else {
                let base_spans = if let Some(ref l) = lang_norm {
                    if let Some(pal) = palette {
                        highlight_code_spans_with_palette(code, l, pal)
                    } else {
                        highlight_code_spans(l, code, &theme)
                    }
                } else {
                    let plain_fg = palette.map_or(fg, |p| p.text);
                    vec![OwnedSpan {
                        kind: SpanKind::Mono,
                        text: String::from(code),
                        link_id: None,
                        color: Some(plain_fg),
                    }]
                };
                let final_spans = if with_lines {
                    prepend_line_numbers(base_spans, theme.text_muted)
                } else {
                    base_spans
                };
                ui.rich_owned(final_spans)
                    .mono()
                    .sz(13.0)
                    .wrap()
                    .selectable();
            }
        })
        .gap(6.0)
        .p(10.0)
        .bg(bg)
        .bd(1.0, bd)
        .r(r)
    }
}

impl crate::ui::context::Widget for CodeBlock<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        CodeBlock::show(self, ui)
    }
}

/// Visual styling overrides for [`Markdown`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarkdownStyle {
    /// Font sizes `[h1, h2, h3]` in logical points (defaults to `[28.0, 22.0, 17.5]`).
    pub heading_sizes: Option<[f32; 3]>,
    /// Left border accent color for block quotes (defaults to `theme.primary`).
    pub quote_border_color: Option<Color>,
    /// Background fill color for block quotes (defaults to translucent `theme.surface_alt`).
    pub quote_bg: Option<Color>,
    /// Background fill color for table header rows (defaults to `theme.surface_alt`).
    pub table_header_bg: Option<Color>,
    /// Border and row divider color for tables (defaults to `theme.border`).
    pub table_border: Option<Color>,
    /// Horizontal and vertical padding `[px, py]` in logical points for table rows (defaults to `[6.0, 6.0]`).
    pub table_cell_pad: Option<[f32; 2]>,
    /// Background fill color override for fenced code blocks (defaults to `theme.surface_alt`).
    pub code_bg: Option<Color>,
    /// Optional syntax highlighting palette applied to fenced code blocks.
    pub syntax: Option<SyntaxPalette>,
}

impl MarkdownStyle {
    /// Creates a default [`MarkdownStyle`] inheriting values from the active [`Theme`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the `[h1, h2, h3]` heading font sizes in logical points.
    pub fn heading_sizes(mut self, sizes: [f32; 3]) -> Self {
        self.heading_sizes = Some([sizes[0].max(8.0), sizes[1].max(8.0), sizes[2].max(8.0)]);
        self
    }

    /// Overrides the block quote left accent border color.
    pub fn quote_border_color(mut self, color: Color) -> Self {
        self.quote_border_color = Some(color);
        self
    }

    /// Overrides the block quote background fill color.
    pub fn quote_bg(mut self, color: Color) -> Self {
        self.quote_bg = Some(color);
        self
    }

    /// Overrides the table header row background color.
    pub fn table_header_bg(mut self, color: Color) -> Self {
        self.table_header_bg = Some(color);
        self
    }

    /// Overrides the table border and row separator color.
    pub fn table_border(mut self, color: Color) -> Self {
        self.table_border = Some(color);
        self
    }

    /// Overrides the table row horizontal and vertical padding `[px, py]` in logical points.
    pub fn table_cell_pad(mut self, px: f32, py: f32) -> Self {
        self.table_cell_pad = Some([px.max(0.0), py.max(0.0)]);
        self
    }

    /// Overrides the fenced code block background fill color.
    pub fn code_bg(mut self, color: Color) -> Self {
        self.code_bg = Some(color);
        self
    }

    /// Overrides the syntax highlighting palette used for fenced code blocks.
    pub fn syntax(mut self, palette: SyntaxPalette) -> Self {
        self.syntax = Some(palette);
        self
    }
}

/// Configure-before-build Markdown document renderer supporting headings, nested lists,
/// pipe tables, fenced code blocks, block quotes, dividers, and inline spans.
pub struct Markdown<'a> {
    source: &'a str,
    style: MarkdownStyle,
}

impl<'a> Markdown<'a> {
    /// Creates a Markdown renderer for `source`.
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            style: MarkdownStyle::default(),
        }
    }

    /// Applies visual styling overrides via [`MarkdownStyle`].
    pub fn style(mut self, mut style: MarkdownStyle) -> Self {
        if style.syntax.is_none() {
            style.syntax = self.style.syntax;
        }
        self.style = style;
        self
    }

    /// Sets the syntax highlighting palette used for fenced code blocks inside this document.
    pub fn syntax(mut self, palette: SyntaxPalette) -> Self {
        self.style.syntax = Some(palette);
        self
    }

    /// Emits this Markdown document into `ui` and returns its root container [`StyleBuilder`].
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        render_markdown(ui, self.source, &self.style).0
    }

    /// Emits this Markdown document into `ui` and returns a [`crate::ui::context::RichResponse`]
    /// exposing `.clicked_link()` and `.open_clicked_url(app)`.
    pub fn show_rich(self, ui: &mut UiContext) -> crate::ui::context::RichResponse<'_> {
        let (builder, clicked_link) = render_markdown(ui, self.source, &self.style);
        builder.into_rich_response(clicked_link)
    }
}

impl crate::ui::context::Widget for Markdown<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        Markdown::show(self, ui)
    }
}

fn render_markdown<'u>(
    ui: &'u mut UiContext,
    src: &str,
    style: &MarkdownStyle,
) -> (StyleBuilder<'u>, Option<String>) {
    let primary = ui.theme.primary;
    let muted = ui.theme.text_muted;
    let surface_alt = ui.theme.surface_alt;
    let border = ui.theme.border;

    let heading_sizes = style.heading_sizes.unwrap_or([28.0, 22.0, 17.5]);
    let quote_border = style.quote_border_color.unwrap_or(primary);
    let quote_bg =
        style
            .quote_bg
            .unwrap_or(Color::rgba(surface_alt.r, surface_alt.g, surface_alt.b, 90));
    let table_header_bg = style.table_header_bg.unwrap_or(surface_alt);
    let table_border = style.table_border.unwrap_or(border);
    let table_row_border = Color::rgba(
        table_border.r,
        table_border.g,
        table_border.b,
        80u8.min(table_border.a),
    );
    let table_cell_pad = style.table_cell_pad.unwrap_or([6.0, 6.0]);
    let code_bg = style.code_bg;
    let syntax = style.syntax;

    let blocks = parse_markdown_blocks(src);
    let mut clicked_link: Option<String> = None;

    let builder = ui
        .col(|ui| {
            for block in blocks {
                match block {
                    MarkdownBlock::Heading { level: 1, text } => {
                        ui.txt(&text).sz(heading_sizes[0]).bold().wrap();
                    }
                    MarkdownBlock::Heading { level: 2, text } => {
                        ui.txt(&text).sz(heading_sizes[1]).semibold().wrap();
                    }
                    MarkdownBlock::Heading { text, .. } => {
                        ui.txt(&text).sz(heading_sizes[2]).semibold().wrap();
                    }
                    MarkdownBlock::CodeBlock { lang, code } => {
                        let mut cb = CodeBlock::new(&code);
                        if let Some(ref l) = lang {
                            cb = cb.lang(l);
                        }
                        if let Some(pal) = syntax {
                            cb = cb.palette(pal);
                        }
                        let mut b = cb.show(ui);
                        if let Some(cbg) = code_bg {
                            b = b.bg(cbg);
                        }
                        let _ = b;
                    }
                    MarkdownBlock::Divider => {
                        ui.divider();
                    }
                    MarkdownBlock::BlockQuote(spans) => {
                        ui.col(|ui| {
                            let r = ui.rich_owned(spans).wrap().fg(muted);
                            if clicked_link.is_none() {
                                clicked_link = r.clicked_link().map(String::from);
                            }
                        })
                        .pl(12.0)
                        .py(4.0)
                        .bd_left(3.0, quote_border)
                        .bg(quote_bg);
                    }
                    MarkdownBlock::BulletItem { indent, spans } => {
                        ui.row(|ui| {
                            ui.txt("•").fg(muted);
                            let r = ui.rich_owned(spans).wrap();
                            if clicked_link.is_none() {
                                clicked_link = r.clicked_link().map(String::from);
                            }
                        })
                        .pl(indent as f32 * 14.0)
                        .gap(6.0);
                    }
                    MarkdownBlock::OrderedItem {
                        prefix,
                        indent,
                        spans,
                    } => {
                        ui.row(|ui| {
                            ui.txt(&prefix).fg(muted);
                            let r = ui.rich_owned(spans).wrap();
                            if clicked_link.is_none() {
                                clicked_link = r.clicked_link().map(String::from);
                            }
                        })
                        .pl(indent as f32 * 14.0)
                        .gap(6.0);
                    }
                    MarkdownBlock::Table { headers, rows } => {
                        let col_count = headers.len().max(1);
                        ui.col(|ui| {
                            ui.row(|ui| {
                                for spans in headers {
                                    let r = ui.rich_owned(spans).semibold().wrap().grow(1.0);
                                    if clicked_link.is_none() {
                                        clicked_link = r.clicked_link().map(String::from);
                                    }
                                }
                            })
                            .px(table_cell_pad[0])
                            .py(table_cell_pad[1])
                            .gap(8.0)
                            .bg(table_header_bg)
                            .bd_bottom(1.0, table_border);
                            for row in rows {
                                ui.row(|ui| {
                                    for ci in 0..col_count {
                                        let spans = row.get(ci).cloned().unwrap_or_default();
                                        let r = ui.rich_owned(spans).wrap().grow(1.0);
                                        if clicked_link.is_none() {
                                            clicked_link = r.clicked_link().map(String::from);
                                        }
                                    }
                                })
                                .px(table_cell_pad[0])
                                .py(table_cell_pad[1])
                                .gap(8.0)
                                .bd_bottom(1.0, table_row_border);
                            }
                        })
                        .bd(1.0, table_border)
                        .r(6.0)
                        .clip();
                    }
                    MarkdownBlock::Paragraph(spans) => {
                        let r = ui.rich_owned(spans).wrap();
                        if clicked_link.is_none() {
                            clicked_link = r.clicked_link().map(String::from);
                        }
                    }
                }
            }
        })
        .gap(6.0);
    (builder, clicked_link)
}

impl UiContext {
    /// Multi-line preformatted monospace code block card with selectable text.
    ///
    /// For syntax highlighting, line numbers, or a copy button, use [`CodeBlock::new`].
    pub fn code_block(&mut self, code: &str) -> StyleBuilder<'_> {
        CodeBlock::new(code).show(self)
    }

    /// Syntax-highlighted multi-line monospace code block card for `lang`.
    pub fn code_block_highlighted(&mut self, lang: &str, code: &str) -> StyleBuilder<'_> {
        CodeBlock::new(code).lang(lang).show(self)
    }

    /// Document H1 heading (`28pt` bold, wrapped).
    pub fn h1(&mut self, text: &str) -> StyleBuilder<'_> {
        self.txt(text).sz(28.0).bold().wrap()
    }

    /// Document H2 heading (`22pt` semibold, wrapped).
    pub fn h2(&mut self, text: &str) -> StyleBuilder<'_> {
        self.txt(text).sz(22.0).semibold().wrap()
    }

    /// Document H3 heading (`17.5pt` semibold, wrapped).
    pub fn h3(&mut self, text: &str) -> StyleBuilder<'_> {
        self.txt(text).sz(17.5).semibold().wrap()
    }

    /// Bulleted vertical list supporting inline markdown spans (`**bold**`, `*italic*`, `` `code` ``, `[link](id)`).
    pub fn bullets(&mut self, items: &[&str]) -> StyleBuilder<'_> {
        let muted = self.theme.text_muted;
        self.col(|ui| {
            for item in items {
                ui.row(|ui| {
                    ui.txt("•").fg(muted);
                    let spans = parse_inline_markdown(item);
                    ui.rich_owned(spans).wrap();
                })
                .gap(6.0);
            }
        })
        .gap(4.0)
    }

    /// Lightweight Markdown block renderer (`#`/`##`/`###`, nested `-`/`*`/`1.` lists, pipe tables,
    /// ```` ```lang ```` code blocks, `>` quotes, `---`, and inline spans including `**bold**`,
    /// `*italic*`, `~~strike~~`, `` `code` ``, `[link](id)`, and backslash escapes).
    ///
    /// For custom heading sizes, table/quote colors, or syntax palette overrides, configure via
    /// [`Markdown::new`].
    ///
    /// Returns a [`crate::RichResponse`] so callers can inspect `.clicked_link()` or `.open_clicked_url(app)`.
    pub fn markdown(&mut self, src: &str) -> crate::ui::context::RichResponse<'_> {
        Markdown::new(src).show_rich(self)
    }
}

#[cfg(test)]
mod tests {
    use super::{CodeBlock, Markdown, MarkdownStyle, SyntaxPalette};
    use crate::ui::context::{BoxStyle, UiContext};
    use crate::ui::draw::DrawCmd;
    use crate::ui::types::Color;

    #[test]
    fn code_block_palette_and_copy_btn_style_overrides() {
        let mut ui = UiContext::new();
        let pal = SyntaxPalette {
            keyword: Color::from_hex(0xE11D48),
            string: Color::from_hex(0x16A34A),
            comment: Color::from_hex(0x64748B),
            number: Color::from_hex(0xD97706),
            ty: Color::from_hex(0x0284C7),
            text: Color::from_hex(0xF8FAFC),
        };
        let copy_bg = Color::from_hex(0x1E293B);
        let copy_fg = Color::from_hex(0x38BDF8);

        ui.begin_frame(480.0, 260.0, 1.0);
        ui.add(
            CodeBlock::new("fn main() { let x = 7; }")
                .lang("rust")
                .copyable(true)
                .palette(pal)
                .copy_btn_style(BoxStyle::new().bg(copy_bg).fg(copy_fg)),
        );
        ui.end_frame();

        let has_kw = ui.draw_list().base_cmds.iter().any(|cmd| match cmd {
            DrawCmd::RichText { spans, .. } => spans
                .iter()
                .any(|s| s.text == "fn" && s.color == Some(pal.keyword)),
            _ => false,
        });
        assert!(has_kw, "expected custom keyword palette color in CodeBlock");

        let has_copy_bg = ui.draw_list().base_cmds.iter().any(|cmd| match cmd {
            DrawCmd::Rect { bg, .. } => *bg == copy_bg,
            _ => false,
        });
        assert!(has_copy_bg, "expected copy_btn_style bg color in CodeBlock");

        let has_copy_fg = ui.draw_list().base_cmds.iter().any(|cmd| match cmd {
            DrawCmd::Text { text, color, .. } => text == "Copy" && *color == copy_fg,
            _ => false,
        });
        assert!(
            has_copy_fg,
            "expected copy_btn_style fg color on Copy label"
        );
    }

    #[test]
    fn markdown_widget_applies_style_and_syntax_overrides() {
        let mut ui = UiContext::new();
        let pal = SyntaxPalette {
            keyword: Color::from_hex(0xFF00AA),
            ..SyntaxPalette::dark_default()
        };
        let quote_bg = Color::from_hex(0x1A2233);
        let quote_bd = Color::from_hex(0x33DD88);
        let tbl_hdr_bg = Color::from_hex(0x223344);
        let tbl_bd = Color::from_hex(0x556677);
        let code_bg = Color::from_hex(0x10141C);

        let style = MarkdownStyle::new()
            .heading_sizes([34.0, 26.0, 20.0])
            .quote_border_color(quote_bd)
            .quote_bg(quote_bg)
            .table_header_bg(tbl_hdr_bg)
            .table_border(tbl_bd)
            .table_cell_pad(10.0, 8.0)
            .code_bg(code_bg);

        let doc = "# Title\n\n> Quoted\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n\n```rust\nlet v = 1;\n```";
        ui.begin_frame(520.0, 480.0, 1.0);
        ui.add(Markdown::new(doc).style(style).syntax(pal));
        ui.end_frame();

        let has_h1 = ui.draw_list().base_cmds.iter().any(|cmd| match cmd {
            DrawCmd::Text { text, size, .. } => text == "Title" && (*size - 34.0).abs() < 0.1,
            _ => false,
        });
        assert!(has_h1, "expected custom h1 size 34.0");

        let has_quote_bg = ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|cmd| matches!(cmd, DrawCmd::Rect { bg, .. } if *bg == quote_bg));
        let has_quote_bd = ui.draw_list().base_cmds.iter().any(|cmd| {
            matches!(cmd, DrawCmd::Rect { rect, bg, .. } if *bg == quote_bd && (rect.w - 3.0).abs() < 0.1)
        });
        assert!(
            has_quote_bg && has_quote_bd,
            "expected custom blockquote bg and 3px left border color"
        );

        let has_tbl_hdr_bg = ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|cmd| matches!(cmd, DrawCmd::Rect { bg, .. } if *bg == tbl_hdr_bg));
        let has_tbl_bd = ui.draw_list().base_cmds.iter().any(
            |cmd| matches!(cmd, DrawCmd::Rect { border_color, .. } if *border_color == tbl_bd),
        );
        assert!(
            has_tbl_hdr_bg && has_tbl_bd,
            "expected custom table header bg and border"
        );

        let has_code_bg = ui.draw_list().base_cmds.iter().any(|cmd| match cmd {
            DrawCmd::Rect { bg, .. } => *bg == code_bg,
            _ => false,
        });
        assert!(has_code_bg, "expected custom markdown code_bg");

        let has_kw = ui.draw_list().base_cmds.iter().any(|cmd| match cmd {
            DrawCmd::RichText { spans, .. } => spans
                .iter()
                .any(|s| s.text == "let" && s.color == Some(pal.keyword)),
            _ => false,
        });
        assert!(has_kw, "expected custom syntax keyword color in Markdown");

        // Verify MarkdownStyle::syntax setter also works directly.
        let style_with_syn = MarkdownStyle::new().syntax(pal);
        assert_eq!(style_with_syn.syntax, Some(pal));
    }
}
