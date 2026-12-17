//! The `Debug` text of a document.

use std::fmt::{Debug, Formatter, Result};

use crate::render::Attr;
use crate::style::{Font, StyleReq};
use crate::{Doc, Node, items, steps};

/// One step of the `Debug` text.
enum Out<'a> {
    Doc(&'a Doc),
    /// A number, a string, or a name without fields. The formatter of the
    /// caller writes it on one line with its flags.
    Value(&'a dyn Debug),
    /// Text that the flags do not change.
    Text(&'static str),
    Open(&'static str),
    Close(&'static str),
    /// The space inside the braces of a struct on one line.
    Space,
    Start,
    End {
        last: bool,
    },
}

/// Gives the text that `#[derive(Debug)]` gives for the flat list of items
/// of a concatenation, `Doc(Concat([Doc(..), ..]))`, in both the plain and
/// the alternate form, without recursion. Each number and string gets the
/// flags of the caller, such as the sign, the width and hexadecimal.
impl Debug for Doc {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let alternate = f.alternate();
        let mut depth = 0usize;
        let mut work = vec![Out::Doc(self)];
        while let Some(out) = work.pop() {
            steps::count(1);
            match out {
                Out::Doc(doc) => {
                    let (name, fields) = fields(doc);
                    let node = if fields.is_empty() {
                        vec![Out::Text(name)]
                    } else {
                        group(name, ")", fields)
                    };
                    work.extend(group("Doc(", ")", vec![node]).into_iter().rev());
                }
                Out::Value(value) => value.fmt(f)?,
                Out::Text(text) => f.write_str(text)?,
                Out::Open(name) => {
                    f.write_str(name)?;
                    depth += 1;
                    if alternate {
                        f.write_str("\n")?;
                    }
                }
                Out::Close(bracket) => {
                    depth -= 1;
                    if alternate {
                        f.write_str(&"    ".repeat(depth))?;
                    }
                    f.write_str(bracket)?;
                }
                Out::Space => {
                    if !alternate {
                        f.write_str(" ")?;
                    }
                }
                Out::Start => {
                    if alternate {
                        f.write_str(&"    ".repeat(depth))?;
                    }
                }
                Out::End { last } => {
                    if alternate {
                        f.write_str(",\n")?;
                    } else if !last {
                        f.write_str(", ")?;
                    }
                }
            }
        }
        Ok(())
    }
}

/// The name of the node of `doc` and its fields. A node without fields
/// has a name without a parenthesis.
fn fields(doc: &Doc) -> (&'static str, Vec<Vec<Out<'_>>>) {
    let inner = |doc| vec![Out::Doc(doc)];
    match &doc.0 {
        Node::Empty => ("Empty", Vec::new()),
        Node::BreakingSpace => ("BreakingSpace", Vec::new()),
        Node::CarriageReturn => ("CarriageReturn", Vec::new()),
        Node::NewLine => ("NewLine", Vec::new()),
        Node::Text(width, text) => ("Text(", vec![value(width), value(text)]),
        Node::VFill(width, text) => ("VFill(", vec![value(width), value(text)]),
        Node::AfterBreak(text) => ("AfterBreak(", vec![value(text)]),
        Node::BlankLines(count) => ("BlankLines(", vec![value(count)]),
        Node::Block(width, lines) => {
            let lines = lines.iter().map(|(spaces, line)| {
                group("(", ")", vec![value(spaces), list(line.iter().map(attr))])
            });
            ("Block(", vec![value(width), list(lines)])
        }
        Node::Concat(..) => ("Concat(", vec![list(items(doc).into_iter().map(inner))]),
        Node::Prefixed(prefix, doc) => ("Prefixed(", vec![value(prefix), inner(doc)]),
        Node::BeforeNonBlank(_, doc) => ("BeforeNonBlank(", vec![inner(doc)]),
        Node::Flush(_, doc) => ("Flush(", vec![inner(doc)]),
        Node::Styled(style, doc) => ("Styled(", vec![self::style(style), inner(doc)]),
        Node::Linked(target, doc) => ("Linked(", vec![value(target), inner(doc)]),
    }
}

fn value(value: &dyn Debug) -> Vec<Out<'_>> {
    vec![Out::Value(value)]
}

/// The steps of a tuple or a list with at least one field.
fn group<'a>(open: &'static str, close: &'static str, fields: Vec<Vec<Out<'a>>>) -> Vec<Out<'a>> {
    let count = fields.len();
    let mut out = vec![Out::Open(open)];
    for (index, field) in fields.into_iter().enumerate() {
        out.push(Out::Start);
        out.extend(field);
        out.push(Out::End {
            last: index + 1 == count,
        });
    }
    out.push(Out::Close(close));
    out
}

fn list<'a>(items: impl Iterator<Item = Vec<Out<'a>>>) -> Vec<Out<'a>> {
    let items: Vec<_> = items.collect();
    if items.is_empty() {
        vec![Out::Text("[]")]
    } else {
        group("[", "]", items)
    }
}

fn record<'a>(name: &'static str, fields: Vec<(&'static str, Vec<Out<'a>>)>) -> Vec<Out<'a>> {
    let fields = fields
        .into_iter()
        .map(|(label, field)| std::iter::once(Out::Text(label)).chain(field).collect())
        .collect();
    let mut out = group(name, "}", fields);
    out.insert(1, Out::Space);
    out.insert(out.len() - 1, Out::Space);
    out
}

fn option<T: Debug>(option: &Option<T>) -> Vec<Out<'_>> {
    match option {
        Some(inner) => group("Some(", ")", vec![value(inner)]),
        None => value(option),
    }
}

fn style(style: &StyleReq) -> Vec<Out<'_>> {
    match style {
        StyleReq::Foreground(color) => group("Foreground(", ")", vec![value(color)]),
        StyleReq::Background(color) => group("Background(", ")", vec![value(color)]),
        other => value(other),
    }
}

fn attr(attr: &Attr) -> Vec<Out<'_>> {
    record(
        "Attr {",
        vec![
            ("link: ", option(&attr.link)),
            ("font: ", font(&attr.font)),
            ("text: ", value(&attr.text)),
        ],
    )
}

fn font(font: &Font) -> Vec<Out<'_>> {
    record(
        "Font {",
        vec![
            ("bold: ", value(&font.bold)),
            ("italic: ", value(&font.italic)),
            ("underline: ", value(&font.underline)),
            ("strikeout: ", value(&font.strikeout)),
            ("foreground: ", option(&font.foreground)),
            ("background: ", option(&font.background)),
        ],
    )
}
