use super::*;

#[test]
fn data_uri_alone_latex() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Image", "c": [["", [], []], [], ["data:image/png;base64,iVBORw0KGgo=", ""]]}]}]}"###;
    let expected = r###""###;
    assert_eq!(
        render(input, "latex", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_alone_beamer() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Image", "c": [["", [], []], [], ["data:image/png;base64,iVBORw0KGgo=", ""]]}]}]}"###;
    let expected = r###"\begin{frame}
\end{frame}"###;
    assert_eq!(
        render(input, "beamer", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_in_text_latex() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Str", "c": "before"}, {"t": "Space"}, {"t": "Image", "c": [["", [], []], [], ["data:image/png;base64,iVBORw0KGgo=", ""]]}, {"t": "Space"}, {"t": "Str", "c": "after"}]}]}"###;
    let expected = r###"before after"###;
    assert_eq!(
        render(input, "latex", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_in_text_beamer() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Str", "c": "before"}, {"t": "Space"}, {"t": "Image", "c": [["", [], []], [], ["data:image/png;base64,iVBORw0KGgo=", ""]]}, {"t": "Space"}, {"t": "Str", "c": "after"}]}]}"###;
    let expected = r###"\begin{frame}
before after
\end{frame}"###;
    assert_eq!(
        render(input, "beamer", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_figure_latex() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Figure", "c": [["", [], []], [null, [{"t": "Plain", "c": [{"t": "Str", "c": "caption"}]}]], [{"t": "Plain", "c": [{"t": "Image", "c": [["", [], []], [{"t": "Str", "c": "caption"}], ["data:image/png;base64,iVBORw0KGgo=", ""]]}]}]]}]}"###;
    let expected = r###"\begin{figure}
\centering
\caption{caption}
\end{figure}"###;
    assert_eq!(
        render(input, "latex", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_figure_beamer() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Figure", "c": [["", [], []], [null, [{"t": "Plain", "c": [{"t": "Str", "c": "caption"}]}]], [{"t": "Plain", "c": [{"t": "Image", "c": [["", [], []], [{"t": "Str", "c": "caption"}], ["data:image/png;base64,iVBORw0KGgo=", ""]]}]}]]}]}"###;
    let expected = r###"\begin{frame}
\begin{figure}
\centering
\caption{caption}
\end{figure}
\end{frame}"###;
    assert_eq!(
        render(input, "beamer", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_width_latex() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Image", "c": [["", [], [["width", "50%"]]], [], ["data:image/png;base64,iVBORw0KGgo=", ""]]}]}]}"###;
    let expected = r###""###;
    assert_eq!(
        render(input, "latex", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_width_beamer() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Image", "c": [["", [], [["width", "50%"]]], [], ["data:image/png;base64,iVBORw0KGgo=", ""]]}]}]}"###;
    let expected = r###"\begin{frame}
\end{frame}"###;
    assert_eq!(
        render(input, "beamer", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_uppercase_scheme_latex() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Image", "c": [["", [], []], [], ["DATA:image/png;base64,iVBORw0KGgo=", ""]]}]}]}"###;
    let expected = r###"\pandocbounded{\includegraphics[keepaspectratio]{DATA:image/png;base64,iVBORw0KGgo=}}"###;
    assert_eq!(
        render(input, "latex", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_uppercase_scheme_beamer() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Image", "c": [["", [], []], [], ["DATA:image/png;base64,iVBORw0KGgo=", ""]]}]}]}"###;
    let expected = r###"\begin{frame}
\pandocbounded{\includegraphics[keepaspectratio]{DATA:image/png;base64,iVBORw0KGgo=}}
\end{frame}"###;
    assert_eq!(
        render(input, "beamer", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_svg_latex() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Image", "c": [["", [], []], [], ["data:image/svg+xml,%3Csvg%3E%3C/svg%3E", ""]]}]}]}"###;
    let expected = r###""###;
    assert_eq!(
        render(input, "latex", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_svg_beamer() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Image", "c": [["", [], []], [], ["data:image/svg+xml,%3Csvg%3E%3C/svg%3E", ""]]}]}]}"###;
    let expected = r###"\begin{frame}
\end{frame}"###;
    assert_eq!(
        render(input, "beamer", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_in_link_latex() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Link", "c": [["", [], []], [{"t": "Image", "c": [["", [], []], [], ["data:image/png;base64,iVBORw0KGgo=", ""]]}], ["https://example.com", ""]]}]}]}"###;
    let expected = r###"\href{https://example.com}{}"###;
    assert_eq!(
        render(input, "latex", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_in_link_beamer() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Link", "c": [["", [], []], [{"t": "Image", "c": [["", [], []], [], ["data:image/png;base64,iVBORw0KGgo=", ""]]}], ["https://example.com", ""]]}]}]}"###;
    let expected = r###"\begin{frame}
\href{https://example.com}{}
\end{frame}"###;
    assert_eq!(
        render(input, "beamer", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_reference_latex() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Figure", "c": [["", [], []], [null, [{"t": "Plain", "c": [{"t": "Str", "c": "x"}]}]], [{"t": "Plain", "c": [{"t": "Image", "c": [["", [], []], [{"t": "Str", "c": "x"}], ["data:image/png;base64,iVBORw0KGgo=", ""]]}]}]]}]}"###;
    let expected = r###"\begin{figure}
\centering
\caption{x}
\end{figure}"###;
    assert_eq!(
        render(input, "latex", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_reference_beamer() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Figure", "c": [["", [], []], [null, [{"t": "Plain", "c": [{"t": "Str", "c": "x"}]}]], [{"t": "Plain", "c": [{"t": "Image", "c": [["", [], []], [{"t": "Str", "c": "x"}], ["data:image/png;base64,iVBORw0KGgo=", ""]]}]}]]}]}"###;
    let expected = r###"\begin{frame}
\begin{figure}
\centering
\caption{x}
\end{figure}
\end{frame}"###;
    assert_eq!(
        render(input, "beamer", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_next_to_file_image_latex() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Image", "c": [["", [], []], [{"t": "Str", "c": "a"}], ["data:image/png;base64,iVBORw0KGgo=", ""]]}, {"t": "Space"}, {"t": "Str", "c": "and"}, {"t": "Space"}, {"t": "Image", "c": [["", [], []], [{"t": "Str", "c": "b"}], ["img/a.png", ""]]}]}]}"###;
    let expected =
        r###"and \pandocbounded{\includegraphics[keepaspectratio,alt={b}]{img/a.png}}"###;
    assert_eq!(
        render(input, "latex", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_next_to_file_image_beamer() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Image", "c": [["", [], []], [{"t": "Str", "c": "a"}], ["data:image/png;base64,iVBORw0KGgo=", ""]]}, {"t": "Space"}, {"t": "Str", "c": "and"}, {"t": "Space"}, {"t": "Image", "c": [["", [], []], [{"t": "Str", "c": "b"}], ["img/a.png", ""]]}]}]}"###;
    let expected = r###"\begin{frame}
and \pandocbounded{\includegraphics[keepaspectratio,alt={b}]{img/a.png}}
\end{frame}"###;
    assert_eq!(
        render(input, "beamer", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_code_description_latex() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Header", "c": [1, ["f", [], []], [{"t": "Str", "c": "F"}]]}, {"t": "Para", "c": [{"t": "Str", "c": "a"}, {"t": "Space"}, {"t": "Image", "c": [["", [], []], [{"t": "Code", "c": [["", [], []], "x"]}], ["data:image/png;base64,iVBORw0KGgo=", ""]]}, {"t": "Space"}, {"t": "Str", "c": "b"}]}]}"###;
    let expected = r###"\section{F}\label{f}

a b"###;
    assert_eq!(
        render(input, "latex", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_code_description_beamer() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Header", "c": [1, ["f", [], []], [{"t": "Str", "c": "F"}]]}, {"t": "Para", "c": [{"t": "Str", "c": "a"}, {"t": "Space"}, {"t": "Image", "c": [["", [], []], [{"t": "Code", "c": [["", [], []], "x"]}], ["data:image/png;base64,iVBORw0KGgo=", ""]]}, {"t": "Space"}, {"t": "Str", "c": "b"}]}]}"###;
    let expected = r###"\begin{frame}[fragile]{F}
\protect\phantomsection\label{f}
a b
\end{frame}"###;
    assert_eq!(
        render(input, "beamer", |options| {
            let _ = &options;
        }),
        expected
    );
}

#[test]
fn data_uri_standalone_latex() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Image", "c": [["", [], []], [], ["data:image/png;base64,iVBORw0KGgo=", ""]]}]}]}"###;
    let expected = r###"false"###;
    assert_eq!(
        render(input, "latex", |options| {
            let _ = &options;
            options.template =
                Template::compile("t", GRAPHICS_TEMPLATE, 16, &mut |_| Err::<String, ()>(())).ok();
        }),
        expected
    );
}

#[test]
fn data_uri_standalone_beamer() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Image", "c": [["", [], []], [], ["data:image/png;base64,iVBORw0KGgo=", ""]]}]}]}"###;
    let expected = r###"false
\begin{frame}
\end{frame}"###;
    assert_eq!(
        render(input, "beamer", |options| {
            let _ = &options;
            options.template =
                Template::compile("t", GRAPHICS_TEMPLATE, 16, &mut |_| Err::<String, ()>(())).ok();
        }),
        expected
    );
}

#[test]
fn data_uri_standalone_next_to_file_image_latex() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Image", "c": [["", [], []], [{"t": "Str", "c": "a"}], ["data:image/png;base64,iVBORw0KGgo=", ""]]}, {"t": "Space"}, {"t": "Str", "c": "and"}, {"t": "Space"}, {"t": "Image", "c": [["", [], []], [{"t": "Str", "c": "b"}], ["img/a.png", ""]]}]}]}"###;
    let expected = r###"true
and \pandocbounded{\includegraphics[keepaspectratio,alt={b}]{img/a.png}}"###;
    assert_eq!(
        render(input, "latex", |options| {
            let _ = &options;
            options.template =
                Template::compile("t", GRAPHICS_TEMPLATE, 16, &mut |_| Err::<String, ()>(())).ok();
        }),
        expected
    );
}

#[test]
fn data_uri_standalone_next_to_file_image_beamer() {
    let input = r###"{"pandoc-api-version": [1, 23, 1, 2], "meta": {}, "blocks": [{"t": "Para", "c": [{"t": "Image", "c": [["", [], []], [{"t": "Str", "c": "a"}], ["data:image/png;base64,iVBORw0KGgo=", ""]]}, {"t": "Space"}, {"t": "Str", "c": "and"}, {"t": "Space"}, {"t": "Image", "c": [["", [], []], [{"t": "Str", "c": "b"}], ["img/a.png", ""]]}]}]}"###;
    let expected = r###"true
\begin{frame}
and \pandocbounded{\includegraphics[keepaspectratio,alt={b}]{img/a.png}}
\end{frame}"###;
    assert_eq!(
        render(input, "beamer", |options| {
            let _ = &options;
            options.template =
                Template::compile("t", GRAPHICS_TEMPLATE, 16, &mut |_| Err::<String, ()>(())).ok();
        }),
        expected
    );
}
