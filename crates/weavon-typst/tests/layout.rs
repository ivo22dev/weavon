//! Checks blank lines and escapes of the Typst writer. Each expected text is
//! the output of the Pandoc oracle for the same document.

use weavon_ast::{Attr, Block, Format, Inline, ListAttributes, Pandoc};
use weavon_core::{Context, Output, WriterOptions};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn write(blocks: Vec<Block>) -> TestResult<String> {
    let doc = Pandoc {
        blocks,
        ..Pandoc::default()
    };
    let writer = weavon_typst::writer("typst").ok_or("Missing writer.")?;
    let Output::Text(mut text) =
        writer.write(&doc, &WriterOptions::default(), &mut Context::pure())?
    else {
        return Err("Expected text output.".into());
    };
    if !text.ends_with('\n') {
        text.push('\n');
    }
    Ok(text.to_string())
}

fn check(cases: Vec<(Vec<Block>, &str)>) -> TestResult {
    let mut wrong = Vec::new();
    for (blocks, expected) in cases {
        let actual = write(blocks.clone())?;
        if actual != expected {
            wrong.push((blocks, expected, actual));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

fn s(text: &str) -> Vec<Inline> {
    vec![Inline::Str(text.into())]
}

fn plain(text: &str) -> Block {
    Block::Plain(s(text))
}

fn para(text: &str) -> Block {
    Block::Para(s(text))
}

fn raw(text: &str) -> Block {
    Block::raw_block(Format::new("typst"), text.into())
}

fn header(id: &str, text: &str) -> Block {
    Block::header(1, Attr::new(id, vec![], vec![]), s(text))
}

fn div(id: &str, blocks: Vec<Block>) -> Block {
    Block::div(Attr::new(id, vec![], vec![]), blocks)
}

fn definitions(items: Vec<(&str, Vec<Vec<Block>>)>) -> Block {
    Block::DefinitionList(items.into_iter().map(|(t, d)| (s(t), d)).collect())
}

#[test]
fn a_list_is_loose_when_an_item_starts_with_a_block_that_is_not_text_or_a_tight_list() -> TestResult
{
    let bullets = Block::BulletList;
    let ordered = |items| Block::ordered_list(ListAttributes::default(), items);
    check(vec![
        (
            vec![bullets(vec![vec![raw("#r")], vec![plain("b")]])],
            "- #r\n\n- b\n",
        ),
        (
            vec![ordered(vec![vec![raw("#r")], vec![plain("b")]])],
            "+ #r\n\n+ b\n",
        ),
        (
            vec![bullets(vec![
                vec![plain("a")],
                vec![plain("b")],
                vec![raw("#r")],
            ])],
            "- a\n\n- b\n\n- #r\n",
        ),
        (
            vec![bullets(vec![vec![raw("#r"), plain("a")], vec![plain("b")]])],
            "- #r\n  a\n\n- b\n",
        ),
        (
            vec![bullets(vec![vec![Block::HorizontalRule], vec![plain("b")]])],
            "- \n\n  #divider()\n\n- b\n",
        ),
        (
            vec![bullets(vec![vec![header("", "a")], vec![plain("b")]])],
            "- = a\n\n- b\n",
        ),
        (
            vec![bullets(vec![
                vec![div("", vec![plain("a")])],
                vec![plain("b")],
            ])],
            "- #block[\n  a\n  ]\n\n- b\n",
        ),
        (
            vec![bullets(vec![
                vec![bullets(vec![vec![raw("#r")]])],
                vec![plain("b")],
            ])],
            "- - #r\n\n- b\n",
        ),
        (
            vec![bullets(vec![
                vec![ordered(vec![vec![plain("a")]])],
                vec![plain("b")],
            ])],
            "- + a\n- b\n",
        ),
        (vec![bullets(vec![vec![], vec![plain("b")]])], "-\n- b\n"),
        (
            vec![bullets(vec![vec![plain("a"), para("c")], vec![plain("b")]])],
            "- a\n  c\n- b\n",
        ),
        (
            vec![definitions(vec![
                ("t", vec![vec![para("d")]]),
                ("u", vec![vec![plain("d")]]),
            ])],
            "/ t: #block[\nd\n]\n\n/ u: d\n",
        ),
        (
            vec![definitions(vec![
                ("t", vec![vec![plain("d")]]),
                ("u", vec![vec![plain("d")]]),
                ("v", vec![vec![raw("#r")]]),
            ])],
            "/ t: d\n\n/ u: d\n\n/ v: #block[\n#r\n]\n",
        ),
        (
            vec![definitions(vec![
                ("t", vec![vec![plain("d")], vec![para("e")]]),
                ("u", vec![vec![plain("d")]]),
            ])],
            "/ t: #block[\nd\n\ne\n]\n\n/ u: d\n",
        ),
        (
            vec![definitions(vec![
                ("t", vec![vec![bullets(vec![vec![plain("a")]])]]),
                ("u", vec![vec![plain("d")]]),
            ])],
            "/ t: #block[\n- a\n]\n/ u: d\n",
        ),
        (
            vec![definitions(vec![
                ("t", vec![]),
                ("u", vec![vec![plain("d")]]),
            ])],
            "/ t: #block[\n]\n/ u: d\n",
        ),
    ])
}
