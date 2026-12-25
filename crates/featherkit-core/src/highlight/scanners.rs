//! Per-language lexical scanners. Each scanner emits ordered, non-overlapping byte ranges.

use super::{Language, Token, TokenKind, is_ident, is_space, line_end, push_token, quoted_end};

pub(crate) fn scan(src: &str, lang: Language, out: &mut Vec<Token>) {
    match lang {
        Language::Json => scan_json(src, out),
        Language::Yaml => scan_yaml(src, out),
        Language::Toml => scan_toml(src, out),
        Language::Csv => scan_csv(src, out),
        Language::Xml => scan_xml(src, out, false),
        Language::Html => scan_xml(src, out, true),
        Language::Sql => scan_sql(src, out),
        Language::Markdown => scan_markdown(src, out),
        Language::TypeScript => scan_code(src, out, CodeFlavor::TypeScript),
        Language::Rust => scan_code(src, out, CodeFlavor::Rust),
        Language::Go => scan_code(src, out, CodeFlavor::Go),
        Language::Python => scan_code(src, out, CodeFlavor::Python),
        Language::Pem => scan_pem(src, out),
        Language::JsonPath => scan_jsonpath(src, out),
        Language::Query => scan_query(src, out),
        Language::Regex => scan_regex(src, out),
        Language::QrTemplate => scan_qr_template(src, out),
        Language::Cron => scan_cron(src, out),
        Language::Url => scan_url(src, out),
    }
}

fn skip_ws(src: &str, mut i: usize) -> usize {
    let bytes = src.as_bytes();
    while i < bytes.len() && is_space(bytes[i]) {
        i += 1;
    }
    i
}

/// Skips horizontal whitespace without crossing the end of the current line.
fn skip_hspace(src: &str, mut i: usize, end: usize) -> usize {
    let bytes = src.as_bytes();
    while i < end && matches!(bytes[i], b' ' | b'\t' | b'\r') {
        i += 1;
    }
    i
}

fn ident_end(src: &str, mut i: usize) -> usize {
    let bytes = src.as_bytes();
    while i < bytes.len() && is_ident(bytes[i]) {
        i += 1;
    }
    i
}

fn number_end(src: &str, mut i: usize) -> usize {
    let bytes = src.as_bytes();
    if i < bytes.len() && bytes[i] == b'-' {
        i += 1;
    }
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i < bytes.len() && bytes[i] == b'.' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit() {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
    }
    if i < bytes.len() && matches!(bytes[i], b'e' | b'E') {
        let mut j = i + 1;
        if j < bytes.len() && matches!(bytes[j], b'+' | b'-') {
            j += 1;
        }
        if j < bytes.len() && bytes[j].is_ascii_digit() {
            i = j;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
        }
    }
    i
}

/// Advances past one UTF-8 character starting at a character boundary.
fn next_char(src: &str, i: usize) -> usize {
    match src[i..].chars().next() {
        Some(c) => i + c.len_utf8(),
        None => src.len(),
    }
}

fn is_line_comment(src: &str, i: usize, marker: &[u8]) -> bool {
    src.as_bytes()[i..].starts_with(marker)
}

// ---- JSON ----------------------------------------------------------------

fn scan_json(src: &str, out: &mut Vec<Token>) {
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                let end = quoted_end(src, i);
                let kind = if src.as_bytes()[skip_ws(src, end)..].starts_with(b":") {
                    TokenKind::Key
                } else {
                    TokenKind::String
                };
                push_token(out, i, end, kind);
                i = end;
            }
            b'-' | b'0'..=b'9' => {
                let end = number_end(src, i);
                push_token(out, i, end, TokenKind::Number);
                i = end;
            }
            b't' | b'f' | b'n' => {
                let end = ident_end(src, i);
                let word = &src[i..end];
                if matches!(word, "true" | "false" | "null") {
                    push_token(out, i, end, TokenKind::Keyword);
                }
                i = end;
            }
            b'{' | b'}' | b'[' | b']' | b':' | b',' => {
                push_token(out, i, i + 1, TokenKind::Punctuation);
                i += 1;
            }
            _ => i = next_char(src, i),
        }
    }
}

// ---- YAML ----------------------------------------------------------------

fn scan_yaml(src: &str, out: &mut Vec<Token>) {
    let bytes = src.as_bytes();
    let mut line = 0;
    while line < bytes.len() {
        let end = line_end(src, line);
        let mut i = skip_hspace(src, line, end);
        if i < end && bytes[i] == b'#' {
            push_token(out, i, end, TokenKind::Comment);
            line = if end < bytes.len() { end + 1 } else { end };
            continue;
        }
        if src[i..end].trim_end() == "---" || src[i..end].trim_end() == "..." {
            push_token(out, i, end, TokenKind::Punctuation);
            line = if end < bytes.len() { end + 1 } else { end };
            continue;
        }
        if i + 1 < end && bytes[i] == b'-' && is_space(bytes[i + 1]) {
            push_token(out, i, i + 1, TokenKind::Punctuation);
            i = skip_hspace(src, i + 1, end);
        }
        // Key: either quoted scalar or run up to ': ' / ':' at EOL.
        let key_end = if i < end && matches!(bytes[i], b'"' | b'\'') {
            quoted_end(src, i).min(end)
        } else {
            let mut j = i;
            while j < end && bytes[j] != b':' {
                j += 1;
            }
            j
        };
        if key_end < end
            && bytes[key_end] == b':'
            && (key_end + 1 >= end || is_space(bytes[key_end + 1]))
        {
            if key_end > i {
                push_token(out, i, key_end, TokenKind::Key);
            }
            push_token(out, key_end, key_end + 1, TokenKind::Punctuation);
            i = skip_hspace(src, key_end + 1, end);
            scan_yaml_value(src, i, end, out);
        } else if key_end > i && key_end <= end {
            scan_yaml_value(src, i, end, out);
        }
        line = if end < bytes.len() { end + 1 } else { end };
    }
}

fn scan_yaml_value(src: &str, start: usize, end: usize, out: &mut Vec<Token>) {
    let bytes = src.as_bytes();
    let mut i = start;
    while i < end && bytes[i] != b'#' {
        i += 1;
    }
    let val_end = if i > start && is_space(bytes[i - 1]) {
        i - 1
    } else {
        i
    };
    if val_end > start {
        let raw = src[start..val_end].trim();
        let at = start + src[start..val_end].find(raw).unwrap_or(0);
        let stop = at + raw.len();
        if raw.starts_with('"') || raw.starts_with('\'') {
            push_token(out, at, stop, TokenKind::String);
        } else if matches!(
            raw,
            "true" | "false" | "True" | "False" | "null" | "Null" | "~"
        ) {
            push_token(out, at, stop, TokenKind::Keyword);
        } else if number_end(src, at) == stop && stop > at {
            push_token(out, at, stop, TokenKind::Number);
        } else {
            push_token(out, at, stop, TokenKind::String);
        }
    }
    if i < end {
        push_token(out, i, end, TokenKind::Comment);
    }
}

// ---- TOML ----------------------------------------------------------------

fn scan_toml(src: &str, out: &mut Vec<Token>) {
    let bytes = src.as_bytes();
    let mut line = 0;
    while line < bytes.len() {
        let end = line_end(src, line);
        let i = skip_hspace(src, line, end);
        if i < end && bytes[i] == b'#' {
            push_token(out, i, end, TokenKind::Comment);
        } else if i < end && bytes[i] == b'[' {
            let mut j = i + 1;
            while j < end && bytes[j] != b']' {
                j += 1;
            }
            push_token(out, i, i + 1, TokenKind::Punctuation);
            if j > i + 1 {
                push_token(out, i + 1, j, TokenKind::Tag);
            }
            if j < end {
                push_token(out, j, j + 1, TokenKind::Punctuation);
            }
            if j + 1 < end {
                push_token(out, skip_hspace(src, j + 1, end), end, TokenKind::Comment);
            }
        } else {
            let mut eq = i;
            while eq < end && bytes[eq] != b'=' && bytes[eq] != b'#' {
                eq += 1;
            }
            if eq < end && bytes[eq] == b'=' {
                let key_end = {
                    let mut j = eq;
                    while j > i && is_space(bytes[j - 1]) {
                        j -= 1;
                    }
                    j
                };
                if key_end > i {
                    push_token(out, i, key_end, TokenKind::Key);
                }
                push_token(out, eq, eq + 1, TokenKind::Punctuation);
                let val_start = skip_hspace(src, eq + 1, end);
                scan_toml_value(src, val_start, end, out);
            } else if eq < end {
                push_token(out, eq, end, TokenKind::Comment);
            }
        }
        line = if end < bytes.len() { end + 1 } else { end };
    }
}

fn scan_toml_value(src: &str, start: usize, end: usize, out: &mut Vec<Token>) {
    let bytes = src.as_bytes();
    let mut i = start;
    while i < end && bytes[i] != b'#' {
        i += 1;
    }
    let val_end = if i > start && is_space(bytes[i - 1]) {
        i - 1
    } else {
        i
    };
    if val_end > start {
        let raw = src[start..val_end].trim();
        let at = start + src[start..val_end].find(raw).unwrap_or(0);
        let stop = at + raw.len();
        if raw.starts_with('"') || raw.starts_with('\'') {
            push_token(out, at, stop, TokenKind::String);
        } else if matches!(raw, "true" | "false") {
            push_token(out, at, stop, TokenKind::Keyword);
        } else if number_end(src, at) == stop && stop > at {
            push_token(out, at, stop, TokenKind::Number);
        } else if raw.starts_with('[') {
            push_token(out, at, stop, TokenKind::String);
        }
    }
    if i < end {
        push_token(out, i, end, TokenKind::Comment);
    }
}

// ---- CSV -----------------------------------------------------------------

fn scan_csv(src: &str, out: &mut Vec<Token>) {
    let bytes = src.as_bytes();
    let first_end = line_end(src, 0);
    let delim = if bytes[..first_end].iter().filter(|&&b| b == b',').count()
        >= bytes[..first_end].iter().filter(|&&b| b == b'\t').count()
    {
        b','
    } else {
        b'\t'
    };
    let mut line = 0;
    let mut line_no = 0;
    while line < bytes.len() {
        let end = line_end(src, line);
        let mut i = line;
        while i <= end {
            let cell_start = i;
            if i < end && bytes[i] == b'"' {
                i = quoted_end(src, i).min(end);
            } else {
                while i < end && bytes[i] != delim {
                    i += 1;
                }
            }
            let cell_end = i;
            let trimmed = src[cell_start..cell_end].trim();
            if !trimmed.is_empty() {
                let at = cell_start + src[cell_start..cell_end].find(trimmed).unwrap_or(0);
                let stop = at + trimmed.len();
                let kind = if line_no == 0 {
                    TokenKind::Key
                } else if trimmed.starts_with('"') {
                    TokenKind::String
                } else if number_end(src, at) == stop {
                    TokenKind::Number
                } else {
                    TokenKind::String
                };
                push_token(out, at, stop, kind);
            }
            if i < end && bytes[i] == delim {
                push_token(out, i, i + 1, TokenKind::Punctuation);
                i += 1;
            } else {
                i = cell_end.max(i);
                if i <= end {
                    i += 1;
                }
            }
        }
        line = if end < bytes.len() { end + 1 } else { end };
        line_no += 1;
    }
}

// ---- XML / HTML ----------------------------------------------------------

fn scan_xml(src: &str, out: &mut Vec<Token>, html_entities: bool) {
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'<' => {
                if is_line_comment(src, i, b"<!--") {
                    let end = src[i..]
                        .find("-->")
                        .map(|d| i + d + 3)
                        .unwrap_or(bytes.len());
                    push_token(out, i, end, TokenKind::Comment);
                    i = end;
                } else if is_line_comment(src, i, b"<?") || is_line_comment(src, i, b"<!") {
                    let end = src[i..].find('>').map(|d| i + d + 1).unwrap_or(bytes.len());
                    push_token(out, i, end, TokenKind::Keyword);
                    i = end;
                } else {
                    let mut j = i + 1;
                    if j < bytes.len() && bytes[j] == b'/' {
                        j += 1;
                    }
                    let name_start = j;
                    while j < bytes.len()
                        && (is_ident(bytes[j]) || bytes[j] == b'-' || bytes[j] == b':')
                    {
                        j += 1;
                    }
                    push_token(out, i, name_start, TokenKind::Punctuation);
                    if j > name_start {
                        push_token(out, name_start, j, TokenKind::Tag);
                    }
                    i = j;
                    while i < bytes.len() && bytes[i] != b'>' {
                        match bytes[i] {
                            b'"' | b'\'' => {
                                let end = quoted_end(src, i);
                                push_token(out, i, end, TokenKind::String);
                                i = end;
                            }
                            b'/' | b'=' => {
                                push_token(out, i, i + 1, TokenKind::Punctuation);
                                i += 1;
                            }
                            b' ' | b'\t' | b'\r' | b'\n' => i += 1,
                            _ => {
                                let end = ident_end(src, i).max(i + 1);
                                push_token(out, i, end.min(bytes.len()), TokenKind::Key);
                                i = end;
                            }
                        }
                    }
                    if i < bytes.len() {
                        push_token(out, i, i + 1, TokenKind::Punctuation);
                        i += 1;
                    }
                }
            }
            b'&' if html_entities => {
                let mut j = i + 1;
                while j < bytes.len() && (is_ident(bytes[j]) || bytes[j] == b'#') {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b';' {
                    push_token(out, i, j + 1, TokenKind::Variable);
                    i = j + 1;
                } else {
                    i = next_char(src, i);
                }
            }
            _ => i = next_char(src, i),
        }
    }
}

// ---- SQL -----------------------------------------------------------------

const SQL_KEYWORDS: &[&str] = &[
    "SELECT",
    "FROM",
    "WHERE",
    "INSERT",
    "INTO",
    "UPDATE",
    "DELETE",
    "CREATE",
    "TABLE",
    "VIEW",
    "INDEX",
    "ALTER",
    "DROP",
    "JOIN",
    "LEFT",
    "RIGHT",
    "INNER",
    "OUTER",
    "FULL",
    "CROSS",
    "ON",
    "AS",
    "AND",
    "OR",
    "NOT",
    "NULL",
    "IN",
    "IS",
    "LIKE",
    "ILIKE",
    "BETWEEN",
    "VALUES",
    "SET",
    "DISTINCT",
    "UNION",
    "ALL",
    "CASE",
    "WHEN",
    "THEN",
    "ELSE",
    "END",
    "GROUP",
    "BY",
    "ORDER",
    "HAVING",
    "LIMIT",
    "OFFSET",
    "PRIMARY",
    "KEY",
    "FOREIGN",
    "REFERENCES",
    "DEFAULT",
    "UNIQUE",
    "CHECK",
    "CONSTRAINT",
    "WITH",
    "RETURNING",
    "ASC",
    "DESC",
    "EXISTS",
    "COUNT",
    "SUM",
    "AVG",
    "MIN",
    "MAX",
    "CAST",
    "TRUE",
    "FALSE",
    "BEGIN",
    "COMMIT",
    "ROLLBACK",
];

fn scan_sql(src: &str, out: &mut Vec<Token>) {
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'-' if is_line_comment(src, i, b"--") => {
                let end = line_end(src, i);
                push_token(out, i, end, TokenKind::Comment);
                i = end;
            }
            b'/' if is_line_comment(src, i, b"/*") => {
                let end = src[i..]
                    .find("*/")
                    .map(|d| i + d + 2)
                    .unwrap_or(bytes.len());
                push_token(out, i, end, TokenKind::Comment);
                i = end;
            }
            b'\'' | b'"' => {
                let end = quoted_end(src, i);
                let kind = if bytes[i] == b'\'' {
                    TokenKind::String
                } else {
                    TokenKind::Key
                };
                push_token(out, i, end, kind);
                i = end;
            }
            b'0'..=b'9' => {
                let end = number_end(src, i);
                push_token(out, i, end, TokenKind::Number);
                i = end;
            }
            b'(' | b')' | b',' | b';' | b'=' | b'*' | b'+' | b'-' | b'/' | b'<' | b'>' | b'!' => {
                push_token(out, i, i + 1, TokenKind::Punctuation);
                i += 1;
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                let end = ident_end(src, i);
                let word = src[i..end].to_ascii_uppercase();
                if SQL_KEYWORDS.contains(&word.as_str()) {
                    push_token(out, i, end, TokenKind::Keyword);
                }
                i = end;
            }
            _ => i = next_char(src, i),
        }
    }
}

// ---- Markdown ------------------------------------------------------------

fn scan_markdown(src: &str, out: &mut Vec<Token>) {
    let bytes = src.as_bytes();
    let mut line = 0;
    while line < bytes.len() {
        let end = line_end(src, line);
        let mut i = skip_hspace(src, line, end);
        if i < end && (bytes[i] == b'#' || bytes[i] == b'>' || bytes[i] == b'`') {
            let mut j = i;
            while j < end && (bytes[j] == b'#' || bytes[j] == b'`') {
                j += 1;
            }
            let marker = j - i;
            if bytes[i] == b'#' && (marker <= 6) && (j == end || is_space(bytes[j])) {
                push_token(out, i, j, TokenKind::Tag);
                i = j;
            } else if bytes[i] == b'`' && marker >= 3 {
                push_token(out, i, j, TokenKind::Keyword);
                i = j;
            } else if bytes[i] == b'>' {
                push_token(out, i, i + 1, TokenKind::Keyword);
                i += 1;
            }
        }
        if i + 1 < end && matches!(bytes[i], b'-' | b'*' | b'+') && is_space(bytes[i + 1]) {
            push_token(out, i, i + 1, TokenKind::Keyword);
            i = skip_hspace(src, i + 1, end);
        } else if i < end && bytes[i].is_ascii_digit() {
            let num_end = number_end(src, i);
            if num_end + 1 < end && bytes[num_end] == b'.' && is_space(bytes[num_end + 1]) {
                push_token(out, i, num_end + 1, TokenKind::Keyword);
                i = skip_hspace(src, num_end + 1, end);
            }
        }
        let mut j = i;
        while j < end {
            match bytes[j] {
                b'`' => {
                    let stop = if j + 1 < end && bytes[j + 1] == b'`' {
                        src[j + 2..end]
                            .find("``")
                            .map(|d| j + 2 + d + 2)
                            .unwrap_or(end)
                    } else {
                        src[j + 1..end]
                            .find('`')
                            .map(|d| j + 1 + d + 1)
                            .unwrap_or(end)
                    };
                    push_token(out, j, stop, TokenKind::String);
                    j = stop;
                }
                b'*' | b'_' => {
                    if j + 1 < end && bytes[j + 1] == bytes[j] {
                        push_token(out, j, j + 2, TokenKind::Keyword);
                        j += 2;
                    } else {
                        push_token(out, j, j + 1, TokenKind::Keyword);
                        j += 1;
                    }
                }
                b'[' | b']' | b'(' | b')' => {
                    push_token(out, j, j + 1, TokenKind::Punctuation);
                    j += 1;
                }
                _ => j = next_char(src, j),
            }
        }
        line = if end < bytes.len() { end + 1 } else { end };
    }
}

// ---- Programming languages (JSON -> TypeScript / Rust / Go / Python) -----

#[derive(Clone, Copy)]
enum CodeFlavor {
    TypeScript,
    Rust,
    Go,
    Python,
}

const TS_KEYWORDS: &[&str] = &[
    "interface",
    "type",
    "export",
    "import",
    "from",
    "const",
    "let",
    "var",
    "function",
    "return",
    "extends",
    "implements",
    "readonly",
    "optional",
    "string",
    "number",
    "boolean",
    "any",
    "unknown",
    "null",
    "undefined",
    "void",
    "never",
    "class",
    "public",
    "private",
    "as",
];
const RUST_KEYWORDS: &[&str] = &[
    "pub", "struct", "enum", "type", "impl", "fn", "let", "mut", "use", "mod", "crate", "self",
    "where", "derive", "Option", "Vec", "String", "HashMap", "bool", "true", "false", "None",
    "Some", "i32", "i64", "u32", "u64", "usize", "f64", "str",
];
const GO_KEYWORDS: &[&str] = &[
    "package",
    "import",
    "type",
    "struct",
    "interface",
    "func",
    "var",
    "const",
    "return",
    "map",
    "chan",
    "go",
    "defer",
    "if",
    "else",
    "for",
    "range",
    "switch",
    "case",
    "default",
    "string",
    "int",
    "int64",
    "float64",
    "bool",
    "nil",
    "true",
    "false",
    "any",
];
const PY_KEYWORDS: &[&str] = &[
    "class", "def", "from", "import", "return", "if", "elif", "else", "for", "in", "while", "with",
    "as", "pass", "None", "True", "False", "and", "or", "not", "lambda", "self", "str", "int",
    "float", "bool", "list", "dict", "Optional", "Any",
];

fn scan_code(src: &str, out: &mut Vec<Token>, flavor: CodeFlavor) {
    let bytes = src.as_bytes();
    let keywords: &[&str] = match flavor {
        CodeFlavor::TypeScript => TS_KEYWORDS,
        CodeFlavor::Rust => RUST_KEYWORDS,
        CodeFlavor::Go => GO_KEYWORDS,
        CodeFlavor::Python => PY_KEYWORDS,
    };
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'#' if matches!(flavor, CodeFlavor::Python) => {
                let end = line_end(src, i);
                push_token(out, i, end, TokenKind::Comment);
                i = end;
            }
            b'/' if is_line_comment(src, i, b"//") => {
                let end = line_end(src, i);
                push_token(out, i, end, TokenKind::Comment);
                i = end;
            }
            b'/' if is_line_comment(src, i, b"/*") => {
                let end = src[i..]
                    .find("*/")
                    .map(|d| i + d + 2)
                    .unwrap_or(bytes.len());
                push_token(out, i, end, TokenKind::Comment);
                i = end;
            }
            b'"' | b'\'' | b'`' => {
                let end = quoted_end(src, i);
                push_token(out, i, end, TokenKind::String);
                i = end;
            }
            b'0'..=b'9' => {
                let end = number_end(src, i);
                push_token(out, i, end, TokenKind::Number);
                i = end;
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                let end = ident_end(src, i);
                let word = &src[i..end];
                if keywords.contains(&word) {
                    push_token(out, i, end, TokenKind::Keyword);
                } else if word.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                    push_token(out, i, end, TokenKind::Tag);
                }
                i = end;
            }
            b'{' | b'}' | b'(' | b')' | b'[' | b']' | b':' | b';' | b',' | b'=' | b'<' | b'>'
            | b'?' | b'&' | b'|' => {
                push_token(out, i, i + 1, TokenKind::Punctuation);
                i += 1;
            }
            _ => i = next_char(src, i),
        }
    }
}

// ---- PEM certificates ----------------------------------------------------

fn scan_pem(src: &str, out: &mut Vec<Token>) {
    let bytes = src.as_bytes();
    let mut line = 0;
    while line < bytes.len() {
        let end = line_end(src, line);
        let trimmed = src[line..end].trim();
        if trimmed.starts_with("-----BEGIN") || trimmed.starts_with("-----END") {
            let at = line + src[line..end].find(trimmed).unwrap_or(0);
            push_token(out, at, at + trimmed.len(), TokenKind::Tag);
        } else if let Some(colon) = trimmed.find(':') {
            let at = line + src[line..end].find(trimmed).unwrap_or(0);
            push_token(out, at, at + colon, TokenKind::Key);
        } else if !trimmed.is_empty()
            && trimmed
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'='))
        {
            let at = line + src[line..end].find(trimmed).unwrap_or(0);
            push_token(out, at, at + trimmed.len(), TokenKind::String);
        }
        line = if end < bytes.len() { end + 1 } else { end };
    }
}

// ---- JSONPath ------------------------------------------------------------

fn scan_jsonpath(src: &str, out: &mut Vec<Token>) {
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\'' | b'"' => {
                let end = quoted_end(src, i);
                push_token(out, i, end, TokenKind::String);
                i = end;
            }
            b'$' | b'@' | b'.' | b'[' | b']' | b'(' | b')' | b',' | b':' => {
                let kind = if bytes[i] == b'$' || bytes[i] == b'@' {
                    TokenKind::Variable
                } else {
                    TokenKind::Punctuation
                };
                push_token(out, i, i + 1, kind);
                i += 1;
            }
            b'*' | b'?' => {
                push_token(out, i, i + 1, TokenKind::Variable);
                i += 1;
            }
            b'0'..=b'9' => {
                let end = number_end(src, i);
                push_token(out, i, end, TokenKind::Number);
                i = end;
            }
            b'=' | b'!' | b'<' | b'>' | b'&' | b'|' => {
                let mut j = i + 1;
                while j < bytes.len() && matches!(bytes[j], b'=' | b'!' | b'<' | b'>' | b'&' | b'|')
                {
                    j += 1;
                }
                push_token(out, i, j, TokenKind::Keyword);
                i = j;
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                let end = ident_end(src, i);
                push_token(out, i, end, TokenKind::Key);
                i = end;
            }
            _ => i = next_char(src, i),
        }
    }
}

// ---- URL Query string ----------------------------------------------------

fn scan_query(src: &str, out: &mut Vec<Token>) {
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let seg_start = i;
        while i < bytes.len() && bytes[i] != b'&' {
            i += 1;
        }
        if let Some(eq) = src[seg_start..i].find('=') {
            let eq = seg_start + eq;
            if eq > seg_start {
                push_token(out, seg_start, eq, TokenKind::Key);
            }
            push_token(out, eq, eq + 1, TokenKind::Punctuation);
            let val_start = eq + 1;
            if val_start < i {
                let val = &src[val_start..i];
                let kind = if val.bytes().all(|b| b.is_ascii_digit()) && !val.is_empty() {
                    TokenKind::Number
                } else {
                    TokenKind::String
                };
                push_token(out, val_start, i, kind);
            }
        }
        if i < bytes.len() {
            push_token(out, i, i + 1, TokenKind::Punctuation);
            i += 1;
        }
    }
}

// ---- Regex pattern -------------------------------------------------------

fn scan_regex(src: &str, out: &mut Vec<Token>) {
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                let end = (i + 2).min(bytes.len());
                push_token(out, i, end, TokenKind::Keyword);
                i = end;
            }
            b'[' => {
                let mut j = i + 1;
                if j < bytes.len() && bytes[j] == b'^' {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b']' {
                    j += 1;
                }
                while j < bytes.len() && bytes[j] != b']' {
                    if bytes[j] == b'\\' {
                        j = (j + 2).min(bytes.len());
                    } else {
                        j += 1;
                    }
                }
                if j < bytes.len() {
                    j += 1;
                }
                push_token(out, i, j, TokenKind::String);
                i = j;
            }
            b'^' | b'$' | b'.' | b'*' | b'+' | b'?' | b'(' | b')' | b'{' | b'}' | b'|' => {
                push_token(out, i, i + 1, TokenKind::Variable);
                i += 1;
            }
            _ => i = next_char(src, i),
        }
    }
}

// ---- QR template ---------------------------------------------------------

fn scan_qr_template(src: &str, out: &mut Vec<Token>) {
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if is_line_comment(src, i, b"{{") {
            let end = src[i..]
                .find("}}")
                .map(|d| i + d + 2)
                .unwrap_or(bytes.len());
            push_token(out, i, end, TokenKind::Variable);
            i = end;
        } else if is_line_comment(src, i, b"http://") || is_line_comment(src, i, b"https://") {
            let end = i + if is_line_comment(src, i, b"https://") {
                8
            } else {
                7
            };
            push_token(out, i, end, TokenKind::Tag);
            i = end;
        } else if matches!(bytes[i], b'?' | b'&' | b'=') {
            push_token(out, i, i + 1, TokenKind::Punctuation);
            i += 1;
        } else {
            i = next_char(src, i);
        }
    }
}

// ---- Cron expression -----------------------------------------------------

const CRON_NAMES: &[&str] = &[
    "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC", "SUN",
    "MON", "TUE", "WED", "THU", "FRI", "SAT",
];

fn scan_cron(src: &str, out: &mut Vec<Token>) {
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if is_space(bytes[i]) {
            i += 1;
            continue;
        }
        match bytes[i] {
            b'0'..=b'9' => {
                let end = number_end(src, i);
                push_token(out, i, end, TokenKind::Number);
                i = end;
            }
            b'*' | b'?' | b'L' | b'W' | b'#' => {
                push_token(out, i, i + 1, TokenKind::Variable);
                i += 1;
            }
            b',' | b'-' | b'/' => {
                push_token(out, i, i + 1, TokenKind::Punctuation);
                i += 1;
            }
            b'a'..=b'z' | b'A'..=b'Z' => {
                let end = ident_end(src, i);
                let word = src[i..end].to_ascii_uppercase();
                if CRON_NAMES.contains(&word.as_str()) {
                    push_token(out, i, end, TokenKind::Keyword);
                }
                i = end;
            }
            _ => i = next_char(src, i),
        }
    }
}

// ---- URL ------------------------------------------------------------------

fn scan_url(src: &str, out: &mut Vec<Token>) {
    let bytes = src.as_bytes();
    let mut i = 0;
    // scheme://
    if let Some(pos) = src.find("://") {
        push_token(out, 0, pos, TokenKind::Keyword);
        push_token(out, pos, pos + 3, TokenKind::Punctuation);
        i = pos + 3;
    }
    let authority_start = i;
    while i < bytes.len() && !matches!(bytes[i], b'/' | b'?' | b'#') {
        i += 1;
    }
    if i > authority_start {
        push_token(out, authority_start, i, TokenKind::Tag);
    }
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                push_token(out, i, i + 3, TokenKind::Number);
                i += 3;
            }
            b'?' => {
                push_token(out, i, i + 1, TokenKind::Punctuation);
                i += 1;
                let q_start = i;
                while i < bytes.len() && bytes[i] != b'#' {
                    i += 1;
                }
                let mut sub = Vec::new();
                scan_query(&src[q_start..i], &mut sub);
                for tok in sub {
                    push_token(
                        out,
                        q_start + tok.range.start,
                        q_start + tok.range.end,
                        tok.kind,
                    );
                }
            }
            b'#' => {
                push_token(out, i, bytes.len(), TokenKind::Variable);
                break;
            }
            _ => i = next_char(src, i),
        }
    }
}
