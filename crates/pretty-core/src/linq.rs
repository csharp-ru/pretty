use crate::document::{render, Doc};
use tree_sitter::Node;

// Only walk the receiver spine. Calls inside lambda bodies are separate expressions.
fn breaks(statement: Node<'_>, input: &str) -> Option<Vec<usize>> {
    let mut call = statement.named_child(0)?;
    let mut dots = Vec::new();
    let mut query = false;
    while call.kind() == "invocation_expression" {
        let access = call.child_by_field_name("function")?;
        if access.kind() != "member_access_expression" {
            break;
        }
        let name = access.child_by_field_name("name")?;
        let dot = access.child(1)?;
        let receiver = access.child_by_field_name("expression")?;
        if dot.kind() != "." || receiver.end_byte() != dot.start_byte() {
            return None;
        }
        query |= matches!(
            &input[name.byte_range()],
            "Where" | "Select" | "OrderBy" | "SelectMany" | "GroupBy"
        );
        dots.push(dot.start_byte());
        call = receiver;
    }
    dots.reverse();
    (query && dots.len() >= 2).then_some(dots)
}

pub(crate) fn preview(input: &str, tokens: &[Node<'_>]) -> String {
    let mut result = String::new();
    let mut cursor = 0;
    for token in tokens.iter().filter(|t| t.kind() == "return") {
        let Some(stmt) = token.parent() else {
            continue;
        };
        if stmt.kind() != "return_statement" || stmt.start_byte() < cursor {
            continue;
        }
        let end = stmt.end_byte();
        let start = stmt.start_byte();
        let line = input[..start].rfind('\n').map_or(0, |i| i + 1);
        let indent = &input[line..start];
        let tail = input[end..].split('\n').next().unwrap_or_default();
        let text = &input[line..end];
        if !indent.bytes().all(|b| b == b' ')
            || !tail.trim().is_empty()
            || text.contains(['\r', '\n'])
            || text.contains("/*")
            || text.contains("//")
            || text.chars().count() <= 120
        {
            continue;
        }
        let Some(dots) = breaks(stmt, input) else {
            continue;
        };
        let mut parts = Vec::new();
        let mut from = line;
        for dot in dots {
            parts.push(Doc::Text(&input[from..dot]));
            parts.push(Doc::SoftLine);
            from = dot;
        }
        parts.push(Doc::Text(&input[from..end]));
        let layout = render(&[Doc::Group(&[Doc::Indent(&parts)])], 120);
        let eol = if tail.ends_with('\r') || input[..line].ends_with("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        result.push_str(&input[cursor..line]);
        result.push_str(&layout.replace('\n', &format!("{eol}{indent}")));
        cursor = end;
    }
    result.push_str(&input[cursor..]);
    result
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::Formatter;

    #[test]
    fn preview_preserves_bom_and_does_not_change_normal_formatting() {
        let mut formatter = Formatter::new().unwrap();
        let name = "x".repeat(110);
        let body = format!("return {name}.Where(f).First();");
        let source = format!("\u{feff}class C {{ string M() {{\n{body}\n}} }}");
        let preview = formatter.preview_linq(&source).unwrap();
        assert!(preview.starts_with('\u{feff}'));
        assert!(preview.contains("\n    .Where(f)\n    .First();"));
        assert_eq!(formatter.preview_linq(&preview).unwrap(), preview);
        assert_eq!(formatter.format(&source).unwrap().lines().count(), 3);
        assert!(formatter.preview_linq("class C {").is_err());
    }
}
