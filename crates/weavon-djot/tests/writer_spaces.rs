//! Checks how the Djot writer writes spaces, as Pandoc does. A space with no
//! space right before it is a breakable space, and each further space of a
//! run is a literal space.

use weavon_ast::{Block, Inline, Meta, Pandoc};
use weavon_core::{Context, WrapOption, WriterOptions};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn write(blocks: Vec<Block>, columns: i64, wrap: WrapOption) -> TestResult<String> {
    let doc = Pandoc {
        meta: Meta::default(),
        blocks,
    };
    let mut options = WriterOptions::default();
    options.columns = columns;
    options.wrap_text = wrap;
    let writer = weavon_djot::writer("djot").ok_or("Missing writer.")?;
    let output = writer.write(&doc, &options, &mut Context::pure())?;
    Ok(String::from_utf8(output.into_bytes())?)
}

fn s(text: &str) -> Inline {
    Inline::Str(text.into())
}

fn para(items: Vec<Inline>) -> Vec<Block> {
    vec![Block::Para(items)]
}

#[test]
fn each_space_after_a_space_is_a_literal_space_like_pandoc() -> TestResult {
    let space = || Inline::Space;
    let cases = [
        (vec![s("a"), space(), space(), s("b")], 72, "a  b"),
        (vec![s("a"), space(), space(), space(), s("b")], 72, "a   b"),
        (
            vec![s("aaaa"), space(), space(), s("bbbb")],
            6,
            "aaaa\n bbbb",
        ),
        (
            vec![s("aaaa"), space(), space(), space(), s("bbbb")],
            6,
            "aaaa\n  bbbb",
        ),
        (vec![s("a"), Inline::SoftBreak, space(), s("b")], 72, "a  b"),
        (vec![s("a"), space(), Inline::SoftBreak, s("b")], 72, "a b"),
    ];
    for (items, columns, expected) in cases {
        let output = write(para(items.clone()), columns, WrapOption::WrapAuto)?;
        assert_eq!(
            output,
            format!("{expected}\n"),
            "{items:?} at {columns} columns"
        );
    }
    let items = vec![s("aaaa"), space(), space(), s("bbbb")];
    assert_eq!(write(para(items), 6, WrapOption::WrapNone)?, "aaaa  bbbb\n");
    Ok(())
}
