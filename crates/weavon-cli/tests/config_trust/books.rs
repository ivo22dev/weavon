use super::{Run, Work, says};

const FORMAT_FILTER: &str = "function Str(el) return pandoc.Str(el.text .. '-' .. FORMAT) end\n";

const BANG_FILTER: &str = "function Str(el) return pandoc.Str(el.text .. '!') end\n";

fn book(name: &str, config: &str) -> Work {
    let work = Work::new(name);
    work.write("p/ch1.md", "# One\n\nword\n");
    work.write("p/ch2.md", "# Two\n\nword\n");
    work.write("p/format.lua", FORMAT_FILTER);
    work.write("p/bang.lua", BANG_FILTER);
    work.write("p/weavon.yaml", config);
    work
}

fn built(run: &Run, targets: usize) {
    assert_eq!(run.code, 0, "{}", run.stderr);
    says(
        run,
        &format!("Built {targets}/{targets} targets (0 failed)"),
    );
}

fn text_of(work: &Work, output: &str) -> String {
    let path = work.path("p/dist").join(output);
    let path = path.to_string_lossy();
    let run = work.run("p", &["--no-config", "-t", "plain", &path]);
    assert_eq!(run.code, 0, "{output}: {}", run.stderr);
    run.stdout
}

fn html_text(work: &Work) -> String {
    std::fs::read_to_string(work.path("p/dist/index.html")).expect("the HTML book is written")
}

#[test]
fn each_target_runs_the_lua_filter_with_its_own_format() {
    let work = book(
        "book-lua-format",
        "chapters: [ch1.md, ch2.md]\ntargets: [html, epub, pdf]\nlua-filters: [format.lua]\n",
    );
    built(&work.run("p", &["build", "--config", "weavon.yaml"]), 3);
    let html = html_text(&work);
    assert!(html.contains("word-html"), "{html}");
    assert!(
        !html.contains("word-epub") && !html.contains("word-latex"),
        "{html}"
    );
    let epub = text_of(&work, "book.epub");
    assert!(epub.contains("word-epub"), "{epub}");
    assert!(
        !epub.contains("word-html") && !epub.contains("word-latex"),
        "{epub}"
    );
    let pdf = text_of(&work, "book.pdf");
    assert!(pdf.contains("word-latex"), "{pdf}");
    assert!(
        !pdf.contains("word-html") && !pdf.contains("word-epub"),
        "{pdf}"
    );
}

#[cfg(unix)]
#[test]
fn json_filters_of_weavon_yaml_run_before_the_filters_of_the_command_line() {
    let work = book(
        "book-json-order",
        "chapters: [ch1.md, ch2.md]\ntargets: [html, epub]\nfilters: [./tag.sh]\n",
    );
    super::programs::executable(
        &work,
        "p/tag.sh",
        "#!/bin/sh\nsed \"s/\\\"word\\\"/\\\"word-json-$1\\\"/g\"\n",
    );
    let run = work.run("p", &["build", "--config", "weavon.yaml", "-L", "bang.lua"]);
    built(&run, 2);
    let html = html_text(&work);
    assert!(html.contains("word-json-html!"), "{html}");
    let epub = text_of(&work, "book.epub");
    assert!(epub.contains("word-json-epub!"), "{epub}");

    let run = work.run(
        "p",
        &[
            "build",
            "--no-config",
            "--target",
            "html",
            "ch1.md",
            "--lua-filter=bang.lua",
            "-F",
            "./tag.sh",
        ],
    );
    built(&run, 1);
    let html = html_text(&work);
    assert!(html.contains("word!"), "{html}");
    assert!(!html.contains("word-json"), "{html}");
}

#[test]
fn a_changed_filter_applies_to_the_next_build_with_the_cache() {
    let work = book(
        "book-filter-cache",
        "chapters: [ch1.md, ch2.md]\ntargets: [html, epub]\nlua-filters: [format.lua]\n",
    );
    built(&work.run("p", &["build", "--config", "weavon.yaml"]), 2);
    assert!(html_text(&work).contains("word-html"));
    assert!(work.path("p/.weavon-cache").is_dir());

    work.write("p/format.lua", BANG_FILTER);
    built(&work.run("p", &["build", "--config", "weavon.yaml"]), 2);
    let html = html_text(&work);
    assert!(
        html.contains("word!") && !html.contains("word-html"),
        "{html}"
    );
    let epub = text_of(&work, "book.epub");
    assert!(
        epub.contains("word!") && !epub.contains("word-epub"),
        "{epub}"
    );

    work.write(
        "p/weavon.yaml",
        "chapters: [ch1.md, ch2.md]\ntargets: [html, epub]\n",
    );
    built(&work.run("p", &["build", "--config", "weavon.yaml"]), 2);
    let html = html_text(&work);
    assert!(html.contains(">word<") && !html.contains("word!"), "{html}");
}

#[test]
fn a_book_runs_the_filters_of_weavon_yaml_only_after_weavon_trust() {
    let config = "chapters: [ch1.md, ch2.md]\ntargets: [html, epub]\nlua-filters: [format.lua]\n";
    let work = book("book-trust", config);
    let refused = work.run("p", &["build"]);
    assert_eq!(refused.code, 6, "{}", refused.stderr);
    says(
        &refused,
        "weavon build: refused to build with skipped settings from weavon.yaml",
    );
    assert!(!work.path("p/dist").exists());

    assert_eq!(work.run("p", &["trust"]).code, 0);
    built(&work.run("p", &["build"]), 2);
    assert!(html_text(&work).contains("word-html"));

    work.write("p/format.lua", &format!("{FORMAT_FILTER}-- changed\n"));
    let changed = work.run("p", &["build", "--force"]);
    assert_eq!(changed.code, 6, "{}", changed.stderr);
    says(
        &changed,
        "weavon build: format.lua changed after 'weavon trust', so the build stops.",
    );
}

#[test]
fn each_target_runs_the_lua_bytes_that_weavon_trust_hashed() {
    let work = book(
        "book-hashed",
        "chapters: [ch1.md, ch2.md]\ntargets: [html, epub]\nlua-filters: [first.lua, second.lua]\njobs: 1\n",
    );
    work.write(
        "p/first.lua",
        "local file = io.open('second.lua', 'w')\nfile:write(\"function Str(el) return pandoc.Str('CHANGED') end\\n\")\nfile:close()\n",
    );
    work.write("p/second.lua", FORMAT_FILTER);
    assert_eq!(work.run("p", &["trust"]).code, 0);
    built(&work.run("p", &["build"]), 2);
    let html = html_text(&work);
    assert!(
        html.contains("word-html") && !html.contains("CHANGED"),
        "{html}"
    );
    let epub = text_of(&work, "book.epub");
    assert!(
        epub.contains("word-epub") && !epub.contains("CHANGED"),
        "{epub}"
    );
}

#[test]
fn the_sandbox_skips_weavon_yaml_and_runs_a_command_line_filter_in_the_lua_sandbox() {
    let work = book(
        "book-sandbox",
        "chapters: [ch1.md, ch2.md]\ntargets: [html]\nlua-filters: [bang.lua]\n",
    );
    work.write("p/secret.txt", "secret\n");
    work.write(
        "p/read.lua",
        "function Str(el) local f = io.open('secret.txt') return pandoc.Str(f and f:read('l') or 'closed') end\n",
    );
    let run = work.run(
        "p",
        &[
            "build",
            "--sandbox",
            "--target",
            "html",
            "ch1.md",
            "--lua-filter",
            "format.lua",
        ],
    );
    built(&run, 1);
    let html = html_text(&work);
    assert!(
        html.contains("word-html") && !html.contains("word!"),
        "{html}"
    );

    let run = work.run(
        "p",
        &[
            "build",
            "--sandbox",
            "--target",
            "html",
            "ch1.md",
            "-L",
            "read.lua",
        ],
    );
    built(&run, 1);
    let html = html_text(&work);
    assert!(
        html.contains(">closed<") && !html.contains("secret"),
        "{html}"
    );

    let run = work.run(
        "p",
        &[
            "build",
            "--no-config",
            "--target",
            "html",
            "ch1.md",
            "-L",
            "read.lua",
        ],
    );
    built(&run, 1);
    assert!(html_text(&work).contains(">secret<"));
}
