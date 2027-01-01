use serde_json::Value;

/// Writes a JSON value as indented text that is easy to read.
///
/// The text looks like YAML, but it is not always valid YAML. The first line
/// has no indentation. Each subsequent line starts with `indent` spaces.
pub fn write_value(out: &mut String, value: &Value, indent: usize) {
    match value {
        Value::Object(fields) if !fields.is_empty() => {
            for (i, (key, field)) in fields.iter().enumerate() {
                if i > 0 {
                    new_line(out, indent);
                }
                out.push_str(&format_text(key));
                out.push(':');
                if is_nested(field) {
                    new_line(out, indent + 2);
                } else {
                    out.push(' ');
                }
                write_value(out, field, indent + 2);
            }
        }
        Value::Array(items) if !items.is_empty() => {
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    new_line(out, indent);
                }
                out.push_str("- ");
                write_value(out, item, indent + 2);
            }
        }
        Value::String(text) => out.push_str(&format_text(text)),
        Value::Null => out.push('~'),
        other => out.push_str(&other.to_string()),
    }
}

fn new_line(out: &mut String, indent: usize) {
    out.push('\n');
    out.push_str(&" ".repeat(indent));
}

/// Returns `true` if the value is an object or an array that is not empty.
fn is_nested(value: &Value) -> bool {
    match value {
        Value::Object(fields) => !fields.is_empty(),
        Value::Array(items) => !items.is_empty(),
        _ => false,
    }
}

/// Adds quotation marks to the text if it is not clear without them.
fn format_text(text: &str) -> String {
    let is_clear = !text.is_empty()
        && text.trim() == text
        && !text.starts_with(|c| "&*?|-<>=!%@.".contains(c))
        && !text.contains(|c: char| c.is_control() || ":{}[],#`\"'\\".contains(c))
        && !["true", "false", "null", "~"].contains(&text)
        && text.parse::<f64>().is_err();
    if is_clear {
        String::from(text)
    } else {
        Value::from(text).to_string()
    }
}

#[cfg(test)]
mod test {
    use super::write_value;

    fn format(input: &str) -> String {
        let mut out = String::new();
        write_value(&mut out, &serde_json::from_str(input).unwrap(), 0);
        out
    }

    #[test]
    fn keeps_field_order_and_numbers() {
        let output = format(r#"{"z":1.0,"a":12345678901234567890123,"m":-0.10}"#);
        assert_eq!(output, "z: 1.0\na: 12345678901234567890123\nm: -0.10");
    }

    #[test]
    fn indents_nested_values() {
        let output = format(r#"{"a":{"b":[1,{"c":2,"d":[]},[3,4]]},"e":{},"f":null}"#);
        let expected = "a:\n  b:\n    - 1\n    - c: 2\n      d: []\n    - - 3\n      - 4\ne: {}\nf: ~";
        assert_eq!(output, expected);
    }

    #[test]
    fn adds_quotation_marks_only_when_necessary() {
        let output = format(r#"["plain text","","123","true"," x","a: b","one\ntwo"]"#);
        let expected = "- plain text\n- \"\"\n- \"123\"\n- \"true\"\n- \" x\"\n- \"a: b\"\n- \"one\\ntwo\"";
        assert_eq!(output, expected);
    }
}
