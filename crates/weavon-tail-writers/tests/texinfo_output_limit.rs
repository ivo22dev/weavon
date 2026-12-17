//! Checks that the Texinfo writer stops nested tables at the output size
//! limit. Each table level writes the text of the level in it twice.

use weavon_core::{Context, WriterOptions};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn nested_tables(depth: usize) -> TestResult<weavon_ast::Pandoc> {
    let mut blocks = r#"{"t":"Para","c":[{"t":"Str","c":"x"}]}"#.to_owned();
    for _ in 0..depth {
        blocks = format!(
            r#"{{"t":"Table","c":[["",[],[]],[null,[]],[[{{"t":"AlignDefault"}},{{"t":"ColWidthDefault"}}]],[["",[],[]],[]],[[["",[],[]],0,[],[[["",[],[]],[[["",[],[]],{{"t":"AlignDefault"}},1,1,[{blocks}]]]]]]],[["",[],[]],[]]]}}"#
        );
    }
    let json = format!(r#"{{"pandoc-api-version":[1,23,1,2],"meta":{{}},"blocks":[{blocks}]}}"#);
    Ok(weavon_ast::json::from_json(&json)?)
}

fn write(doc: &weavon_ast::Pandoc, max_output_size: u64) -> TestResult<String> {
    let writer = weavon_tail_writers::writer("texinfo").ok_or("Missing writer.")?;
    let mut context = Context::pure();
    context.limits.max_output_size = max_output_size;
    let output = writer.write(doc, &WriterOptions::default(), &mut context)?;
    Ok(String::from_utf8(output.into_bytes())?)
}

#[test]
fn nested_tables_stop_with_the_output_size_error() -> TestResult {
    let depth = Context::pure().limits.max_nesting_depth - 8;
    for depth in [16, depth] {
        let doc = nested_tables(depth)?;
        let Err(error) = write(&doc, 64 << 10) else {
            return Err(format!("{depth} nested tables passed the output size limit.").into());
        };
        assert_eq!(error.to_string(), "The output exceeds the size limit.");
    }
    Ok(())
}

#[test]
fn nested_tables_below_the_output_size_limit_keep_their_text() -> TestResult {
    let doc = nested_tables(6)?;
    let output = write(&doc, 64 << 10)?;
    assert_eq!(output, write(&doc, u64::MAX)?);
    assert!(output.len() > 1000, "{output}");
    Ok(())
}
