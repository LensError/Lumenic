//! Lightweight Markdown parser and multi-language syntax highlighter for Lumenic.
#![warn(missing_docs)]
#![forbid(unsafe_code)]

use lumenic_core::{Color, OwnedSpan, SpanKind, Theme};

/// Parsed top-level Markdown block emitted by [`parse_markdown_blocks`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarkdownBlock {
    /// Heading (`level` in `1..=3`).
    Heading {
        /// Heading depth (`1`, `2`, or `3`).
        level: u8,
        /// Raw heading text.
        text: String,
    },
    /// Fenced code block (` ```lang ... ``` `).
    CodeBlock {
        /// Optional lowercase language tag.
        lang: Option<String>,
        /// Raw source text inside the fence.
        code: String,
    },
    /// Horizontal rule (`---`, `***`, `___`).
    Divider,
    /// Block quote (`> ...`).
    BlockQuote(Vec<OwnedSpan>),
    /// Unordered bullet item (`- ` or `* `) with nesting depth.
    BulletItem {
        /// Indentation nesting level (`0` = top-level).
        indent: usize,
        /// Parsed inline spans.
        spans: Vec<OwnedSpan>,
    },
    /// Ordered list item (`1. `, `2. `, ...) with nesting depth.
    OrderedItem {
        /// Original number prefix (e.g. `"1."`).
        prefix: String,
        /// Indentation nesting level (`0` = top-level).
        indent: usize,
        /// Parsed inline spans.
        spans: Vec<OwnedSpan>,
    },
    /// GitHub-style pipe table (`| Col A | Col B |`).
    Table {
        /// Header cell inline spans.
        headers: Vec<Vec<OwnedSpan>>,
        /// Body rows of cell inline spans.
        rows: Vec<Vec<Vec<OwnedSpan>>>,
    },
    /// Paragraph of inline spans.
    Paragraph(Vec<OwnedSpan>),
}

/// Parses a Markdown document string into a sequence of [`MarkdownBlock`] values.
pub fn parse_markdown_blocks(src: &str) -> Vec<MarkdownBlock> {
    let lines: Vec<&str> = src.lines().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        let raw = lines[i];
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            i += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("```") {
            let lang_str = rest.trim();
            let lang = (!lang_str.is_empty()).then(|| lang_str.to_ascii_lowercase());
            let mut code_lines = Vec::new();
            i += 1;
            while i < lines.len() && !lines[i].trim_start().starts_with("```") {
                code_lines.push(lines[i]);
                i += 1;
            }
            if i < lines.len() {
                i += 1;
            }
            out.push(MarkdownBlock::CodeBlock {
                lang,
                code: code_lines.join("\n"),
            });
            continue;
        }
        if trimmed == "---" || trimmed == "***" || trimmed == "___" {
            out.push(MarkdownBlock::Divider);
            i += 1;
            continue;
        }
        if let Some(h) = trimmed.strip_prefix("### ") {
            out.push(MarkdownBlock::Heading {
                level: 3,
                text: h.trim().to_owned(),
            });
            i += 1;
            continue;
        }
        if let Some(h) = trimmed.strip_prefix("## ") {
            out.push(MarkdownBlock::Heading {
                level: 2,
                text: h.trim().to_owned(),
            });
            i += 1;
            continue;
        }
        if let Some(h) = trimmed.strip_prefix("# ") {
            out.push(MarkdownBlock::Heading {
                level: 1,
                text: h.trim().to_owned(),
            });
            i += 1;
            continue;
        }
        if trimmed.contains('|') && i + 1 < lines.len() && is_md_table_sep(lines[i + 1].trim()) {
            let headers = parse_md_table_row(trimmed)
                .into_iter()
                .map(|c| parse_inline_markdown(&c))
                .collect();
            i += 2;
            let mut rows = Vec::new();
            while i < lines.len() {
                let t = lines[i].trim();
                if t.is_empty() || !t.contains('|') {
                    break;
                }
                rows.push(
                    parse_md_table_row(t)
                        .into_iter()
                        .map(|c| parse_inline_markdown(&c))
                        .collect(),
                );
                i += 1;
            }
            out.push(MarkdownBlock::Table { headers, rows });
            continue;
        }
        if let Some(q) = trimmed.strip_prefix("> ") {
            out.push(MarkdownBlock::BlockQuote(parse_inline_markdown(q.trim())));
            i += 1;
            continue;
        }
        let leading_spaces = raw.bytes().take_while(|&b| b == b' ' || b == b'\t').count();
        let indent = leading_spaces / 2;
        if let Some(item) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            out.push(MarkdownBlock::BulletItem {
                indent,
                spans: parse_inline_markdown(item.trim()),
            });
            i += 1;
            continue;
        }
        if let Some((num_prefix, item)) = parse_ordered_list_line(trimmed) {
            out.push(MarkdownBlock::OrderedItem {
                prefix: num_prefix.to_owned(),
                indent,
                spans: parse_inline_markdown(item),
            });
            i += 1;
            continue;
        }

        let mut para_lines = vec![trimmed];
        i += 1;
        while i < lines.len() {
            let next = lines[i].trim();
            if next.is_empty()
                || next.starts_with('#')
                || next.starts_with("```")
                || next.starts_with("> ")
                || next.starts_with("- ")
                || next.starts_with("* ")
                || next == "---"
                || next == "***"
                || parse_ordered_list_line(next).is_some()
                || (next.contains('|')
                    && i + 1 < lines.len()
                    && is_md_table_sep(lines[i + 1].trim()))
            {
                break;
            }
            para_lines.push(next);
            i += 1;
        }
        let para = para_lines.join(" ");
        out.push(MarkdownBlock::Paragraph(parse_inline_markdown(&para)));
    }
    out
}

/// Prepends right-aligned line numbers (` 1 | ...`) to a slice of highlighted code spans.
pub fn prepend_line_numbers(spans: Vec<OwnedSpan>, gutter_col: Color) -> Vec<OwnedSpan> {
    let total_lines = spans
        .iter()
        .map(|s| s.text.bytes().filter(|&b| b == b'\n').count())
        .sum::<usize>()
        + 1;
    let digits = total_lines.to_string().len().max(2);
    let mut out = Vec::with_capacity(spans.len() + total_lines);
    let mut line_no = 1usize;
    let push_num = |out: &mut Vec<OwnedSpan>, n: usize| {
        out.push(OwnedSpan {
            kind: SpanKind::Mono,
            text: format!("{n:>digits$} | "),
            link_id: None,
            color: Some(gutter_col),
        });
    };
    push_num(&mut out, line_no);
    for sp in spans {
        let mut start = 0usize;
        for (idx, b) in sp.text.bytes().enumerate() {
            if b == b'\n' {
                out.push(OwnedSpan {
                    kind: sp.kind,
                    text: String::from(&sp.text[start..=idx]),
                    link_id: None,
                    color: sp.color,
                });
                line_no += 1;
                push_num(&mut out, line_no);
                start = idx + 1;
            }
        }
        if start < sp.text.len() {
            out.push(OwnedSpan {
                kind: sp.kind,
                text: String::from(&sp.text[start..]),
                link_id: None,
                color: sp.color,
            });
        }
    }
    out
}

/// Color palette used by [`highlight_code_spans_with_palette`] to tint syntax tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SyntaxPalette {
    /// Language keyword color (for example `fn`, `let`, `return`).
    pub keyword: Color,
    /// Quoted string and character literal color.
    pub string: Color,
    /// Single-line and block comment color.
    pub comment: Color,
    /// Numeric literal color.
    pub number: Color,
    /// Type identifier and Rust lifetime color.
    pub ty: Color,
    /// Default identifier, operator, and punctuation color.
    pub text: Color,
}

impl SyntaxPalette {
    /// Default high-contrast dark-mode syntax palette.
    pub const fn dark_default() -> Self {
        let t = Theme::dark();
        Self {
            keyword: Color::from_hex(0xC084FC),
            string: Color::from_hex(0x4ADE80),
            comment: t.text_muted,
            number: Color::from_hex(0xFBBF24),
            ty: Color::from_hex(0x38BDF8),
            text: t.text,
        }
    }

    /// Default high-contrast light-mode syntax palette.
    pub const fn light_default() -> Self {
        let t = Theme::light();
        Self {
            keyword: Color::from_hex(0x7C3AED),
            string: Color::from_hex(0x15803D),
            comment: t.text_muted,
            number: Color::from_hex(0xB45309),
            ty: Color::from_hex(0x0369A1),
            text: t.text,
        }
    }

    /// Derives a syntax palette matching `t` (`is_dark`, `text`, and `text_muted`).
    pub const fn from_theme(t: &Theme) -> Self {
        if t.is_dark {
            Self {
                keyword: Color::from_hex(0xC084FC),
                string: Color::from_hex(0x4ADE80),
                comment: t.text_muted,
                number: Color::from_hex(0xFBBF24),
                ty: Color::from_hex(0x38BDF8),
                text: t.text,
            }
        } else {
            Self {
                keyword: Color::from_hex(0x7C3AED),
                string: Color::from_hex(0x15803D),
                comment: t.text_muted,
                number: Color::from_hex(0xB45309),
                ty: Color::from_hex(0x0369A1),
                text: t.text,
            }
        }
    }
}

impl Default for SyntaxPalette {
    fn default() -> Self {
        Self::dark_default()
    }
}

fn is_lang_keyword(lang: &str, word: &str) -> bool {
    match lang {
        "rust" | "rs" => matches!(
            word,
            "fn" | "let"
                | "mut"
                | "pub"
                | "struct"
                | "enum"
                | "impl"
                | "trait"
                | "for"
                | "while"
                | "loop"
                | "if"
                | "else"
                | "match"
                | "return"
                | "use"
                | "mod"
                | "crate"
                | "self"
                | "Self"
                | "const"
                | "static"
                | "where"
                | "async"
                | "await"
                | "true"
                | "false"
        ),
        "js" | "javascript" | "ts" | "typescript" => matches!(
            word,
            "function"
                | "const"
                | "let"
                | "var"
                | "return"
                | "if"
                | "else"
                | "for"
                | "while"
                | "import"
                | "export"
                | "from"
                | "async"
                | "await"
                | "class"
                | "interface"
                | "type"
                | "new"
                | "true"
                | "false"
                | "null"
                | "undefined"
        ),
        "py" | "python" => matches!(
            word,
            "def"
                | "class"
                | "return"
                | "if"
                | "elif"
                | "else"
                | "for"
                | "while"
                | "in"
                | "import"
                | "from"
                | "as"
                | "with"
                | "try"
                | "except"
                | "async"
                | "await"
                | "True"
                | "False"
                | "None"
        ),
        "glsl" | "wgsl" => matches!(
            word,
            "void"
                | "vec2"
                | "vec3"
                | "vec4"
                | "mat3"
                | "mat4"
                | "float"
                | "int"
                | "uint"
                | "bool"
                | "uniform"
                | "layout"
                | "in"
                | "out"
                | "if"
                | "else"
                | "for"
                | "return"
                | "fn"
                | "let"
                | "var"
                | "struct"
        ),
        "json" => matches!(word, "true" | "false" | "null"),
        "toml" => matches!(word, "true" | "false"),
        "sh" | "bash" | "shell" | "ps1" | "powershell" => matches!(
            word,
            "if" | "then" | "else" | "fi" | "for" | "do" | "done" | "export" | "echo" | "exit"
        ),
        _ => matches!(
            word,
            "fn" | "let" | "const" | "if" | "else" | "for" | "while" | "return" | "true" | "false"
        ),
    }
}

/// Tokenizes `code` for `lang` into colorized monospace [`OwnedSpan`] values themed with `theme`.
pub fn highlight_code_spans(lang: &str, code: &str, theme: &Theme) -> Vec<OwnedSpan> {
    highlight_code_spans_with_palette(code, lang, SyntaxPalette::from_theme(theme))
}

/// Tokenizes `code` for `lang` into colorized monospace [`OwnedSpan`] values using an explicit
/// [`SyntaxPalette`].
pub fn highlight_code_spans_with_palette(
    code: &str,
    lang: &str,
    palette: SyntaxPalette,
) -> Vec<OwnedSpan> {
    let lang_lc = lang.to_ascii_lowercase();
    let lang = lang_lc.as_str();
    let pal = palette;
    let hash_comments = matches!(
        lang,
        "py" | "python" | "toml" | "sh" | "bash" | "shell" | "ps1" | "powershell"
    );
    let slash_comments = !matches!(lang, "json" | "toml" | "py" | "python");
    let bytes = code.as_bytes();
    let mut out: Vec<OwnedSpan> = Vec::new();
    let push_tok = |out: &mut Vec<OwnedSpan>, text: &str, color: Color| {
        if text.is_empty() {
            return;
        }
        if let Some(last) = out.last_mut() {
            if last.color == Some(color) {
                last.text.push_str(text);
                return;
            }
        }
        out.push(OwnedSpan {
            kind: SpanKind::Mono,
            text: String::from(text),
            link_id: None,
            color: Some(color),
        });
    };

    let mut i = 0usize;
    while i < bytes.len() {
        if slash_comments && i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            let start = i;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            push_tok(&mut out, &code[start..i], pal.comment);
            continue;
        }
        if slash_comments && i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            let start = i;
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(bytes.len());
            push_tok(&mut out, &code[start..i], pal.comment);
            continue;
        }
        if hash_comments && bytes[i] == b'#' {
            let start = i;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            push_tok(&mut out, &code[start..i], pal.comment);
            continue;
        }
        if bytes[i] == b'\'' && matches!(lang, "rust" | "rs") {
            let start = i;
            let rest = &code[i + 1..];
            let char_lit_end = if rest.starts_with('\\') {
                rest.find('\'').map(|p| i + 1 + p + 1)
            } else {
                let mut chs = rest.char_indices();
                match (chs.next(), chs.next()) {
                    (Some((_, _)), Some((p, '\''))) => Some(i + 1 + p + 1),
                    _ => None,
                }
            };
            if let Some(end) = char_lit_end {
                push_tok(&mut out, &code[start..end], pal.string);
                i = end;
                continue;
            }
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            push_tok(&mut out, &code[start..i], pal.ty);
            continue;
        }
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            let quote = bytes[i];
            let start = i;
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    i += 2;
                    continue;
                }
                let b = bytes[i];
                i += 1;
                if b == quote || b == b'\n' {
                    break;
                }
            }
            push_tok(&mut out, &code[start..i], pal.string);
            continue;
        }
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_')
            {
                i += 1;
            }
            push_tok(&mut out, &code[start..i], pal.number);
            continue;
        }
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &code[start..i];
            let col = if is_lang_keyword(lang, word) {
                pal.keyword
            } else if word.chars().next().is_some_and(char::is_uppercase) {
                pal.ty
            } else {
                pal.text
            };
            push_tok(&mut out, word, col);
            continue;
        }
        let ch_len = code[i..].chars().next().map_or(1, char::len_utf8);
        push_tok(&mut out, &code[i..i + ch_len], pal.text);
        i += ch_len;
    }
    out
}

fn is_md_table_sep(trimmed: &str) -> bool {
    if !trimmed.contains('|') || !trimmed.contains('-') {
        return false;
    }
    trimmed
        .bytes()
        .all(|b| matches!(b, b'|' | b'-' | b':' | b' ' | b'\t'))
}

fn parse_md_table_row(trimmed: &str) -> Vec<String> {
    let inner = trimmed.trim().trim_start_matches('|').trim_end_matches('|');
    inner.split('|').map(|c| c.trim().to_owned()).collect()
}

fn parse_ordered_list_line(trimmed: &str) -> Option<(&str, &str)> {
    let dot = trimmed.find(". ")?;
    if dot == 0 || dot > 4 || !trimmed[..dot].bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((&trimmed[..=dot], trimmed[dot + 2..].trim()))
}

/// Parses inline Markdown spans (`**bold**`, `*italic*`, `~~strike~~`, `` `code` ``, `[link](id)`,
/// and backslash escapes) into [`OwnedSpan`] values.
pub fn parse_inline_markdown(input: &str) -> Vec<OwnedSpan> {
    let mut out: Vec<OwnedSpan> = Vec::new();
    let mut plain = String::new();
    let flush_plain = |out: &mut Vec<OwnedSpan>, plain: &mut String| {
        if !plain.is_empty() {
            out.push(OwnedSpan {
                kind: SpanKind::Text,
                text: core::mem::take(plain),
                link_id: None,
                color: None,
            });
        }
    };

    let bytes = input.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            let next_ch = input[i + 1..].chars().next().unwrap_or('\0');
            plain.push(next_ch);
            i += 1 + next_ch.len_utf8();
            continue;
        }
        if bytes[i] == b'`' {
            if let Some(rel_end) = input[i + 1..].find('`') {
                flush_plain(&mut out, &mut plain);
                out.push(OwnedSpan {
                    kind: SpanKind::Code,
                    text: String::from(&input[i + 1..i + 1 + rel_end]),
                    link_id: None,
                    color: None,
                });
                i += 1 + rel_end + 1;
                continue;
            }
        }
        if bytes[i..].starts_with(b"~~") {
            if let Some(rel_end) = input[i + 2..].find("~~") {
                if rel_end > 0 {
                    flush_plain(&mut out, &mut plain);
                    out.push(OwnedSpan {
                        kind: SpanKind::Strikethrough,
                        text: String::from(&input[i + 2..i + 2 + rel_end]),
                        link_id: None,
                        color: None,
                    });
                    i += 2 + rel_end + 2;
                    continue;
                }
            }
        }
        if bytes[i..].starts_with(b"**") {
            if let Some(rel_end) = input[i + 2..].find("**") {
                flush_plain(&mut out, &mut plain);
                out.push(OwnedSpan {
                    kind: SpanKind::Bold,
                    text: String::from(&input[i + 2..i + 2 + rel_end]),
                    link_id: None,
                    color: None,
                });
                i += 2 + rel_end + 2;
                continue;
            }
        }
        if bytes[i] == b'*' {
            if let Some(rel_end) = input[i + 1..].find('*') {
                if rel_end > 0 {
                    flush_plain(&mut out, &mut plain);
                    out.push(OwnedSpan {
                        kind: SpanKind::Italic,
                        text: String::from(&input[i + 1..i + 1 + rel_end]),
                        link_id: None,
                        color: None,
                    });
                    i += 1 + rel_end + 1;
                    continue;
                }
            }
        }
        if bytes[i] == b'[' {
            if let Some(close_br) = input[i + 1..].find("](") {
                let after = i + 1 + close_br + 2;
                if let Some(close_par) = input[after..].find(')') {
                    flush_plain(&mut out, &mut plain);
                    out.push(OwnedSpan {
                        kind: SpanKind::Link,
                        text: String::from(&input[i + 1..i + 1 + close_br]),
                        link_id: Some(String::from(&input[after..after + close_par])),
                        color: None,
                    });
                    i = after + close_par + 1;
                    continue;
                }
            }
        }
        let ch = input[i..].chars().next().unwrap_or('\0');
        plain.push(ch);
        i += ch.len_utf8();
    }
    flush_plain(&mut out, &mut plain);
    if out.is_empty() {
        out.push(OwnedSpan {
            kind: SpanKind::Text,
            text: String::new(),
            link_id: None,
            color: None,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{
        highlight_code_spans, highlight_code_spans_with_palette, parse_markdown_blocks,
        MarkdownBlock, SyntaxPalette,
    };
    use lumenic_core::{Color, Theme};

    #[test]
    fn parses_tables_nested_lists_and_rust_lifetimes() {
        let blocks = parse_markdown_blocks(
            "# Hi\n\n- Top\n  - Nested\n\n| A | B |\n| --- | --- |\n| 1 | 2 |",
        );
        assert!(matches!(blocks[0], MarkdownBlock::Heading { level: 1, .. }));
        assert!(matches!(
            blocks[2],
            MarkdownBlock::BulletItem { indent: 1, .. }
        ));
        assert!(matches!(blocks[3], MarkdownBlock::Table { .. }));

        let spans = highlight_code_spans(
            "rust",
            "fn x<'a>(s: &'a str) { let c = 'z'; }",
            &Theme::dark(),
        );
        assert!(spans.iter().any(|s| s.text == "'a"));
        assert!(spans.iter().any(|s| s.text == "'z'"));
    }

    #[test]
    fn syntax_palette_overrides_all_token_colors() {
        assert_eq!(SyntaxPalette::default(), SyntaxPalette::dark_default());
        let pal = SyntaxPalette {
            keyword: Color::from_hex(0xFF0001),
            string: Color::from_hex(0x00FF02),
            comment: Color::from_hex(0x0000FF),
            number: Color::from_hex(0xFFFF03),
            ty: Color::from_hex(0x00FFFF),
            text: Color::from_hex(0xEEEEEE),
        };
        let src = "// note\nfn foo(x: MyType) { let s = \"hi\"; let n = 42; }";
        let spans = highlight_code_spans_with_palette(src, "Rust", pal);
        assert!(spans
            .iter()
            .any(|s| s.text == "// note" && s.color == Some(pal.comment)));
        assert!(spans
            .iter()
            .any(|s| s.text == "fn" && s.color == Some(pal.keyword)));
        assert!(spans
            .iter()
            .any(|s| s.text == "MyType" && s.color == Some(pal.ty)));
        assert!(spans
            .iter()
            .any(|s| s.text == "\"hi\"" && s.color == Some(pal.string)));
        assert!(spans
            .iter()
            .any(|s| s.text == "42" && s.color == Some(pal.number)));
        assert!(spans
            .iter()
            .any(|s| s.text.contains("foo") && s.color == Some(pal.text)));
    }
}
