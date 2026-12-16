//! Converts HTTP GET query parameters into a JSON object.
//!
//! Accepts either a full URL (`https://host/path?a=1&b=2`) or a bare query string
//! (`a=1&b=2`). Values are always kept as decoded strings and duplicate keys keep
//! the last occurrence, matching `serde_json::Map` insertion semantics.

use serde_json::{Map, Value};
use url::form_urlencoded;

use crate::{CoreError, CoreResult};

/// How the input string is interpreted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QueryInputMode {
    /// Detect automatically: a string containing `://` or starting with `?` is a URL/bare query.
    #[default]
    Auto,
    /// Always treat the input as a full URL and use only its query component.
    FullUrl,
    /// Always treat the input as a bare `key=value&...` query string.
    RawQuery,
}

/// Options for [`query_to_json`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct QueryToJsonOptions {
    pub mode: QueryInputMode,
}

/// Extracts the query string from `input` according to `mode`.
///
/// Returns an owned [`String`] because the full-URL path parses into a local
/// [`url::Url`], whose `query()` borrow cannot outlive that local.
fn extract_query(input: &str, mode: QueryInputMode) -> CoreResult<String> {
    let trimmed = input.trim();
    let effective = match mode {
        QueryInputMode::Auto => {
            if trimmed.contains("://") {
                QueryInputMode::FullUrl
            } else {
                QueryInputMode::RawQuery
            }
        }
        other => other,
    };
    match effective {
        QueryInputMode::FullUrl => {
            let parsed = url::Url::parse(trimmed)
                .map_err(|e| CoreError::invalid_input(format!("Invalid URL: {e}")))?;
            Ok(parsed.query().unwrap_or_default().to_owned())
        }
        QueryInputMode::RawQuery => Ok(trimmed.strip_prefix('?').unwrap_or(trimmed).to_owned()),
        QueryInputMode::Auto => unreachable!("Auto is resolved above"),
    }
}

/// Converts GET query parameters in `input` into a pretty-printed JSON object.
///
/// Percent escapes and `+` are decoded by [`form_urlencoded`]. All values are strings;
/// when a key appears more than once, the last value wins.
pub fn query_to_json(input: &str, opts: &QueryToJsonOptions) -> CoreResult<String> {
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    let query = extract_query(input, opts.mode)?;
    let mut map = Map::new();
    for (key, value) in form_urlencoded::parse(query.as_bytes()) {
        // Last occurrence wins: `insert` replaces any previous value for the same key.
        map.insert(key.into_owned(), Value::String(value.into_owned()));
    }
    serde_json::to_string_pretty(&Value::Object(map))
        .map_err(|e| CoreError::invalid_input(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_full_url_and_decodes() {
        let out = query_to_json(
            "https://api.example.com/v1?q=%E4%B8%AD%E6%96%87&name=a+b",
            &QueryToJsonOptions::default(),
        )
        .unwrap();
        let val: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(val["q"], "中文");
        assert_eq!(val["name"], "a b");
    }

    #[test]
    fn parses_bare_query_with_leading_question_mark() {
        let out = query_to_json("?a=1&b=two", &QueryToJsonOptions::default()).unwrap();
        let val: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(val["a"], "1");
        assert_eq!(val["b"], "two");
    }

    #[test]
    fn duplicate_key_keeps_last() {
        let out = query_to_json("tag=a&tag=b&tag=c", &QueryToJsonOptions::default()).unwrap();
        let val: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(val["tag"], "c");
    }

    #[test]
    fn values_remain_strings() {
        let out = query_to_json("n=42&ok=true&nil=null", &QueryToJsonOptions::default()).unwrap();
        let val: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(val["n"], "42");
        assert_eq!(val["ok"], "true");
        assert_eq!(val["nil"], "null");
    }

    #[test]
    fn key_without_value_becomes_empty_string() {
        let out = query_to_json("flag&name=x", &QueryToJsonOptions::default()).unwrap();
        let val: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(val["flag"], "");
        assert_eq!(val["name"], "x");
    }

    #[test]
    fn empty_input_returns_empty() {
        assert_eq!(
            query_to_json("   ", &QueryToJsonOptions::default()).unwrap(),
            ""
        );
    }

    #[test]
    fn invalid_full_url_reports_error() {
        assert!(
            query_to_json(
                "not a url with spaces",
                &QueryToJsonOptions {
                    mode: QueryInputMode::FullUrl,
                },
            )
            .is_err()
        );
    }

    #[test]
    fn explicit_modes_override_detection() {
        let raw = query_to_json(
            "https://host/p?a=1",
            &QueryToJsonOptions {
                mode: QueryInputMode::RawQuery,
            },
        )
        .unwrap();
        assert!(raw.contains("https"));
        assert!(raw.contains("a"));
    }
}
