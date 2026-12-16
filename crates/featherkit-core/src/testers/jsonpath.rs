//! RFC 9535 JSONPath query evaluator and path suggestions.

use std::collections::HashSet;

use serde_json::Value;
use serde_json_path::JsonPath;

use crate::format::json::{JsonIndent, parse_json, serialize_value};
use crate::{CoreError, CoreResult};

/// Maximum recursion depth when generating path suggestions.
const SUGGEST_MAX_DEPTH: usize = 6;
/// Maximum number of visited nodes when generating path suggestions.
const SUGGEST_MAX_NODES: usize = 2000;

/// Outcome of a JSONPath evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonPathOutput {
    pub match_count: usize,
    pub formatted_json: String,
}

/// Evaluates an RFC 9535 JSONPath `query` against a JSON document string.
pub fn query_jsonpath(json_input: &str, query: &str) -> CoreResult<JsonPathOutput> {
    if json_input.trim().is_empty() || query.trim().is_empty() {
        return Ok(JsonPathOutput {
            match_count: 0,
            formatted_json: String::new(),
        });
    }

    let doc = parse_json(json_input)?;
    let path = JsonPath::parse(query.trim())
        .map_err(|err| CoreError::invalid_input(format!("Invalid JSONPath: {err}")))?;
    let nodes = path.query(&doc);
    let matches: Vec<Value> = nodes.all().into_iter().cloned().collect();
    let match_count = matches.len();
    let formatted_json = serialize_value(&Value::Array(matches), JsonIndent::TwoSpaces)?;

    Ok(JsonPathOutput {
        match_count,
        formatted_json,
    })
}

/// A single JSONPath suggestion derived from the document structure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathSuggestion {
    /// Suggested path, e.g. `$.store.book[*].author`.
    pub path: String,
    /// Whether the target value is a leaf (scalar) rather than an object/array.
    pub is_leaf: bool,
}

/// Formats an object key as an RFC 9535 path segment (`.key` or `['key']`).
fn append_key(base: &str, key: &str) -> String {
    let mut chars = key.chars();
    let simple = chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_');
    if simple {
        format!("{base}.{key}")
    } else {
        let escaped = key.replace('\\', "\\\\").replace('\'', "\\'");
        format!("{base}['{escaped}']")
    }
}

/// Returns a compact structural signature so equivalent array elements collapse to one `[*]` path.
fn signature(value: &Value, depth: usize) -> String {
    if depth == 0 {
        return "?".to_owned();
    }
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(_) => "bool".to_owned(),
        Value::Number(_) => "number".to_owned(),
        Value::String(_) => "string".to_owned(),
        Value::Array(items) => {
            let mut sigs: Vec<String> = items.iter().map(|v| signature(v, depth - 1)).collect();
            sigs.sort();
            sigs.dedup();
            format!("[{}]", sigs.join(","))
        }
        Value::Object(map) => {
            let mut parts: Vec<String> = map
                .iter()
                .map(|(k, v)| format!("{k}:{}", signature(v, depth - 1)))
                .collect();
            parts.sort();
            format!("{{{}}}", parts.join(","))
        }
    }
}

fn collect_paths(
    value: &Value,
    path: &str,
    depth: usize,
    expand_arrays: bool,
    nodes: &mut usize,
    out: &mut Vec<PathSuggestion>,
) {
    if depth > SUGGEST_MAX_DEPTH || *nodes >= SUGGEST_MAX_NODES {
        return;
    }
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                if *nodes >= SUGGEST_MAX_NODES {
                    return;
                }
                *nodes += 1;
                let child_path = append_key(path, key);
                let is_leaf = !child.is_object() && !child.is_array();
                out.push(PathSuggestion {
                    path: child_path.clone(),
                    is_leaf,
                });
                collect_paths(child, &child_path, depth + 1, expand_arrays, nodes, out);
            }
        }
        Value::Array(items) => {
            if expand_arrays {
                for (index, child) in items.iter().enumerate() {
                    if *nodes >= SUGGEST_MAX_NODES {
                        return;
                    }
                    *nodes += 1;
                    let child_path = format!("{path}[{index}]");
                    let is_leaf = !child.is_object() && !child.is_array();
                    out.push(PathSuggestion {
                        path: child_path.clone(),
                        is_leaf,
                    });
                    collect_paths(child, &child_path, depth + 1, expand_arrays, nodes, out);
                }
            } else {
                let mut seen = HashSet::new();
                for child in items {
                    if *nodes >= SUGGEST_MAX_NODES {
                        return;
                    }
                    let sig = signature(child, 3);
                    if !seen.insert(sig) {
                        continue;
                    }
                    *nodes += 1;
                    let child_path = format!("{path}[*]");
                    let is_leaf = !child.is_object() && !child.is_array();
                    out.push(PathSuggestion {
                        path: child_path.clone(),
                        is_leaf,
                    });
                    collect_paths(child, &child_path, depth + 1, expand_arrays, nodes, out);
                }
            }
        }
        _ => {}
    }
}

/// Generates JSONPath suggestions from the structure of `json_input`.
///
/// `prefix` filters results by case-insensitive substring match. `expand_arrays = false`
/// collapses homogeneous array elements into a single `[*]` path; `true` lists explicit
/// indices. Results are deduplicated, sorted by path length then lexicographically, and
/// capped at `limit`. Traversal is bounded by depth and node limits so large documents
/// never stall the UI.
pub fn suggest_paths(
    json_input: &str,
    prefix: &str,
    limit: usize,
    expand_arrays: bool,
) -> CoreResult<Vec<PathSuggestion>> {
    if json_input.trim().is_empty() {
        return Ok(Vec::new());
    }
    let doc = parse_json(json_input)?;
    let mut collected = Vec::new();
    let mut nodes = 0usize;
    collect_paths(&doc, "$", 0, expand_arrays, &mut nodes, &mut collected);

    let query = prefix.trim().to_lowercase();
    let mut seen = HashSet::new();
    let mut result: Vec<PathSuggestion> = collected
        .into_iter()
        .filter(|item| query.is_empty() || item.path.to_lowercase().contains(&query))
        .filter(|item| seen.insert(item.path.clone()))
        .collect();
    result.sort_by(|a, b| {
        a.path
            .len()
            .cmp(&b.path.len())
            .then_with(|| a.path.cmp(&b.path))
    });
    result.truncate(limit);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_rfc9535_jsonpath() {
        let json =
            r#"{"store":{"book":[{"author":"Ada","price":10},{"author":"Bob","price":25}]}}"#;
        let out = query_jsonpath(json, "$.store.book[?@.price > 15].author").unwrap();
        assert_eq!(out.match_count, 1);
        assert!(out.formatted_json.contains("Bob"));
    }

    #[test]
    fn invalid_path_returns_error() {
        assert!(query_jsonpath("{}", "$[[bad").is_err());
    }

    #[test]
    fn suggests_paths_from_structure() {
        let json =
            r#"{"store":{"book":[{"author":"Ada","price":10},{"author":"Bob","price":25}]}}"#;
        let all = suggest_paths(json, "", 50, false).unwrap();
        let paths: Vec<&str> = all.iter().map(|s| s.path.as_str()).collect();
        assert!(paths.contains(&"$.store"));
        assert!(paths.contains(&"$.store.book"));
        assert!(paths.contains(&"$.store.book[*].author"));
        // Homogeneous array elements collapse to a single [*] path.
        assert_eq!(
            paths
                .iter()
                .filter(|p| **p == "$.store.book[*].author")
                .count(),
            1
        );
    }

    #[test]
    fn suggestion_prefix_filters_case_insensitively() {
        let json = r#"{"name":"Ada","age":30,"City":"NY"}"#;
        let out = suggest_paths(json, "city", 50, false).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].path, "$.City");
        assert!(out[0].is_leaf);
    }

    #[test]
    fn expand_arrays_lists_explicit_indices() {
        let json = r#"{"a":[1,2,3]}"#;
        let out = suggest_paths(json, "", 50, true).unwrap();
        let paths: Vec<&str> = out.iter().map(|s| s.path.as_str()).collect();
        assert!(paths.contains(&"$.a[0]"));
        assert!(paths.contains(&"$.a[2]"));
        assert!(!paths.contains(&"$.a[*]"));
    }

    #[test]
    fn special_keys_use_bracket_notation() {
        let json = r#"{"user-info":{"first name":"Ada"}}"#;
        let out = suggest_paths(json, "", 50, false).unwrap();
        let paths: Vec<&str> = out.iter().map(|s| s.path.as_str()).collect();
        assert!(paths.contains(&"$['user-info']"));
        assert!(paths.contains(&"$['user-info']['first name']"));
    }

    #[test]
    fn invalid_or_empty_json_yields_no_suggestions() {
        assert!(suggest_paths("  ", "", 50, false).unwrap().is_empty());
        assert!(suggest_paths("{bad", "", 50, false).is_err());
    }
}
