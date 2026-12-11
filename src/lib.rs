//! Strict, single-line dotenv validation. Values are discarded during parsing.
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub kind: &'static str,
    pub source: &'static str,
    pub key: Option<String>,
    pub line: Option<usize>,
}

#[derive(Debug, Default)]
pub struct Document {
    pub keys: BTreeMap<String, (bool, usize)>,
    pub findings: Vec<Finding>,
}

pub fn parse(input: &str, source: &'static str) -> Document {
    let mut doc = Document::default();
    for (index, raw) in input.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = index + 1;
        let text = raw.trim();
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        let text = text
            .strip_prefix("export ")
            .or_else(|| text.strip_prefix("export\t"))
            .unwrap_or(text)
            .trim_start();
        let invalid = || Finding {
            kind: "invalid_syntax",
            source,
            key: None,
            line: Some(line),
        };
        let Some((key, value)) = text.split_once('=') else {
            doc.findings.push(invalid());
            break;
        };
        let key = key.trim();
        let valid_key = !key.is_empty()
            && key.bytes().enumerate().all(|(i, b)| {
                b == b'_' || b.is_ascii_alphabetic() || (i > 0 && b.is_ascii_digit())
            });
        if !valid_key {
            doc.findings.push(invalid());
            break;
        }
        let Some(empty) = value_empty(value.trim()) else {
            doc.findings.push(invalid());
            // Subsequent lines may belong to a malformed or unsupported multiline
            // value. Do not reinterpret their contents as reportable key names.
            break;
        };
        if doc.keys.contains_key(key) {
            doc.findings.push(Finding {
                kind: "duplicate_key",
                source,
                key: Some(key.into()),
                line: Some(line),
            });
        } else {
            doc.keys.insert(key.into(), (empty, line));
        }
    }
    doc
}

fn value_empty(value: &str) -> Option<bool> {
    if value.contains('\0') || value.chars().any(|c| c.is_control() && c != '\t') {
        return None;
    }
    let Some(quote @ ('\'' | '"')) = value.chars().next() else {
        let end = value
            .char_indices()
            .find(|&(i, c)| c == '#' && (i == 0 || value[..i].ends_with(char::is_whitespace)))
            .map_or(value.len(), |(i, _)| i);
        return Some(value[..end].trim().is_empty());
    };
    let mut escaped = false;
    for (i, c) in value.char_indices().skip(1) {
        if escaped {
            escaped = false;
            continue;
        }
        if c == '\\' && quote == '"' {
            escaped = true;
            continue;
        }
        if c == quote {
            let rest = &value[i + c.len_utf8()..];
            if !rest.is_empty()
                && (!rest.starts_with(char::is_whitespace) || !rest.trim().starts_with('#'))
            {
                return None;
            }
            return Some(value[1..i].is_empty());
        }
    }
    None
}

pub fn compare(example: Document, actual: Document, allow_extra: bool) -> Vec<Finding> {
    let mut out = example.findings;
    out.extend(actual.findings);
    for key in example.keys.keys() {
        if !actual.keys.contains_key(key) {
            out.push(Finding {
                kind: "missing_key",
                source: "env",
                key: Some(key.clone()),
                line: None,
            });
        }
    }
    for (key, &(empty, line)) in &actual.keys {
        if !allow_extra && !example.keys.contains_key(key) {
            out.push(Finding {
                kind: "extra_key",
                source: "env",
                key: Some(key.clone()),
                line: Some(line),
            });
        }
        if empty {
            out.push(Finding {
                kind: "empty_value",
                source: "env",
                key: Some(key.clone()),
                line: Some(line),
            });
        }
    }
    out
}

pub fn json(findings: &[Finding]) -> String {
    // All strings are controlled enums or validated ASCII identifiers.
    let rows: Vec<_> = findings
        .iter()
        .map(|f| {
            format!(
                "{{\"kind\":\"{}\",\"source\":\"{}\",\"key\":{},\"line\":{}}}",
                f.kind,
                f.source,
                f.key.as_ref().map_or("null".into(), |s| format!("\"{s}\"")),
                f.line.map_or("null".into(), |n| n.to_string())
            )
        })
        .collect();
    format!(
        "{{\"schema_version\":1,\"passed\":{},\"finding_count\":{},\"findings\":[{}]}}",
        findings.is_empty(),
        findings.len(),
        rows.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn syntax_and_comments() {
        let d = parse(
            "\u{feff}# hi\r\nexport A = hello # note\r\nB='x#y'\nC=\"escaped\\\"quote\" # ok\nD=abc#def\n",
            "env",
        );
        assert!(d.findings.is_empty());
        assert_eq!(d.keys.len(), 4);
    }
    #[test]
    fn empty_forms() {
        for value in ["", "  ", "''", "\"\"", " # comment"] {
            assert!(parse(&format!("A={value}"), "env").keys["A"].0);
        }
        assert!(!parse("A=' '", "env").keys["A"].0);
    }
    #[test]
    fn rejects_unsupported_without_leaking_values() {
        for line in [
            "A=\"SECRET",
            "1BAD=SECRET",
            "SECRET",
            "A='SECRET'junk",
            "A=x\0SECRET",
            "A='SECRET' #\u{1b}",
        ] {
            let d = parse(line, "env");
            assert_eq!(d.findings.len(), 1);
            assert!(!json(&d.findings).contains("SECRET"));
        }
    }
    #[test]
    fn duplicate_keeps_first() {
        let d = parse("A=one\nA=", "env");
        assert_eq!(d.findings[0].line, Some(2));
        assert!(!d.keys["A"].0);
    }
    #[test]
    fn compares_deterministically() {
        let out = compare(
            parse("B=\nA=\n", "example"),
            parse("C=\nA=ok", "env"),
            false,
        );
        assert_eq!(
            out.iter().map(|f| f.kind).collect::<Vec<_>>(),
            ["missing_key", "extra_key", "empty_value"]
        );
        assert_eq!(out[0].key.as_deref(), Some("B"));
    }
    #[test]
    fn allow_extra_does_not_hide_empty() {
        let out = compare(parse("A=", "example"), parse("A=ok\nB=", "env"), true);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].kind, "empty_value");
    }
    #[test]
    fn values_are_never_interpolated_or_retained() {
        let d = parse(
            "A=$(SECRET_COMMAND)\nB=${SECRET_VAR}\nC=SECRET_TOKEN",
            "env",
        );
        assert_eq!(d.keys.len(), 3);
        assert!(!format!("{d:?}").contains("SECRET"));
    }
    #[test]
    fn valid_json_empty() {
        assert_eq!(
            json(&[]),
            "{\"schema_version\":1,\"passed\":true,\"finding_count\":0,\"findings\":[]}"
        );
    }

    #[test]
    fn syntax_errors_stop_parsing_but_preserve_earlier_keys() {
        for invalid in [
            "BROKEN",
            "1BAD=value",
            "BROKEN=\"open",
            "BROKEN='closed'junk",
        ] {
            let document = parse(
                &format!("SAFE=ok\n{invalid}\nPRIVATE_SENTINEL=hidden\n"),
                "env",
            );
            assert_eq!(document.keys.len(), 1);
            assert!(document.keys.contains_key("SAFE"));
            assert_eq!(document.findings.len(), 1);
            assert_eq!(document.findings[0].line, Some(2));
            assert!(!format!("{document:?}").contains("PRIVATE_SENTINEL"));
        }
    }
}
