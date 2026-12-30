use crate::FormatError;
use tree_sitter::{Node, Parser, Tree};

pub(crate) fn new() -> Result<Parser, FormatError> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .map_err(|_| FormatError::ParserUnavailable)?;
    Ok(parser)
}

pub(crate) fn parse(parser: &mut Parser, source: &str) -> Result<Tree, FormatError> {
    let tree = parser
        .parse(source, None)
        .ok_or(FormatError::ParserUnavailable)?;
    if tree.root_node().has_error() {
        return Err(FormatError::InvalidSyntax);
    }
    Ok(tree)
}

// String contents (including raw/interpolated/verbatim strings) and comments
// are opaque. Never edit whitespace inside any of these nodes.
pub(crate) fn tokens(root: Node<'_>) -> Vec<Node<'_>> {
    let mut result = Vec::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        let kind = node.kind();
        if node.child_count() == 0
            || kind.contains("string")
            || kind.contains("comment")
            || kind == "character_literal"
        {
            result.push(node);
        } else {
            for index in (0..node.child_count()).rev() {
                if let Some(child) = node.child(index) {
                    stack.push(child);
                }
            }
        }
    }
    result
}
