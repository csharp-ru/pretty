//! Conservative C# indentation printer. Never rewrites tokens.
use tree_sitter::{Node, Parser, Tree};

#[derive(Debug, PartialEq, Eq)]
pub enum FormatError {
    InvalidSyntax,
    UnsupportedDirective,
    ParserUnavailable,
    ChangedSyntax,
}

impl std::fmt::Display for FormatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidSyntax => "invalid or unsupported C# syntax",
            Self::UnsupportedDirective => "preprocessor directives are not supported yet",
            Self::ParserUnavailable => "C# parser unavailable",
            Self::ChangedSyntax => "printer changed syntax; refusing to write",
        })
    }
}

impl std::error::Error for FormatError {}

pub struct Formatter {
    parser: Parser,
}

impl Formatter {
    pub fn new() -> Result<Self, FormatError> {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
            .map_err(|_| FormatError::ParserUnavailable)?;
        Ok(Self { parser })
    }

    fn parse(&mut self, source: &str) -> Result<Tree, FormatError> {
        let tree = self
            .parser
            .parse(source, None)
            .ok_or(FormatError::ParserUnavailable)?;
        if tree.root_node().has_error() {
            return Err(FormatError::InvalidSyntax);
        }
        Ok(tree)
    }

    pub fn format(&mut self, source: &str) -> Result<String, FormatError> {
        // Preserve BOM and all original line endings.
        let (bom, input) = match source.strip_prefix('\u{feff}') {
            Some(input) => ("\u{feff}", input),
            None => ("", source),
        };
        // Deliberately conservative, including # at the start of a literal line.
        if input
            .split(['\n', '\r', '\u{0085}', '\u{2028}', '\u{2029}'])
            .any(|line| line.trim_start().starts_with('#'))
        {
            return Err(FormatError::UnsupportedDirective);
        }
        let tree = self.parse(input)?;
        let original = tokens(tree.root_node());
        let formatted = print(input, &original);
        if formatted != input {
            let reparsed = self.parse(&formatted)?;
            let result = tokens(reparsed.root_node());
            if tree.root_node().to_sexp() != reparsed.root_node().to_sexp()
                || !original.iter().zip(&result).all(|(a, b)| {
                    a.kind() == b.kind() && input[a.byte_range()] == formatted[b.byte_range()]
                })
                || original.len() != result.len()
            {
                return Err(FormatError::ChangedSyntax);
            }
        }
        Ok(format!("{bom}{formatted}"))
    }
}

// String contents (including raw/interpolated/verbatim strings) and comments
// are opaque. Never edit whitespace inside any of these nodes.
fn tokens(root: Node<'_>) -> Vec<Node<'_>> {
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

fn print(input: &str, tokens: &[Node<'_>]) -> String {
    let mut output = String::with_capacity(input.len());
    let mut end = 0;
    let mut depth = 0usize;

    for token in tokens {
        let range = token.byte_range();
        let gap = &input[end..range.start];
        let text = &input[range.clone()];
        if token.kind() == "}" {
            depth = depth.saturating_sub(1);
        }

        // Only replace horizontal whitespace at a physical line start.
        // Preserve all other trivia, including blank lines and inline spacing.
        let prefix = gap.rfind('\n').map(|index| index + 1);
        let line_start = prefix.or_else(|| (end == 0).then_some(0));
        if let Some(start) = line_start {
            if gap[start..].bytes().all(|b| matches!(b, b' ' | b'\t')) {
                output.push_str(&gap[..start]);
                for _ in 0..depth {
                    output.push_str("    ");
                }
            } else {
                output.push_str(gap);
            }
        } else {
            output.push_str(gap);
        }
        output.push_str(text);
        if token.kind() == "{" {
            depth += 1;
        }
        end = range.end;
    }
    output.push_str(&input[end..]);
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    fn format(input: &str) -> Result<String, FormatError> {
        Formatter::new().unwrap().format(input)
    }

    #[test]
    fn indents_nested_blocks_idempotently() {
        let input = "class C\n{\nvoid M()\n{\nreturn;\n}\n}\n";
        let expected = "class C\n{\n    void M()\n    {\n        return;\n    }\n}\n";
        assert_eq!(format(input).unwrap(), expected);
        assert_eq!(format(expected).unwrap(), expected);
    }

    #[test]
    fn preserves_literals_comments_bom_and_crlf() {
        let input = "\u{feff}class C\r\n{\r\nstring S = @\"a\r\n  b\";\r\n/* a\r\n b */\r\n}\r\n";
        let expected =
            "\u{feff}class C\r\n{\r\n    string S = @\"a\r\n  b\";\r\n    /* a\r\n b */\r\n}\r\n";
        assert_eq!(format(input).unwrap(), expected);
        assert_eq!(format(expected).unwrap(), expected);
    }

    #[test]
    fn preserves_raw_and_interpolated_strings() {
        let input =
            "class C\n{\nstring S = \"\"\"\n  abc\n  \"\"\";\nstring T = $\"{1 + 2}\";\n}\n";
        let output = format(input).unwrap();
        assert!(output.contains("\"\"\"\n  abc\n  \"\"\""));
        assert!(output.contains("$\"{1 + 2}\""));
        assert_eq!(format(&output).unwrap(), output);
    }

    #[test]
    fn rejects_invalid_syntax_and_directives() {
        assert_eq!(format("class C {"), Err(FormatError::InvalidSyntax));
        assert_eq!(
            format("#if DEBUG\n#endif\n"),
            Err(FormatError::UnsupportedDirective)
        );
    }

    #[test]
    fn preserves_empty_and_inline_sources() {
        for input in ["", " \n", "class C { int X = 1; }", "// hi\n"] {
            assert_eq!(format(input).unwrap(), input);
        }
    }
}
