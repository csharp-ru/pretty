use crate::document::{emit, Doc};
use tree_sitter::Node;

pub(crate) fn print(input: &str, tokens: &[Node<'_>]) -> String {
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
        let mut indent = 0;
        if let Some(start) = line_start {
            if gap[start..].bytes().all(|b| matches!(b, b' ' | b'\t')) {
                output.push_str(&gap[..start]);
                indent = depth;
            } else {
                output.push_str(gap);
            }
        } else {
            output.push_str(gap);
        }
        emit(&mut output, Doc::Text(text), indent);
        if token.kind() == "{" {
            depth += 1;
        }
        end = range.end;
    }
    output.push_str(&input[end..]);
    output
}
