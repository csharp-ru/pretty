//! Conservative C# indentation printer. Never rewrites tokens.
pub mod document;
mod linq;
mod parser;
mod printer;
mod validation;

use tree_sitter::Parser;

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
        Ok(Self {
            parser: parser::new()?,
        })
    }

    pub fn format(&mut self, source: &str) -> Result<String, FormatError> {
        self.run(source, false)
    }

    /// Preview query wrapping without changing existing indentation.
    /// New lines can affect compiler-provided caller information.
    pub fn preview_linq(&mut self, source: &str) -> Result<String, FormatError> {
        self.run(source, true)
    }

    fn run(&mut self, source: &str, preview: bool) -> Result<String, FormatError> {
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
        let tree = parser::parse(&mut self.parser, input)?;
        let original = parser::tokens(tree.root_node());
        let formatted = if preview {
            linq::preview(input, &original)
        } else {
            printer::print(input, &original)
        };
        if formatted != input {
            let reparsed = parser::parse(&mut self.parser, &formatted)?;
            validation::ensure_equivalent(input, &tree, &original, &formatted, &reparsed)?;
        }
        Ok(format!("{bom}{formatted}"))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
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
