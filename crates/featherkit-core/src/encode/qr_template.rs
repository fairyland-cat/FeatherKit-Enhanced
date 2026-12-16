//! Placeholder templates for QR codes.
//!
//! A template is plain text containing `{{field}}` placeholders. Users fill each field
//! with a value and the resolved text is fed to the QR encoder. This is the offline
//! equivalent of a "template QR" workflow: no cloud service, no mutable live code.

use std::collections::HashMap;

use crate::{CoreError, CoreResult};

/// A saved QR template: a display name plus text with `{{field}}` placeholders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrTemplate {
    pub name: String,
    pub content: String,
}

/// Extracts the distinct placeholder field names from `content`, in first-appearance order.
///
/// A placeholder is `{{name}}` where `name` is a non-empty run of characters excluding
/// `{`, `}`, and whitespace. Malformed or empty placeholders are ignored.
pub fn template_fields(content: &str) -> Vec<String> {
    let mut fields: Vec<String> = Vec::new();
    let bytes = content.as_bytes();
    let mut i = 0usize;
    while i + 1 < bytes.len() {
        if bytes[i] == b'{' && bytes[i + 1] == b'{' {
            if let Some(rel_end) = content[i + 2..].find("}}") {
                let end = i + 2 + rel_end;
                let name = &content[i + 2..end];
                if !name.is_empty()
                    && name
                        .chars()
                        .all(|c| !c.is_whitespace() && c != '{' && c != '}')
                    && !fields.iter().any(|f| f == name)
                {
                    fields.push(name.to_owned());
                }
                i = end + 2;
                continue;
            }
        }
        i += 1;
    }
    fields
}

/// Replaces every `{{field}}` placeholder in `content` with its value from `values`.
///
/// Returns [`CoreError::InvalidInput`] listing any fields that have no value, so a
/// partially filled template never produces a misleading QR code.
pub fn fill_template(content: &str, values: &HashMap<String, String>) -> CoreResult<String> {
    let fields = template_fields(content);
    let missing: Vec<&str> = fields
        .iter()
        .filter(|f| values.get(*f).is_none_or(|v| v.is_empty()))
        .map(String::as_str)
        .collect();
    if !missing.is_empty() {
        return Err(CoreError::invalid_input(format!(
            "Missing template values: {}",
            missing.join(", ")
        )));
    }

    let mut out = String::with_capacity(content.len());
    let mut i = 0usize;
    while i < content.len() {
        if content[i..].starts_with("{{") {
            if let Some(rel_end) = content[i + 2..].find("}}") {
                let end = i + 2 + rel_end;
                let name = &content[i + 2..end];
                if let Some(value) = values.get(name) {
                    out.push_str(value);
                } else {
                    out.push_str(&content[i..end + 2]);
                }
                i = end + 2;
                continue;
            }
        }
        let ch = content[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_distinct_fields_in_order() {
        let fields = template_fields("https://x.test/?id={{id}}&name={{name}}&id2={{id}}");
        assert_eq!(fields, vec!["id", "name"]);
    }

    #[test]
    fn ignores_malformed_placeholders() {
        assert!(template_fields("{{}} and {single} and {{a b}}").is_empty());
    }

    #[test]
    fn fills_all_placeholders_including_repeats() {
        let content = "id={{id}};again={{id}};name={{name}}";
        let mut values = HashMap::new();
        values.insert("id".to_owned(), "42".to_owned());
        values.insert("name".to_owned(), "中文".to_owned());
        assert_eq!(
            fill_template(content, &values).unwrap(),
            "id=42;again=42;name=中文"
        );
    }

    #[test]
    fn missing_values_report_error() {
        let mut values = HashMap::new();
        values.insert("id".to_owned(), "42".to_owned());
        let err = fill_template("{{id}}/{{name}}", &values).unwrap_err();
        assert!(err.to_string().contains("name"));
    }

    #[test]
    fn empty_value_counts_as_missing() {
        let mut values = HashMap::new();
        values.insert("id".to_owned(), String::new());
        assert!(fill_template("{{id}}", &values).is_err());
    }

    #[test]
    fn template_without_fields_passes_through() {
        assert_eq!(
            fill_template("https://cpui.io", &HashMap::new()).unwrap(),
            "https://cpui.io"
        );
    }
}
