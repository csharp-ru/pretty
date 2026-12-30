use crate::{parser, FormatError};
use tree_sitter::{Node, Tree};

pub(crate) fn ensure_equivalent(
    input: &str,
    tree: &Tree,
    original: &[Node<'_>],
    formatted: &str,
    reparsed: &Tree,
) -> Result<(), FormatError> {
    let result = parser::tokens(reparsed.root_node());
    if original.len() != result.len()
        || tree.root_node().to_sexp() != reparsed.root_node().to_sexp()
        || !original.iter().zip(&result).all(|(a, b)| {
            a.kind() == b.kind() && input[a.byte_range()] == formatted[b.byte_range()]
        })
    {
        return Err(FormatError::ChangedSyntax);
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn validate(before: &str, after: &str) -> Result<(), FormatError> {
        let mut parser = parser::new().unwrap();
        let tree = parser::parse(&mut parser, before).unwrap();
        let original = parser::tokens(tree.root_node());
        let reparsed = parser::parse(&mut parser, after).unwrap();
        ensure_equivalent(before, &tree, &original, after, &reparsed)
    }

    #[test]
    fn accepts_whitespace_only_change() {
        assert_eq!(validate("class C {}", "class C { }"), Ok(()));
    }

    #[test]
    fn rejects_changed_identifier_comment_or_literal() {
        for (before, after) in [
            ("class C {}", "class D {}"),
            ("// before\nclass C {}", "// after\nclass C {}"),
            ("class C { int X = 1; }", "class C { int X = 2; }"),
            ("class C {}", "class C { int X; }"),
        ] {
            assert_eq!(validate(before, after), Err(FormatError::ChangedSyntax));
        }
    }
}
