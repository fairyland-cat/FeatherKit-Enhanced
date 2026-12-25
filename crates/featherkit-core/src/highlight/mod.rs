//! Lightweight, fault-tolerant lexical syntax highlighting for structured text formats.
//!
//! [`tokenize`] performs a single linear UTF-8-safe pass and returns non-overlapping byte
//! ranges. It never parses a full AST, so incomplete or invalid input (as commonly typed into
//! an editor) is still highlighted sensibly.

use std::ops::Range;

mod scanners;

/// Syntax grammars supported by the highlighter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    Json,
    Yaml,
    Toml,
    Csv,
    Xml,
    Html,
    Sql,
    Markdown,
    TypeScript,
    Rust,
    Go,
    Python,
    Pem,
    JsonPath,
    Query,
    Regex,
    QrTemplate,
    Cron,
    Url,
}

/// Semantic class of a highlighted token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenKind {
    /// Object keys, YAML/TOML keys, CSV header cells, query parameter names.
    Key,
    /// Quoted strings and unquoted scalar values.
    String,
    /// Numeric literals.
    Number,
    /// Language keywords, booleans, null, SQL clauses.
    Keyword,
    /// Structural punctuation (braces, commas, operators).
    Punctuation,
    /// Line and block comments.
    Comment,
    /// Markup tag names, section headers, Markdown headings.
    Tag,
    /// Placeholders, regex metacharacters, cron field operators, entity references.
    Variable,
}

/// A highlighted byte range within the source string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub range: Range<usize>,
    pub kind: TokenKind,
}

/// Tokenizes `src` according to `lang`, returning non-overlapping ranges in ascending order.
///
/// Only ASCII syntax triggers are recognized so every emitted range is guaranteed to start and
/// end on a UTF-8 character boundary, even when the text contains Chinese or emoji.
pub fn tokenize(src: &str, lang: Language) -> Vec<Token> {
    let mut out = Vec::new();
    scanners::scan(src, lang, &mut out);
    out
}

pub(crate) fn push_token(out: &mut Vec<Token>, start: usize, end: usize, kind: TokenKind) {
    if end > start {
        out.push(Token {
            range: start..end,
            kind,
        });
    }
}

/// Consumes a quoted string starting at `start` (the index of the opening quote) and returns
/// the byte index just past the closing quote, or `src.len()` if unterminated.
pub(crate) fn quoted_end(src: &str, start: usize) -> usize {
    let bytes = src.as_bytes();
    let quote = bytes[start];
    let mut i = start + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i = (i + 2).min(bytes.len()),
            b if b == quote => return i + 1,
            _ => i += 1,
        }
    }
    bytes.len()
}

pub(crate) fn is_ident(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

pub(crate) fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\n')
}

pub(crate) fn line_end(src: &str, start: usize) -> usize {
    let bytes = src.as_bytes();
    let mut i = start;
    while i < bytes.len() && bytes[i] != b'\n' {
        i += 1;
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_ordered_non_overlapping_and_utf8_safe() {
        let samples = [
            (
                r#"{"名字": "张三 😀", "count": 12, "ok": true}"#,
                Language::Json,
            ),
            ("# 标题\n- 键: 值 # 注释\n---\n", Language::Yaml),
            ("[package]\nname = \"demo\"\n", Language::Toml),
            ("姓名,年龄\n张三,28\n", Language::Csv),
            ("<root id=\"a\">中文</root>", Language::Xml),
            ("SELECT * FROM t WHERE name = '张三';", Language::Sql),
            ("# 标题\n**粗体** `代码`\n", Language::Markdown),
            (r#"const s = "中文"; // 注释"#, Language::TypeScript),
            (
                "-----BEGIN CERTIFICATE-----\nMIIB\n-----END CERTIFICATE-----",
                Language::Pem,
            ),
            ("$.items[0].name", Language::JsonPath),
            ("name=%E5%BC%A0%E4%B8%89&age=20", Language::Query),
            (r"[\d\u4e00-\u9fff]+", Language::Regex),
            ("https://shop.example.com/{{id}}", Language::QrTemplate),
            ("*/5 * * * *", Language::Cron),
            ("https://example.com/p?a=1#top", Language::Url),
        ];
        for (src, lang) in samples {
            let toks = tokenize(src, lang);
            let mut prev = 0;
            for tok in toks {
                assert!(src.is_char_boundary(tok.range.start), "{lang:?} start");
                assert!(src.is_char_boundary(tok.range.end), "{lang:?} end");
                assert!(tok.range.start >= prev, "{lang:?} overlapping");
                assert!(tok.range.end > tok.range.start, "{lang:?} empty");
                prev = tok.range.end;
            }
        }
    }

    #[test]
    fn json_highlights_keys_strings_numbers_and_keywords() {
        let src = r#"{"id": 42, "name": "cat", "ok": true, "nil": null}"#;
        let toks = tokenize(src, Language::Json);
        assert!(
            toks.iter()
                .any(|t| t.kind == TokenKind::Key && &src[t.range.clone()] == "\"id\"")
        );
        assert!(
            toks.iter()
                .any(|t| t.kind == TokenKind::String && &src[t.range.clone()] == "\"cat\"")
        );
        assert!(
            toks.iter()
                .any(|t| t.kind == TokenKind::Number && &src[t.range.clone()] == "42")
        );
        assert!(
            toks.iter()
                .any(|t| t.kind == TokenKind::Keyword && &src[t.range.clone()] == "true")
        );
    }

    #[test]
    fn handles_unterminated_and_empty_input() {
        assert!(tokenize("", Language::Json).is_empty());
        assert!(!tokenize("{\"key\": \"unclosed", Language::Json).is_empty());
        assert!(!tokenize("/* unclosed", Language::Sql).is_empty());
        assert!(!tokenize("<div attr=\"unclosed", Language::Xml).is_empty());
    }

    #[test]
    fn code_languages_highlight_keywords_and_comments() {
        for (lang, code) in [
            (Language::TypeScript, "interface User { id: number; } // hi"),
            (Language::Rust, "pub struct User { id: u32 } // hi"),
            (Language::Go, "type User struct { ID int } // hi"),
            (Language::Python, "class User:\n    id: int  # hi"),
        ] {
            let toks = tokenize(code, lang);
            assert!(
                toks.iter().any(|t| t.kind == TokenKind::Keyword),
                "{lang:?} keyword"
            );
            assert!(
                toks.iter().any(|t| t.kind == TokenKind::Comment),
                "{lang:?} comment"
            );
        }
    }
}
