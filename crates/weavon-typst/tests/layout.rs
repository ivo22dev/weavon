//! Checks blank lines and escapes of the Typst writer. Each expected text is
//! the output of the Pandoc oracle for the same document.

use weavon_ast::{
    Attr, Block, Caption, Cell, ColSpec, Format, Inline, ListAttributes, Pandoc, Row, Table,
    TableBody,
};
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

/// A table with one cell, and the text that the oracle writes for it.
fn cell(content: Vec<Block>, written: &str) -> (Vec<Block>, String) {
    let table = Table {
        col_specs: vec![ColSpec::default()],
        bodies: vec![TableBody {
            body: vec![Row {
                cells: vec![Cell {
                    content,
                    ..Cell::default()
                }],
                ..Row::default()
            }],
            ..TableBody::default()
        }],
        ..Table::default()
    };
    let text = format!(
        "#figure(\n  align(center)[#table(\n    columns: 1,\n    align: (auto,),\n    {written},\n  )]\n  , kind: table\n  )\n"
    );
    (vec![Block::Table(Box::new(table))], text)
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

#[test]
fn an_empty_paragraph_at_the_end_of_a_cell_or_figure_keeps_its_blank_line() -> TestResult {
    let empty = || Block::Para(vec![]);
    let cells = [
        cell(vec![empty()], "[\n\n    ]"),
        cell(vec![plain("a"), empty()], "[a\n\n    ]"),
        cell(vec![plain("a"), empty(), empty()], "[a\n\n    ]"),
        cell(vec![header("", "h"), empty()], "[= h\n\n    ]"),
        cell(vec![header("x", "h"), empty()], "[= h\n    <x>\n\n    ]"),
        cell(vec![raw("#r"), empty()], "[#r\n\n    ]"),
        cell(
            vec![div("", vec![plain("d")]), empty()],
            "[#block[\n    d\n    ]\n\n    ]",
        ),
    ];
    let mut cases: Vec<(Vec<Block>, &str)> = cells
        .iter()
        .map(|(blocks, text)| (blocks.clone(), text.as_str()))
        .collect();
    cases.push((
        vec![Block::figure(
            Attr::default(),
            Caption::default(),
            vec![plain("f"), plain("g"), empty()],
        )],
        "#figure([f\n  g\n\n  ],\n  caption: [\n  ]\n)\n",
    ));
    check(cases)
}

#[test]
fn a_div_that_starts_with_a_heading_ends_a_cell_like_its_last_block() -> TestResult {
    let section = |id: &str, blocks: Vec<Block>| {
        let mut all = vec![header("", "H")];
        all.extend(blocks);
        div(id, all)
    };
    let cells = [
        cell(vec![section("", vec![])], "[= H\n    ]"),
        cell(vec![section("d", vec![])], "[= H\n    <d>]"),
        cell(
            vec![section("", vec![header("", "g")])],
            "[= H\n    = g\n    ]",
        ),
        cell(
            vec![section("d", vec![header("", "g")])],
            "[= H\n    <d>\n    = g\n    ]",
        ),
        cell(
            vec![section("", vec![header("g", "g")])],
            "[= H\n    = g\n    <g>]",
        ),
        cell(
            vec![section("", vec![div("", vec![header("", "g")])])],
            "[= H\n    = g\n    ]",
        ),
        cell(
            vec![div("", vec![section("", vec![])])],
            "[#block[\n    = H\n    ]]",
        ),
        cell(vec![section("", vec![para("p")])], "[= H\n    p\n\n    ]"),
        cell(vec![section("", vec![plain("p")])], "[= H\n    p]"),
    ];
    let mut cases: Vec<(Vec<Block>, &str)> = cells
        .iter()
        .map(|(blocks, text)| (blocks.clone(), text.as_str()))
        .collect();
    cases.extend([
        (
            vec![Block::figure(
                Attr::default(),
                Caption::default(),
                vec![section("", vec![])],
            )],
            "#figure([= H\n  ],\n  caption: [\n  ]\n)\n",
        ),
        (vec![section("", vec![]), para("z")], "= H\nz\n"),
        (
            vec![
                Block::div(
                    Attr::new("", vec!["x".into()], vec![]),
                    vec![Block::header(2, Attr::default(), s("Head"))],
                ),
                para("after"),
            ],
            "== Head\nafter\n",
        ),
    ]);
    check(cases)
}
