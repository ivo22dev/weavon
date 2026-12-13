//! `\graphicspath` adds folders to the resource path, as in Pandoc 3.14
//! (issue #237). The document keeps the image name, and the writers that
//! fetch images look in the working folder first, then in each added folder.
//! The cases of `each_case_matches_the_oracle` hold the exit code and the
//! output of the oracle `pandoc`.

#![allow(
    clippy::unwrap_used,
    reason = "a failed command or temp file operation stops the test"
)]

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use weavon_archive::zip::{Archive, ArchiveLimits};

const WEAVON: &str = env!("CARGO_BIN_EXE_weavon");

fn png(width: u8) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0".to_vec();
    bytes.extend_from_slice(&[width, 0, 0, 0, 1, 8, 2, 0, 0, 0]);
    bytes
}

fn latex(preamble: &str) -> String {
    format!(
        "\\documentclass{{article}}\n\\usepackage{{graphicx}}\n{preamble}\n\\begin{{document}}\n\\includegraphics[width=0.5\\linewidth]{{dot.png}}\n\\end{{document}}\n"
    )
}

struct Work(PathBuf);

impl Work {
    fn new(name: &str, files: &[(&str, &[u8])]) -> Self {
        let dir =
            std::env::temp_dir().join(format!("weavon-graphicspath-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for (path, bytes) in files {
            let path = dir.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
        Self(dir)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(WEAVON)
            .args(args)
            .current_dir(&self.0)
            .env("HOME", self.0.join(".home"))
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    fn run_stdin(&self, args: &[&str], input: &str) -> Output {
        let mut child = Command::new(WEAVON)
            .args(args)
            .current_dir(&self.0)
            .env("HOME", self.0.join(".home"))
            .env("SOURCE_DATE_EPOCH", "1700000000")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    fn docx_media(&self, args: &[&str]) -> (Vec<Vec<u8>>, String) {
        let out = self.run(&[args, &["-t", "docx", "-o", "out.docx"]].concat());
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        let bytes = fs::read(self.0.join("out.docx")).unwrap();
        let mut archive = Archive::open(&bytes, ArchiveLimits::default()).unwrap();
        let names: Vec<String> = archive
            .entry_names()
            .into_iter()
            .filter(|name| name.starts_with("word/media/"))
            .map(str::to_owned)
            .collect();
        let media = names
            .iter()
            .map(|name| archive.read(name).unwrap().unwrap())
            .collect();
        (media, String::from_utf8(out.stderr).unwrap())
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn docx_embeds_an_image_from_a_graphicspath_folder() {
    let work = Work::new(
        "docx",
        &[
            ("doc.tex", latex("\\graphicspath{{sub/}}").as_bytes()),
            ("sub/dot.png", &png(1)),
        ],
    );
    let (media, stderr) = work.docx_media(&["--compat=pandoc", "doc.tex"]);
    assert_eq!(media, vec![png(1)]);
    assert_eq!(stderr, "");
}

#[test]
fn the_document_keeps_the_image_name() {
    let work = Work::new(
        "native",
        &[
            ("doc.tex", latex("\\graphicspath{{sub/}}").as_bytes()),
            ("sub/dot.png", &png(1)),
        ],
    );
    let out = work.run(&["--compat=pandoc", "doc.tex", "-t", "native"]);
    let native = String::from_utf8(out.stdout).unwrap();
    assert!(native.contains(r#"( "dot.png" , "" )"#), "{native}");
}

#[test]
fn the_working_folder_and_earlier_folders_come_first() {
    let work = Work::new(
        "order",
        &[
            (
                "doc.tex",
                latex("\\graphicspath{{a/}}\\graphicspath{{b/}{c/}}").as_bytes(),
            ),
            ("b/dot.png", &png(2)),
            ("c/dot.png", &png(3)),
        ],
    );
    assert_eq!(
        work.docx_media(&["--compat=pandoc", "doc.tex"]).0,
        vec![png(2)]
    );
    fs::write(work.0.join("dot.png"), png(4)).unwrap();
    assert_eq!(
        work.docx_media(&["--compat=pandoc", "doc.tex"]).0,
        vec![png(4)]
    );
}

#[test]
fn a_folder_outside_braces_is_a_parse_error() {
    let work = Work::new("error", &[("doc.tex", b"\\graphicspath{sub/}\n")]);
    let out = work.run(&["--compat=pandoc", "doc.tex", "-t", "native"]);
    assert_eq!(out.status.code(), Some(64));
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        "Error at \"doc.tex\" (line 1, column 15):\nunexpected sub\n\\graphicspath{sub/}\n              ^\n"
    );
}

#[test]
fn a_warm_cached_build_still_finds_the_image() {
    let work = Work::new(
        "cache",
        &[
            (".git/HEAD", b""),
            (
                "doc.tex",
                b"\\graphicspath{{sub/}}\n\\includegraphics{dot.png}\n",
            ),
            ("sub/dot.png", &png(1)),
        ],
    );
    for output_dir in ["out1", "out2"] {
        let out = work.run(&[
            "build",
            "doc.tex",
            "-t",
            "html",
            "--embed-resources",
            "--output-dir",
            output_dir,
        ]);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        let html = fs::read_to_string(work.0.join(output_dir).join("doc.html")).unwrap();
        assert!(html.contains("data:image/png;base64,"), "{html}");
    }
}

type Case<'a> = (
    &'a [&'a str],
    &'a str,
    &'a [(&'a str, &'a str)],
    i32,
    &'a str,
    &'a str,
);

#[test]
fn each_case_matches_the_oracle() {
    let cases: &[Case] = &[
        (
            &["-f", "latex", "-t", "native"],
            "\\graphicspath{{sub/}}\n\\includegraphics[width=0.5\\linewidth]{dot.png}\n",
            &[],
            0,
            r#"[ Para
    [ Image
        ( "" , [] , [ ( "width" , "50%" ) ] )
        [ Str "image" ]
        ( "dot.png" , "" )
    ]
]
"#,
            r#""#,
        ),
        (
            &["-f", "latex", "-t", "markdown"],
            "\\graphicspath{{sub/}}\n\\includegraphics[width=0.5\\linewidth]{dot.png}\n",
            &[],
            0,
            r#"![image](dot.png){width="50%"}
"#,
            r#""#,
        ),
        (
            &["-f", "latex", "-t", "native"],
            "\\graphicspath{ {sub/}%c\n\n{a/} }\n\\includegraphics{dot.png}\n",
            &[],
            0,
            r#"[ Para
    [ Image ( "" , [] , [] ) [ Str "image" ] ( "dot.png" , "" )
    ]
]
"#,
            r#""#,
        ),
        (
            &["-f", "latex", "-t", "markdown"],
            "\\graphicspath{ {sub/}%c\n\n{a/} }\n\\includegraphics{dot.png}\n",
            &[],
            0,
            r#"![image](dot.png)
"#,
            r#""#,
        ),
        (
            &["-f", "latex", "-t", "html", "--embed-resources"],
            "\\graphicspath{{sub/}}\n\\includegraphics{dot.svg}\n",
            &[(
                "sub/dot.svg",
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4\" height=\"2\"><rect width=\"4\" height=\"2\"/></svg>\n",
            )],
            0,
            r#"<p><img src="data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSI0IiBoZWlnaHQ9IjIiPjxyZWN0IHdpZHRoPSI0IiBoZWlnaHQ9IjIiLz48L3N2Zz4K" alt="image" /></p>
"#,
            r#""#,
        ),
        (
            &["-f", "latex", "-t", "html", "--embed-resources"],
            "\\graphicspath{{sub}}\n\\includegraphics{dot.svg}\n",
            &[(
                "sub/dot.svg",
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4\" height=\"2\"><rect width=\"4\" height=\"2\"/></svg>\n",
            )],
            0,
            r#"<p><img src="data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSI0IiBoZWlnaHQ9IjIiPjxyZWN0IHdpZHRoPSI0IiBoZWlnaHQ9IjIiLz48L3N2Zz4K" alt="image" /></p>
"#,
            r#""#,
        ),
        (
            &["-f", "latex", "-t", "html", "--embed-resources"],
            "\\graphicspath{{a/}}\n\\graphicspath{{b/}{c/}}\n\\includegraphics{dot.svg}\n",
            &[
                (
                    "b/dot.svg",
                    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4\" height=\"2\"><rect width=\"4\" height=\"2\"/></svg>\n",
                ),
                (
                    "c/dot.svg",
                    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8\" height=\"2\"><rect width=\"8\" height=\"2\"/></svg>\n",
                ),
            ],
            0,
            r#"<p><img src="data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSI0IiBoZWlnaHQ9IjIiPjxyZWN0IHdpZHRoPSI0IiBoZWlnaHQ9IjIiLz48L3N2Zz4K" alt="image" /></p>
"#,
            r#""#,
        ),
        (
            &["-f", "latex", "-t", "html", "--embed-resources"],
            "\\graphicspath{{sub/}}\n\\includegraphics{dot.svg}\n",
            &[
                (
                    "dot.svg",
                    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8\" height=\"2\"><rect width=\"8\" height=\"2\"/></svg>\n",
                ),
                (
                    "sub/dot.svg",
                    "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4\" height=\"2\"><rect width=\"4\" height=\"2\"/></svg>\n",
                ),
            ],
            0,
            r#"<p><img src="data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSI4IiBoZWlnaHQ9IjIiPjxyZWN0IHdpZHRoPSI4IiBoZWlnaHQ9IjIiLz48L3N2Zz4K" alt="image" /></p>
"#,
            r#""#,
        ),
        (
            &[
                "-f",
                "latex",
                "-t",
                "html",
                "--embed-resources",
                "--resource-path=nope",
            ],
            "\\graphicspath{{sub/}}\n\\includegraphics{dot.svg}\n",
            &[(
                "sub/dot.svg",
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4\" height=\"2\"><rect width=\"4\" height=\"2\"/></svg>\n",
            )],
            0,
            r#"<p><img src="data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSI0IiBoZWlnaHQ9IjIiPjxyZWN0IHdpZHRoPSI0IiBoZWlnaHQ9IjIiLz48L3N2Zz4K" alt="image" /></p>
"#,
            r#""#,
        ),
        (
            &["-f", "latex", "-t", "html", "--embed-resources"],
            "\\includegraphics{dot.svg}\n\\graphicspath{{sub/}}\n",
            &[(
                "sub/dot.svg",
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4\" height=\"2\"><rect width=\"4\" height=\"2\"/></svg>\n",
            )],
            0,
            r#"<p><img src="data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSI0IiBoZWlnaHQ9IjIiPjxyZWN0IHdpZHRoPSI0IiBoZWlnaHQ9IjIiLz48L3N2Zz4K" alt="image" /></p>
"#,
            r#""#,
        ),
        (
            &["-f", "latex", "-t", "html", "--embed-resources"],
            "\\newcommand{\\dir}{sub/}\n\\graphicspath{{\\dir}}\n\\includegraphics{dot.svg}\n",
            &[(
                "sub/dot.svg",
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4\" height=\"2\"><rect width=\"4\" height=\"2\"/></svg>\n",
            )],
            0,
            r#"<p><img src="data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSI0IiBoZWlnaHQ9IjIiPjxyZWN0IHdpZHRoPSI0IiBoZWlnaHQ9IjIiLz48L3N2Zz4K" alt="image" /></p>
"#,
            r#""#,
        ),
        (
            &["-f", "latex", "-t", "html", "--embed-resources"],
            "\\graphicspath{{sub/}}\n\\includegraphics{dot}\n",
            &[(
                "sub/dot.svg",
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4\" height=\"2\"><rect width=\"4\" height=\"2\"/></svg>\n",
            )],
            0,
            r#"<p><img src="dot" alt="image" /></p>
"#,
            r#"[WARNING] Could not fetch resource dot
"#,
        ),
        (
            &["-f", "latex", "-t", "native"],
            "\\graphicspath{sub/}\n",
            &[],
            64,
            r#""#,
            r#"Error at (line 1, column 15):
unexpected sub
\graphicspath{sub/}
              ^
"#,
        ),
        (
            &["-f", "latex", "-t", "native"],
            "\\graphicspath{{sub/}x{a/}}\n",
            &[],
            64,
            r#""#,
            r#"Error at (line 1, column 21):
unexpected x
\graphicspath{{sub/}x{a/}}
                    ^
"#,
        ),
        (
            &["-f", "latex", "-t", "native"],
            "\\graphicspath{{sub/}\n\nhello\n",
            &[],
            64,
            r#""#,
            r#"Error at (line 3, column 1):
unexpected hello
hello
^
"#,
        ),
        (
            &["-f", "latex", "-t", "native"],
            "\\graphicspath{{sub/}{a/}\n",
            &[],
            64,
            r#""#,
            r#"Error at (line 2, column 2):
unexpected end of input

 ^
"#,
        ),
        (
            &["-f", "latex", "-t", "native"],
            "\\graphicspath{{sub/\n\n",
            &[],
            64,
            r#""#,
            r#"Error at (line 3, column 2):
unexpected end of input

 ^
"#,
        ),
    ];
    for (n, (args, input, files, code, stdout, stderr)) in cases.iter().enumerate() {
        let files: Vec<(&str, &[u8])> = files.iter().map(|(k, v)| (*k, v.as_bytes())).collect();
        let work = Work::new(&format!("oracle-{n}"), &files);
        let out = work.run_stdin(&[&["--compat=pandoc", "--eol=lf"], *args].concat(), input);
        assert_eq!(
            (
                out.status.code(),
                String::from_utf8_lossy(&out.stdout).as_ref(),
                String::from_utf8_lossy(&out.stderr).as_ref(),
            ),
            (Some(*code), *stdout, *stderr),
            "{args:?} {input:?}"
        );
    }
}
