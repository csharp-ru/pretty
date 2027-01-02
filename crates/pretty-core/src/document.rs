//! Borrowed layout fragments. Text is opaque, including embedded newlines.
#[derive(Clone, Copy)]
pub enum Doc<'a> {
    Text(&'a str),
    Group(&'a [Doc<'a>]),
    Indent(&'a [Doc<'a>]),
    Line,
    SoftLine,
    HardLine,
}

use Doc::*;

// Bound lookahead work. A large group can always break.
fn fits(docs: &[Doc<'_>], mut remaining: usize) -> bool {
    let mut stack = vec![docs.iter()];
    for _ in 0..4096 {
        let Some(frame) = stack.last_mut() else {
            return true;
        };
        let size = match frame.next() {
            None => {
                stack.pop();
                continue;
            }
            Some(Group(body) | Indent(body)) => {
                stack.push(body.iter());
                continue;
            }
            Some(HardLine) => return false,
            Some(Line) => 1,
            Some(SoftLine) => 0,
            Some(Text(s)) => {
                let mut count = 0;
                for ch in s.chars() {
                    if matches!(ch, '\r' | '\n') || count == remaining {
                        return false;
                    }
                    count += 1;
                }
                count
            }
        };
        let Some(next) = remaining.checked_sub(size) else {
            return false;
        };
        remaining = next;
    }
    false
}

fn pad(output: &mut String, depth: usize) {
    for _ in 0..depth {
        output.push_str("    ");
    }
}

// The indentation-only C# path streams opaque fragments without allocating a tree.
pub(crate) fn emit(output: &mut String, doc: Doc<'_>, depth: usize) {
    if let Text(text) = doc {
        pad(output, depth);
        output.push_str(text);
    } else {
        output.push_str(&render(&[doc], 120));
    }
}

/// Width counts Unicode scalar values. Groups own their closing punctuation.
pub fn render(docs: &[Doc<'_>], width: usize) -> String {
    let mut out = String::new();
    let mut column = 0;
    let mut pending = false;
    let mut stack = vec![(docs.iter(), 0usize, false)];
    while let Some((frame, depth, flat)) = stack.last_mut() {
        let (depth, flat) = (*depth, *flat);
        let Some(doc) = frame.next() else {
            stack.pop();
            continue;
        };
        let start = if pending { depth * 4 } else { column };
        match doc {
            Group(body) => {
                let fits_here = flat || fits(body, width.saturating_sub(start));
                stack.push((body.iter(), depth, fits_here));
            }
            Indent(body) => stack.push((body.iter(), depth + 1, flat)),
            SoftLine if flat => {}
            Line | SoftLine | HardLine if !flat || matches!(doc, HardLine) => {
                out.push('\n');
                pending = true;
                column = 0;
            }
            Text("") => {}
            Text(_) | Line | SoftLine | HardLine => {
                let s = if let Text(s) = doc { *s } else { " " };
                emit(&mut out, Text(s), if pending { depth } else { 0 });
                pending = false;
                column = match s.rsplit_once(['\r', '\n']) {
                    Some((_, tail)) => tail.chars().count(),
                    None => start + s.chars().count(),
                };
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_call_wraps_at_the_boundary() {
        let args = [SoftLine, Text("a,"), Line, Group(&[Text("g()")])];
        let call = [Text("f("), Indent(&args), SoftLine, Text(")")];
        assert_eq!(render(&[Group(&call)], 9), "f(a, g())");
        assert_eq!(render(&[Group(&call)], 8), "f(\n    a,\n    g()\n)");
    }

    #[test]
    fn hard_break_and_opaque_text_force_expansion() {
        let body = [Text("x"), Line, Text("y\r\nz"), HardLine, Text("w")];
        assert_eq!(render(&[Group(&body)], 80), "x\ny\r\nz\nw");
    }
}
