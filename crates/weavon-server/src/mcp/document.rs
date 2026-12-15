use std::io::ErrorKind;
use std::ops::Range;

use weavon::ast::source::{NodeKind, NodePath};
use weavon::ast::{Block, Pandoc};
use weavon::lint::{LintOptions, lint_document};
use weavon::pipeline::read_bytes;
use weavon::rag::estimate_tokens;
use weavon::{Context, Diagnostic};
use weavon_core::revision::Sha256Digest;
use weavon_core::{FormatId, PathKind};

use super::handlers::{input_format, io_error, write_doc};
use super::tools::{Out, ToolError};
use super::{Args, McpServer};
use crate::rpc::quote as q;

const ANALYSIS_ID: &str = concat!("weavon-", env!("CARGO_PKG_VERSION"), "/blocks");
const DEFAULT_TOKENS: usize = 4000;
const DEFAULT_MATCHES: usize = 20;
const MAX_MATCH_TEXT: usize = 300;
const INPUT_SOURCE: &str = "-";

pub(super) struct Parsed {
    pub(super) source: String,
    pub(super) digest: Sha256Digest,
    pub(super) format: String,
    pub(super) doc: Pandoc,
    pub(super) text: Option<String>,
    spans: Vec<Option<Range<usize>>>,
    addressable: bool,
}

impl Parsed {
    pub(super) fn address(&self, index: usize) -> Option<String> {
        let source = self.source.replace('%', "%25").replace('#', "%23");
        self.addressable.then(|| format!("{source}#b{}", index + 1))
    }

    pub(super) fn block_at(&self, offset: usize) -> Option<usize> {
        self.spans
            .iter()
            .position(|span| span.as_ref().is_some_and(|span| span.contains(&offset)))
    }

    pub(super) fn revision(&self) -> String {
        revision(&self.source, &self.digest)
    }

    fn block_index(&self, address: &str) -> Result<usize, ToolError> {
        let part = match address.split_once('#') {
            Some((path, part)) if unescape(path) == self.source => part,
            Some(_) => {
                return Err(ToolError::option(weavon_data::concat3(
                    "the address `",
                    address,
                    "` names another file",
                )));
            }
            None => address,
        };
        let number = part
            .strip_prefix('b')
            .filter(|digits| !digits.starts_with('0') && digits.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|digits| digits.parse::<usize>().ok());
        match number {
            Some(number) if number <= self.doc.blocks.len() && self.addressable => Ok(number - 1),
            _ => Err(ToolError::option(format!(
                "no block `{part}`: give `bN` with N from 1 to {} on a {} document",
                self.doc.blocks.len(),
                self.format
            ))),
        }
    }

    fn part_text(&self, index: usize, cx: &mut Context) -> Result<String, ToolError> {
        let source = self.text.as_deref().zip(self.spans[index].clone());
        if let Some(text) = source.and_then(|(text, span)| text.get(span)) {
            return Ok(text.to_owned());
        }
        let block = Pandoc {
            blocks: vec![self.doc.blocks[index].clone()],
            ..Pandoc::default()
        };
        markdown(&block, cx)
    }
}

fn markdown(doc: &Pandoc, cx: &mut Context) -> Result<String, ToolError> {
    match write_doc(doc, "llm-markdown", cx)? {
        weavon::Output::Text(text) => Ok(text.into_string()),
        weavon::Output::Binary(_) => Ok(String::new()),
    }
}

fn revision(source: &str, digest: &Sha256Digest) -> String {
    format!(
        r#"{{"source":{},"source_sha256":"{digest}","analysis_id":"{ANALYSIS_ID}"}}"#,
        q(source)
    )
}

fn unescape(path: &str) -> String {
    path.replace("%23", "#").replace("%25", "%")
}

/// Returns a high estimate of the tokens in `text`, so that a token cap is
/// strict. A tokenizer can divide one non-ASCII character into more than one
/// token, so each such character counts one token for each UTF-8 byte after
/// its first.
pub(super) fn count_tokens(text: &str) -> usize {
    let mut words_and_marks = 0;
    let mut in_word = false;
    for c in text.chars() {
        let word = c.is_ascii_alphanumeric();
        words_and_marks += match c {
            _ if word => usize::from(!in_word),
            _ if c.is_whitespace() => 0,
            _ if c.is_ascii() => 1,
            _ => c.len_utf8() - 1,
        };
        in_word = word;
    }
    text.len()
        .div_ceil(4)
        .max(words_and_marks)
        .max(estimate_tokens(text))
}

fn cap_tokens(text: &str, cap: usize) -> (&str, bool) {
    if count_tokens(text) <= cap {
        return (text, false);
    }
    let boundary = |mut index: usize| {
        while !text.is_char_boundary(index) {
            index -= 1;
        }
        index
    };
    let mut fits = 0;
    let mut over = boundary(text.len().min(cap.saturating_mul(4) + 4));
    while over - fits > 1 {
        let middle = boundary(fits + (over - fits) / 2);
        if middle == fits {
            break;
        }
        if count_tokens(&text[..middle]) <= cap {
            fits = middle;
        } else {
            over = middle;
        }
    }
    let start = &text[..fits];
    let cut = start.rfind([' ', '\n']).map_or(start, |end| &start[..end]);
    (cut.trim_end(), true)
}

impl McpServer {
    pub(super) fn parse(
        &self,
        path: Option<&str>,
        a: Args<'_>,
        cx: &mut Context,
    ) -> Result<Parsed, ToolError> {
        let (bytes, name) = self.source_at(path, a, cx)?;
        parse_bytes(name.as_deref(), &bytes, a, cx)
    }

    pub(super) fn read_part(&self, a: Args<'_>, cx: &mut Context) -> Result<Out, ToolError> {
        let address = a.str("address");
        let named = address
            .and_then(|address| address.split_once('#'))
            .map(|(path, _)| unescape(path));
        let path = match (a.str("path"), a.str("input")) {
            (None, None) => named.as_deref(),
            (path, _) => path,
        };
        let parsed = self.parse(path, a, cx)?;
        let (text, address) = match address {
            Some(address) => {
                let index = parsed.block_index(address)?;
                (parsed.part_text(index, cx)?, parsed.address(index))
            }
            None => match &parsed.text {
                Some(text) => (text.clone(), Some(parsed.source.clone())),
                None => (markdown(&parsed.doc, cx)?, Some(parsed.source.clone())),
            },
        };
        let (text, truncated) = cap_tokens(&text, a.num("tokens").unwrap_or(DEFAULT_TOKENS));
        Ok(Out::Members(format!(
            r#""text":{},"address":{},"revision":{},"tokens":{},"truncated":{truncated}"#,
            q(text),
            address.as_deref().map_or_else(|| "null".to_owned(), q),
            parsed.revision(),
            count_tokens(text),
        )))
    }

    pub(super) fn find(&self, a: Args<'_>, cx: &mut Context) -> Result<Out, ToolError> {
        let query = a.need("query")?;
        if query.is_empty() {
            return Err(ToolError::option("argument `query` must not be empty"));
        }
        let path = a.need("path")?.trim_end_matches('/');
        let path = if path.is_empty() { "." } else { path };
        let limit = a.num("limit").unwrap_or(DEFAULT_MATCHES).max(1);
        let fold = |text: &str| {
            if a.flag("case_sensitive") {
                text.to_owned()
            } else {
                text.to_lowercase()
            }
        };
        let needle = fold(query);
        let max_input = cx.limits.max_input_size;
        let full = self.full_path(path)?;
        let files = match cx.host().path_kind(&full, false) {
            Ok(PathKind::Directory) => self.files(path, cx)?,
            Ok(PathKind::File) => vec![path.to_owned()],
            kind => {
                let kind = match kind {
                    Ok(PathKind::Missing) => ErrorKind::NotFound,
                    Ok(_) => ErrorKind::InvalidInput,
                    Err(error) => error.kind(),
                };
                return Err(io_error(path, kind, max_input));
            }
        };
        let mut matches = Vec::new();
        let mut truncated = false;
        let mut revision = None;
        'files: for file in &files {
            cx.check_deadline()?;
            let Ok(bytes) = self.read_file(file, cx) else {
                continue;
            };
            if files.len() == 1 {
                revision = Some(self::revision(file, &Sha256Digest::of(&bytes)));
            }
            let Ok(raw) = std::str::from_utf8(&bytes) else {
                continue;
            };
            if raw.contains('\0') || !fold(raw).contains(&needle) {
                continue;
            }
            let parsed = parse_bytes(Some(file), &bytes, a, cx).ok();
            let text = parsed
                .as_ref()
                .and_then(|p| p.text.as_deref())
                .unwrap_or(raw);
            let mut offset = 0;
            for (number, line) in text.split_inclusive('\n').enumerate() {
                let start = offset;
                offset += line.len();
                if !fold(line).contains(&needle) {
                    continue;
                }
                if matches.len() == limit {
                    truncated = true;
                    break 'files;
                }
                let address = parsed
                    .as_ref()
                    .and_then(|p| p.block_at(start).and_then(|index| p.address(index)));
                let line = line.trim();
                let end = (0..=MAX_MATCH_TEXT.min(line.len()))
                    .rev()
                    .find(|&end| line.is_char_boundary(end))
                    .unwrap_or_default();
                matches.push(format!(
                    r#"{{"address":{},"path":{},"line":{},"text":{}}}"#,
                    address.as_deref().map_or_else(|| "null".to_owned(), q),
                    q(file),
                    number + 1,
                    q(&line[..end])
                ));
            }
        }
        let revision = revision.map_or_else(String::new, |r| format!(r#","revision":{r}"#));
        Ok(Out::Members(format!(
            r#""matches":[{}],"truncated":{truncated}{revision}"#,
            matches.join(",")
        )))
    }

    fn files(&self, path: &str, cx: &mut Context) -> Result<Vec<String>, ToolError> {
        let mut files = Vec::new();
        let mut folders = vec![path.to_owned()];
        while let Some(folder) = folders.pop() {
            cx.check_deadline()?;
            let Ok(mut names) = cx.host().list_directory(&self.full_path(&folder)?) else {
                continue;
            };
            names.sort();
            for name in names.iter().rev().filter(|name| !name.starts_with('.')) {
                let child = if folder == "." {
                    name.to_string()
                } else {
                    weavon_data::concat3(&folder, "/", name)
                };
                match cx.host().path_kind(&self.full_path(&child)?, false) {
                    Ok(PathKind::Directory) => folders.push(child),
                    Ok(PathKind::File) => files.push(child),
                    _ => {}
                }
            }
        }
        files.sort();
        Ok(files)
    }

    pub(super) fn check(&self, a: Args<'_>, cx: &mut Context) -> Result<Out, ToolError> {
        let parsed = self.parse(a.str("path"), a, cx)?;
        let options = LintOptions {
            base_dir: self.root.clone(),
            check_local_files: self.root.is_some(),
            ..LintOptions::default()
        };
        let diagnostics = lint_document(&parsed.doc, parsed.text.as_deref(), &options, cx);
        let findings: Vec<String> = diagnostics
            .iter()
            .map(|diagnostic| self.finding(&parsed, diagnostic))
            .collect();
        Ok(Out::Members(format!(
            r#""findings":[{}],"revision":{}"#,
            findings.join(","),
            parsed.revision()
        )))
    }

    fn finding(&self, parsed: &Parsed, diagnostic: &Diagnostic) -> String {
        let block = diagnostic
            .primary
            .and_then(|span| parsed.block_at(span.start as usize));
        let address = block.and_then(|index| parsed.address(index));
        let fix = match (&diagnostic.help, &diagnostic.suggestion) {
            (None, None) => "null".to_owned(),
            (help, suggestion) => {
                let text = help.clone().unwrap_or_else(|| {
                    weavon_data::concat3("Use `", suggestion.as_deref().unwrap_or_default(), "`.")
                });
                let edit = match (suggestion, diagnostic.primary) {
                    (Some(suggestion), Some(_)) => {
                        format!(r#","kind":"edit","replace":{}"#, q(suggestion))
                    }
                    _ => String::new(),
                };
                format!(r#"{{"text":{}{edit}}}"#, q(&text))
            }
        };
        format!(
            r#"{{"code":{},"severity":"{}","message":{},"address":{},"fix":{fix}}}"#,
            q(&diagnostic.code),
            diagnostic.severity.as_str(),
            q(&self.redact_root(&diagnostic.message)),
            address.as_deref().map_or_else(|| "null".to_owned(), q),
        )
    }
}

pub(super) fn parse_bytes(
    name: Option<&str>,
    bytes: &[u8],
    a: Args<'_>,
    cx: &mut Context,
) -> Result<Parsed, ToolError> {
    let format = input_format(a, bytes, name)?;
    let family = weavon::formats::format_spec_with_mode(&format, weavon::CompatMode::Native).name;
    let addressable = !matches!(
        FormatId::from_name(&family),
        Some(FormatId::Pdf | FormatId::Pptx | FormatId::Xlsx)
    );
    cx.span_table_mut().clear();
    cx.set_track_source_spans(true);
    let read = read_bytes(
        bytes,
        name.unwrap_or_default(),
        Some(&format),
        false,
        false,
        cx,
    )?;
    let spans = (0..read.document.blocks.len())
        .map(|index| {
            let path = NodePath::from_indices([u32::try_from(index).unwrap_or(u32::MAX)]);
            cx.span_table().get(&path).map(|span| span.range())
        })
        .collect();
    Ok(Parsed {
        source: name.unwrap_or(INPUT_SOURCE).to_owned(),
        digest: Sha256Digest::of(bytes),
        format,
        doc: read.document,
        text: read.text,
        spans,
        addressable,
    })
}

pub(super) fn kind(block: &Block) -> String {
    format!("{:?}", NodeKind::of_block(block))
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::mcp::{MIB, McpConfig, structured, temp_root};

    fn server(root: &std::path::Path) -> McpServer {
        McpServer::new(McpConfig {
            root: Some(root.to_path_buf()),
            max_input: MIB,
            ..McpConfig::default()
        })
        .unwrap()
    }

    fn message(root: &Value) -> &str {
        root["diagnostics"][0]["message"].as_str().unwrap()
    }

    #[test]
    fn find_gives_each_matching_line_with_its_block_address() {
        let root = temp_root("find");
        std::fs::create_dir_all(root.join("sub")).unwrap();
        let a = "# Pets\n\nFirst line about cats.\nSecond CATS line.\n\nDogs.\n";
        std::fs::write(root.join("a.md"), a).unwrap();
        std::fs::write(root.join("b.txt"), "cats here\n").unwrap();
        std::fs::write(root.join("sub/c.md"), "Some cats.\n").unwrap();
        std::fs::write(root.join(".hidden.md"), "cats\n").unwrap();
        std::fs::write(root.join("binary.md"), "cats\0\n").unwrap();
        std::fs::write(root.join("latin1.md"), b"cats \xe9\n").unwrap();
        let big = "cats ".repeat(usize::try_from(MIB).unwrap() / 5 + 1);
        std::fs::write(root.join("big.md"), big).unwrap();
        let server = server(&root);

        let (failed, found) = structured(&server, "find", json!({"query": "cats", "path": "."}));
        assert!(!failed, "{found}");
        let lines: Vec<(&str, &str, u64)> = found["matches"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| {
                let address = m["address"].as_str().unwrap();
                (
                    m["path"].as_str().unwrap(),
                    address,
                    m["line"].as_u64().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            lines,
            [
                ("a.md", "a.md#b2", 3),
                ("a.md", "a.md#b2", 4),
                ("b.txt", "b.txt#b1", 1),
                ("sub/c.md", "sub/c.md#b1", 1)
            ]
        );
        assert_eq!(found["matches"][0]["text"], "First line about cats.");
        assert_eq!(found["truncated"], false);
        assert_eq!(found["untrusted"], true);
        assert!(found.get("revision").is_none(), "{found}");

        let args = json!({"query": "CATS", "path": "a.md", "case_sensitive": true});
        let (_, one) = structured(&server, "find", args);
        assert_eq!(one["matches"].as_array().unwrap().len(), 1, "{one}");
        assert_eq!(one["matches"][0]["line"], 4);
        let digest = Sha256Digest::of(a.as_bytes()).to_string();
        assert_eq!(one["revision"]["source"], "a.md");
        assert_eq!(one["revision"]["source_sha256"], digest.as_str());

        let (_, limited) = structured(
            &server,
            "find",
            json!({"query": "cats", "path": "", "limit": 1}),
        );
        assert_eq!(limited["matches"].as_array().unwrap().len(), 1);
        assert_eq!(limited["truncated"], true);

        let refusals = [
            ("..", "permission denied"),
            ("missing", "does not exist"),
            ("sub/../..", "permission denied"),
        ];
        for (path, reason) in refusals {
            let (failed, refused) =
                structured(&server, "find", json!({"query": "cats", "path": path}));
            assert!(failed, "{path}: {refused}");
            assert!(message(&refused).ends_with(reason), "{path}: {refused}");
        }
        let (failed, empty) = structured(&server, "find", json!({"query": "", "path": "."}));
        assert!(failed, "{empty}");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn read_gives_one_block_or_the_document_within_the_token_cap() {
        let root = temp_root("read");
        let words = "word ".repeat(400);
        let text = format!("# Title\n\nShort block.\n\n{words}\n");
        std::fs::write(root.join("a#1.md"), &text).unwrap();
        let server = server(&root);

        let (failed, whole) = structured(&server, "read", json!({"path": "a#1.md", "tokens": 50}));
        assert!(!failed, "{whole}");
        let part = whole["text"].as_str().unwrap();
        assert!(text.starts_with(part) && part.len() < text.len(), "{part}");
        assert!(whole["tokens"].as_u64().unwrap() <= 50, "{whole}");
        assert_eq!(whole["truncated"], true);
        assert_eq!(whole["address"], "a#1.md");
        assert_eq!(whole["untrusted"], true);
        let revision = &whole["revision"];
        assert_eq!(revision["source"], "a#1.md");
        let digest = Sha256Digest::of(text.as_bytes()).to_string();
        assert_eq!(revision["source_sha256"], digest.as_str());
        assert_eq!(revision["analysis_id"], ANALYSIS_ID);

        for args in [
            json!({"path": "a#1.md", "address": "b2"}),
            json!({"address": "a%231.md#b2"}),
        ] {
            let (failed, block) = structured(&server, "read", args.clone());
            assert!(!failed, "{args}: {block}");
            assert_eq!(block["text"], "Short block.", "{args}");
            assert_eq!(block["address"], "a%231.md#b2", "{args}");
            assert_eq!(block["truncated"], false);
        }
        for address in ["b0", "b02", "b4", "h1", "other.md#b1"] {
            let args = json!({"path": "a#1.md", "address": address});
            let (failed, refused) = structured(&server, "read", args);
            assert!(failed, "{address}: {refused}");
        }
        let (_, input) = structured(
            &server,
            "read",
            json!({"input": "A\n\nB\n", "address": "b2"}),
        );
        assert_eq!(input["text"], "B");
        assert_eq!(input["address"], "-#b2");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn cap_tokens_keeps_a_start_of_the_text_within_the_cap() {
        let texts = [
            String::new(),
            "one two three".to_owned(),
            "word ".repeat(1000),
            "é".repeat(999),
            "東京".repeat(500),
            "a,".repeat(700),
            "🙂 x".repeat(300),
        ];
        for text in &texts {
            for cap in [0, 1, 3, 10, 100, 5000] {
                let (start, truncated) = cap_tokens(text, cap);
                assert!(text.starts_with(start), "{cap}");
                assert_eq!(truncated, count_tokens(text) > cap, "{cap}");
                if truncated {
                    assert!(count_tokens(start) <= cap, "{cap}: {start}");
                } else {
                    assert_eq!(start, text);
                }
            }
        }
        assert_eq!(cap_tokens("one two three four", 3), ("one two", true));
        for (text, at_least) in [("東京都", 3), ("🙂🙂", 4), ("привет мир", 3)] {
            assert!(count_tokens(text) >= at_least, "{text}");
        }
    }

    #[test]
    fn inspect_and_check_give_block_addresses() {
        let root = temp_root("inspect");
        std::fs::write(root.join("a.md"), "# A\n\nText [x](#nowhere).\n\n- item\n").unwrap();
        let server = server(&root);
        let (failed, inspected) = structured(&server, "inspect", json!({"path": "a.md"}));
        assert!(!failed, "{inspected}");
        assert_eq!(
            inspected["parts"],
            json!([
                {"address": "a.md#b1", "kind": "Header"},
                {"address": "a.md#b2", "kind": "Para"},
                {"address": "a.md#b3", "kind": "BulletList"}
            ])
        );
        assert_eq!(inspected["outline"][0]["address"], "a.md#b1");
        assert_eq!(inspected["revision"]["source"], "a.md");
        assert_eq!(inspected["untrusted"], true);

        let (failed, checked) = structured(&server, "check", json!({"path": "a.md"}));
        assert!(!failed, "{checked}");
        let finding = &checked["findings"][0];
        assert_eq!(finding["code"], "W005");
        assert_eq!(finding["address"], "a.md#b2");
        assert_eq!(finding["severity"], "warning");
        assert!(finding.get("fix").is_some(), "{finding}");
        assert_eq!(checked["revision"]["source"], "a.md");
        std::fs::remove_dir_all(&root).unwrap();
    }
}
