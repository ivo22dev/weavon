//! The document tools `inspect`, `extract` and `check`, with block addresses.
//!
//! The results have the members of the MCP tools `inspect`, `read` and
//! `check` of `weavon-server`, so each interface gives the same addresses.
//! An address is `SOURCE#bN`, where `N` counts the top-level blocks from 1
//! (`docs/adr/0002-locators.md`). PDF, PPTX and XLSX documents have no block
//! addresses.
//!
//! `crates/weavon-c/src/document_tools.rs` and
//! `crates/weavon-wasm/src/api/document_tools.rs` are the same file. A test of
//! `weavon-wasm` fails when they differ.

#![forbid(unsafe_code)]

use std::ops::Range;
use std::path::Path;

use weavon::WEAVON_VERSION;
use weavon::formats;
use weavon::lint::{LintOptions, lint_document};
use weavon::pipeline::read_bytes;
use weavon::rag::estimate_tokens;
use weavon::shield::{EnvelopeMeta, UntrustedEnvelope};
use weavon_ast::json::JsonWriter;
use weavon_ast::source::NodePath;
use weavon_ast::walk::query_inlines;
use weavon_ast::{Block, Inline, Pandoc, drop_deep};
use weavon_core::locator::{BlockNo, Locator, LocatorError, Part};
use weavon_core::revision::{AnalysisId, Revision, Sha256Digest};
use weavon_core::shared::block_kind_name;
use weavon_core::{CompatMode, Context, Diagnostic, Error, FormatId, Output, WriterOptions};

/// The source name of an input that has no name.
pub(crate) const UNNAMED_SOURCE: &str = "-";

/// The token limit of `extract` when the caller gives none.
pub(crate) const DEFAULT_TOKENS: usize = 4000;

/// Why a document tool failed.
#[derive(Debug)]
pub(crate) enum ToolError {
    /// An argument is not valid, for example an address of a missing block.
    Argument(String),
    /// Weavon could not read or write the document.
    Weavon(Error),
}

impl From<Error> for ToolError {
    fn from(error: Error) -> Self {
        ToolError::Weavon(error)
    }
}

/// A document with the source range of each top-level block.
pub(crate) struct Parsed {
    revision: Revision,
    format: String,
    doc: Pandoc,
    text: Option<String>,
    ranges: Vec<Option<Range<usize>>>,
    sorted_starts: Vec<(usize, usize)>,
    addressable: bool,
}

impl Drop for Parsed {
    fn drop(&mut self) {
        drop_deep(std::mem::take(&mut self.doc));
    }
}

/// Reads a document in native mode and records the source range of each
/// top-level block. `name` is the source name of the addresses and the
/// revision. With no `from`, the name and the bytes give the format.
pub(crate) fn parse(
    bytes: &[u8],
    name: Option<&str>,
    from: Option<&str>,
    main_content: bool,
    clean: bool,
    cx: &mut Context,
) -> Result<Parsed, Error> {
    let format = match from {
        Some(from) => from.to_owned(),
        None => formats::native_input_format(name.unwrap_or_default(), bytes)?.to_owned(),
    };
    let family = formats::format_spec_with_mode(&format, CompatMode::Native).name;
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
        main_content,
        clean,
        cx,
    )?;
    let count = read.document.blocks.len();
    let mut ranges = Vec::with_capacity(count);
    let mut sorted_starts = Vec::with_capacity(count);
    for index in 0..count {
        let range = u32::try_from(index).ok().and_then(|index| {
            Some(
                cx.span_table()
                    .get(&NodePath::from_indices([index]))?
                    .range(),
            )
        });
        if let Some(range) = &range {
            sorted_starts.push((range.start, index));
        }
        ranges.push(range);
    }
    sorted_starts.sort_unstable();
    let analysis = AnalysisId::new(format!("weavon-{WEAVON_VERSION}/blocks"));
    Ok(Parsed {
        revision: Revision::new(
            name.unwrap_or(UNNAMED_SOURCE),
            Sha256Digest::of(bytes),
            analysis,
        ),
        format,
        doc: read.document,
        text: read.text,
        ranges,
        sorted_starts,
        addressable,
    })
}

impl Parsed {
    fn address(&self, index: usize) -> Option<String> {
        let block = BlockNo::new(u32::try_from(index + 1).ok()?)?;
        let source = self.revision.source_id.as_str();
        let locator = Locator::new(source, Part::DocBlock { block }).ok()?;
        self.addressable.then(|| locator.to_string())
    }

    fn block_at(&self, offset: usize) -> Option<usize> {
        let after = self
            .sorted_starts
            .partition_point(|&(start, _)| start <= offset);
        let (_, index) = *self.sorted_starts.get(after.checked_sub(1)?)?;
        let range = self.ranges.get(index)?.as_ref()?;
        range.contains(&offset).then_some(index)
    }

    fn block_index(&self, part: &Part) -> Result<usize, ToolError> {
        let count = self.doc.blocks.len();
        let block = match part {
            _ if !self.addressable => {
                return Err(ToolError::Argument(format!(
                    "a {} document has no block addresses; extract it with no address",
                    self.format
                )));
            }
            Part::DocBlock { block } => block.get(),
            _ => {
                return Err(ToolError::Argument(
                    "the address names a block, for example `b2`".to_owned(),
                ));
            }
        };
        match usize::try_from(block - 1) {
            Ok(index) if index < count => Ok(index),
            _ if count == 0 => Err(ToolError::Argument("the document has no blocks".to_owned())),
            _ => Err(ToolError::Argument(format!(
                "the document has no block b{block}; its blocks are b1 to b{count}"
            ))),
        }
    }

    fn block_text(&self, index: usize, cx: &mut Context) -> Result<String, Error> {
        let range = self.ranges.get(index).cloned().flatten();
        if let Some(text) = self
            .text
            .as_deref()
            .zip(range)
            .and_then(|(text, range)| text.get(range))
        {
            return Ok(text.to_owned());
        }
        let block = Pandoc {
            blocks: vec![self.doc.blocks[index].clone()],
            ..Pandoc::default()
        };
        let text = markdown(&block, cx);
        drop_deep(block);
        text
    }

    fn whole_text(&self, cx: &mut Context) -> Result<String, Error> {
        match &self.text {
            Some(text) => Ok(text.clone()),
            None => markdown(&self.doc, cx),
        }
    }

    fn write_revision(&self, w: &mut JsonWriter) {
        w.field("revision", |w| {
            w.object(|w| {
                w.field_str("source", &self.revision.source_id)
                    .field_str("source_sha256", &self.revision.digest.to_string())
                    .field_str("analysis_id", &self.revision.analysis.segmentation_version);
            });
        });
    }
}

/// Writes the member `address` when the block has an address.
fn address_field(w: &mut JsonWriter, address: Option<&str>) {
    if let Some(address) = address {
        w.field_str("address", address);
    }
}

fn markdown(doc: &Pandoc, cx: &mut Context) -> Result<String, Error> {
    let spec = formats::format_spec_with_mode("llm-markdown", CompatMode::Native);
    let writer = formats::writer_with_mode(&spec.name, CompatMode::Native)
        .ok_or_else(|| Error::UnknownWriter("llm-markdown".into()))?;
    let mut options = WriterOptions::default();
    options.extensions = spec.extensions_with_mode(CompatMode::Native)?;
    options.native_features = true;
    Ok(match writer.write(doc, &options, cx)? {
        Output::Text(text) => text.into_string(),
        Output::Binary(_) => String::new(),
    })
}

fn plain(inlines: &Vec<Inline>) -> String {
    let mut out = String::new();
    query_inlines(inlines, |inline| match inline {
        Inline::Str(text) => out.push_str(text),
        Inline::Code(b) => out.push_str(&b.1),
        Inline::Space | Inline::SoftBreak | Inline::LineBreak => out.push(' '),
        _ => {}
    });
    out
}

/// Returns the format, the metadata keys, the outline and the address of
/// each top-level block, as JSON.
pub(crate) fn inspect(parsed: &Parsed) -> String {
    let doc = &parsed.doc;
    let mut w = JsonWriter::new();
    w.object(|w| {
        w.field_str("format", &parsed.format)
            .field_usize("blocks", doc.blocks.len());
        w.field("metadata", |w| {
            w.array(|w| {
                for key in doc.meta.0.keys() {
                    w.item_str(key);
                }
            });
        });
        w.field("outline", |w| {
            w.array(|w| {
                for (index, block) in doc.blocks.iter().enumerate() {
                    if let Block::Header(b) = block {
                        w.item(|w| {
                            w.object(|w| {
                                w.field_i64("level", b.0)
                                    .field_str("id", &b.1.id)
                                    .field_str("text", &plain(&b.2));
                                address_field(w, parsed.address(index).as_deref());
                            });
                        });
                    }
                }
            });
        });
        parsed.write_revision(w);
        w.field("parts", |w| {
            w.array(|w| {
                for (index, block) in doc.blocks.iter().enumerate() {
                    w.item(|w| {
                        w.object(|w| {
                            w.field_str("kind", block_kind_name(block));
                            address_field(w, parsed.address(index).as_deref());
                        });
                    });
                }
            });
        });
    });
    w.into_string()
}

fn locate(address: &str) -> Result<Locator, ToolError> {
    let text = if address.contains('#') {
        address.to_owned()
    } else {
        format!("{UNNAMED_SOURCE}#{address}")
    };
    text.parse().map_err(|error: LocatorError| {
        ToolError::Argument(format!("the address `{address}` is not valid. {error}"))
    })
}

/// Returns the text of the document, or of the block at `address`, with at
/// most `tokens` tokens, as JSON. With `envelope`, the text is in an
/// untrusted-content envelope.
pub(crate) fn extract(
    parsed: &Parsed,
    address: Option<&str>,
    tokens: usize,
    envelope: bool,
    cx: &mut Context,
) -> Result<String, ToolError> {
    let locator = address.map(locate).transpose()?;
    let source = parsed.revision.source_id.as_str();
    if let Some(named) = locator
        .as_ref()
        .filter(|_| address.is_some_and(|a| a.contains('#')))
        && Path::new(named.path()) != Path::new(source)
    {
        return Err(ToolError::Argument(format!(
            "the address `{}` names another file",
            address.unwrap_or_default()
        )));
    }
    let (text, address) = match &locator {
        Some(locator) => {
            let index = parsed.block_index(locator.part())?;
            (parsed.block_text(index, cx)?, parsed.address(index))
        }
        None => (parsed.whole_text(cx)?, Some(source.to_owned())),
    };
    let Capped { text, truncated } = cap_tokens(&text, tokens);
    let estimate = upper_token_estimate(text);
    let text = if envelope {
        let mut meta = EnvelopeMeta::unscanned(&[]);
        meta.source_sha256 = parsed.revision.digest;
        if source != UNNAMED_SOURCE {
            meta = meta.with_source(source);
        }
        UntrustedEnvelope::wrap_text(text, meta)
    } else {
        text.to_owned()
    };
    let mut w = JsonWriter::new();
    w.object(|w| {
        w.field_str("text", &text);
        parsed.write_revision(w);
        w.field_usize("tokens", estimate)
            .field_bool("truncated", truncated);
        address_field(w, address.as_deref());
    });
    Ok(w.into_string())
}

/// Checks the document and returns each finding with its address, as JSON.
/// The checks do not read linked files.
pub(crate) fn check(parsed: &Parsed, cx: &mut Context) -> String {
    let diagnostics = lint_document(
        &parsed.doc,
        parsed.text.as_deref(),
        &LintOptions::default(),
        cx,
    );
    let mut w = JsonWriter::new();
    w.object(|w| {
        w.field("findings", |w| {
            w.array(|w| {
                for diagnostic in &diagnostics {
                    w.item(|w| write_finding(parsed, diagnostic, cx, w));
                }
            });
        });
        parsed.write_revision(w);
    });
    w.into_string()
}

fn write_finding(parsed: &Parsed, diagnostic: &Diagnostic, cx: &Context, w: &mut JsonWriter) {
    let address = diagnostic
        .primary
        .and_then(|span| parsed.block_at(span.start as usize))
        .and_then(|index| parsed.address(index));
    let location = diagnostic
        .primary
        .and_then(|span| cx.source_map().lookup_range(span));
    w.object(|w| {
        w.field_str("code", &diagnostic.code)
            .field_str("severity", diagnostic.severity.as_str())
            .field_str("message", &diagnostic.message);
        address_field(w, address.as_deref());
        if let Some(range) = &location {
            w.field("location", |w| {
                w.object(|w| {
                    w.field_u64("start_line", u64::from(range.start.line))
                        .field_u64("start_col", u64::from(range.start.col))
                        .field_u64("end_line", u64::from(range.end.line))
                        .field_u64("end_col", u64::from(range.end.col));
                });
            });
        }
        if diagnostic.help.is_some() || diagnostic.suggestion.is_some() {
            let text = diagnostic.help.clone().unwrap_or_else(|| {
                format!(
                    "Use `{}`.",
                    diagnostic.suggestion.as_deref().unwrap_or_default()
                )
            });
            w.field("fix", |w| {
                w.object(|w| {
                    w.field_str("text", &text);
                    if let (Some(suggestion), Some(_)) = (&diagnostic.suggestion, &location) {
                        w.field_str("kind", "edit").field_str("replace", suggestion);
                    }
                });
            });
        }
    });
}

/// Returns an estimate of the tokens of `text` that is at least the estimate
/// of a word tokenizer.
fn upper_token_estimate(text: &str) -> usize {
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

struct Capped<'t> {
    text: &'t str,
    truncated: bool,
}

/// Cuts `text` at a space or a line end so that it has at most `cap` tokens.
fn cap_tokens(text: &str, cap: usize) -> Capped<'_> {
    if upper_token_estimate(text) <= cap {
        return Capped {
            text,
            truncated: false,
        };
    }
    let start = |end: usize| {
        let end = (0..=end)
            .rev()
            .find(|&end| text.is_char_boundary(end))
            .unwrap_or_default();
        text.get(..end).unwrap_or_default()
    };
    let (mut fits, mut over) = (
        0,
        text.len().min(cap.saturating_mul(4).saturating_add(4)) + 1,
    );
    while over - fits > 1 {
        let middle = fits + (over - fits) / 2;
        if upper_token_estimate(start(middle)) <= cap {
            fits = middle;
        } else {
            over = middle;
        }
    }
    let start = start(fits);
    let cut = match start.rfind([' ', '\n']) {
        Some(end) if !start[..end].trim_end().is_empty() => &start[..end],
        _ => start,
    };
    Capped {
        text: cut.trim_end(),
        truncated: true,
    }
}
