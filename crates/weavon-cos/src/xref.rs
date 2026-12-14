//! The cross-reference sections of ISO 32000-1, 7.5.4, 7.5.5, 7.5.8 and
//! 7.5.8.4, read on demand.

use std::collections::HashSet;
use std::ops::Range;

use weavon_core::byte_source::ByteSource;

use crate::error::CosError;
use crate::filter;
use crate::lexer::{Lexer, Token, is_white};
use crate::limits::CosLimits;
use crate::object::{CosValue, Dict};
use crate::parser::{self, Parser, RawBody};

/// The size of one row of a cross-reference table.
const ROW: u64 = 20;
/// The window after a section in which the reader looks for `%%EOF`.
const EOF_WINDOW: u64 = 1024;

/// The form of a cross-reference section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum XrefKind {
    /// A table after the `xref` keyword, with a `trailer` dictionary.
    Table,
    /// A cross-reference stream, `/Type /XRef`, of PDF 1.5.
    Stream,
}

/// One revision of a file: one cross-reference section and its trailer.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct XrefRevision {
    /// The offset of the section, as `startxref` or `/Prev` gives it.
    pub startxref: u64,
    /// The offset after the `%%EOF` line that closes the revision, when the
    /// reader finds that line in the kibibyte after the section.
    pub end: Option<u64>,
    /// The form of the section.
    pub kind: XrefKind,
    /// The trailer dictionary, or the dictionary of the cross-reference
    /// stream.
    pub trailer: Dict,
}

/// The place of an object that a cross-reference entry gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Entry {
    Free { next: u32, generation: u16 },
    InFile { offset: u64, generation: u16 },
    InStream { stream: u32, index: u32 },
}

/// The entries of one section. A hybrid section of ISO 32000-1, 7.5.8.4,
/// has both a table and the stream of its `/XRefStm`.
pub(crate) struct Section {
    table: Vec<Subsection>,
    stream: Option<StreamRows>,
}

struct Subsection {
    first: u32,
    count: u32,
    rows: TableRows,
}

enum TableRows {
    /// Rows of `ROW` bytes each from this offset of the source. The reader
    /// reads a row when a caller looks up its object.
    Fixed(u64),
    /// Rows that are not `ROW` bytes each, read at once.
    Parsed(Vec<Option<Entry>>),
}

/// The decoded rows of a cross-reference stream.
struct StreamRows {
    widths: [usize; 3],
    /// The first object number, the count and the first row of each
    /// subsection of `/Index`.
    ranges: Vec<(u32, u32, usize)>,
    data: Vec<u8>,
}

impl Section {
    /// Returns the entry of object `number`, or `None` when the section
    /// has no entry for it.
    pub(crate) fn entry(
        &self,
        source: &dyn ByteSource,
        number: u32,
    ) -> Result<Option<Entry>, CosError> {
        let table = match find(&self.table, number, |sub| (sub.first, sub.count)) {
            Some(sub) => sub.entry(source, number)?,
            None => None,
        };
        if matches!(table, Some(Entry::InFile { .. } | Entry::InStream { .. })) {
            return Ok(table);
        }
        // A hybrid file lists the objects of its object streams only in the
        // stream of `/XRefStm`.
        let stream = self
            .stream
            .as_ref()
            .map(|rows| rows.entry(number))
            .transpose()?
            .flatten();
        Ok(stream.or(table))
    }
}

/// Sorts `ranges` by their first object number and drops the empty ones.
/// Two ranges that overlap are an error, because an object has at most one
/// entry in a section, 7.5.8.2.
fn sort_ranges<T>(ranges: &mut Vec<T>, span: impl Fn(&T) -> (u32, u32)) -> Result<(), CosError> {
    ranges.retain(|range| span(range).1 > 0);
    ranges.sort_by_key(|range| span(range).0);
    let overlap = ranges.windows(2).any(|pair| {
        let (first, count) = span(&pair[0]);
        u64::from(first) + u64::from(count) > u64::from(span(&pair[1]).0)
    });
    if overlap {
        return Err(CosError::malformed(
            "two cross-reference subsections overlap",
        ));
    }
    Ok(())
}

/// Finds the range of `number` in ranges that `sort_ranges` sorted.
fn find<T>(ranges: &[T], number: u32, span: impl Fn(&T) -> (u32, u32)) -> Option<&T> {
    let after = ranges.partition_point(|range| span(range).0 <= number);
    let range = ranges.get(after.checked_sub(1)?)?;
    let (first, count) = span(range);
    (number - first < count).then_some(range)
}

impl Subsection {
    fn entry(&self, source: &dyn ByteSource, number: u32) -> Result<Option<Entry>, CosError> {
        let index = number - self.first;
        match &self.rows {
            TableRows::Fixed(start) => {
                let at = start + u64::from(index) * ROW;
                let mut row = [0u8; ROW as usize];
                source
                    .read_exact_at(at, &mut row)
                    .map_err(|error| CosError::from(error).at(at))?;
                parse_row(&row).map_err(|error| error.at(at))
            }
            TableRows::Parsed(rows) => Ok(rows.get(index as usize).copied().flatten()),
        }
    }
}

impl StreamRows {
    fn entry(&self, number: u32) -> Result<Option<Entry>, CosError> {
        let Some(&(first, _, row)) =
            find(&self.ranges, number, |&(first, count, _)| (first, count))
        else {
            return Ok(None);
        };
        let width: usize = self.widths.iter().sum();
        let start = (row + (number - first) as usize) * width;
        let Some(mut bytes) = self.data.get(start..start + width) else {
            return Err(CosError::malformed(
                "a cross-reference stream row is missing",
            ));
        };
        let mut fields = [0u64; 3];
        for (field, &width) in fields.iter_mut().zip(&self.widths) {
            let (head, tail) = bytes.split_at(width);
            *field = head
                .iter()
                .fold(0, |value, &byte| value << 8 | u64::from(byte));
            bytes = tail;
        }
        let kind = if self.widths[0] == 0 { 1 } else { fields[0] };
        let field = |value: u64| {
            u32::try_from(value)
                .map_err(|_| CosError::malformed("a cross-reference stream field is out of range"))
        };
        Ok(match kind {
            0 => Some(Entry::Free {
                next: u32::try_from(fields[1]).unwrap_or(0),
                generation: u16::try_from(fields[2]).unwrap_or(u16::MAX),
            }),
            1 => entry_in_file(fields[1], fields[2])?,
            2 => Some(Entry::InStream {
                stream: field(fields[1])?,
                index: field(fields[2])?,
            }),
            // Each other type is a reference to the null object, 7.5.8.3.
            _ => None,
        })
    }
}

fn entry_in_file(offset: u64, generation: u64) -> Result<Option<Entry>, CosError> {
    let generation = u16::try_from(generation)
        .map_err(|_| CosError::malformed("a cross-reference generation is larger than 65535"))?;
    // Offset 0 is the header of the file, so no object can start there.
    Ok((offset != 0).then_some(Entry::InFile { offset, generation }))
}

/// Reads one row of a table: `nnnnnnnnnn ggggg n` and an end of line of two
/// bytes.
fn parse_row(row: &[u8; ROW as usize]) -> Result<Option<Entry>, CosError> {
    let digits = |range: Range<usize>| {
        row[range].iter().try_fold(0u64, |value, &byte| {
            byte.is_ascii_digit()
                .then(|| value * 10 + u64::from(byte - b'0'))
        })
    };
    let layout = row[10] == b' ' && row[16] == b' ' && row[18..].iter().all(|&byte| is_white(byte));
    match (digits(0..10), digits(11..16), row[17], layout) {
        (Some(offset), Some(generation), b'n', true) => entry_in_file(offset, generation),
        (Some(next), Some(generation), b'f', true) => Ok(Some(Entry::Free {
            next: u32::try_from(next).unwrap_or(0),
            generation: u16::try_from(generation).unwrap_or(u16::MAX),
        })),
        _ => Err(CosError::malformed(
            "a cross-reference table row is not valid",
        )),
    }
}

/// Reads the sections of one file.
struct Reader<'s> {
    source: &'s dyn ByteSource,
    shift: u64,
    limits: &'s CosLimits,
    entries: u64,
}

/// Reads each section from `startxref` through each `/Prev`, newest first.
/// `shift` is the offset of the `%PDF-` header, which each offset of the
/// file counts from.
pub(crate) fn read_chain(
    source: &dyn ByteSource,
    shift: u64,
    startxref: u64,
    limits: &CosLimits,
) -> Result<(Vec<XrefRevision>, Vec<Section>), CosError> {
    let mut reader = Reader {
        source,
        shift,
        limits,
        entries: 0,
    };
    let mut revisions = Vec::new();
    let mut sections = Vec::new();
    let mut seen = HashSet::new();
    let mut next = Some(startxref);
    while let Some(offset) = next {
        if !seen.insert(offset) {
            return Err(CosError::cycle(format!(
                "the /Prev chain comes back to the section at offset {offset}"
            )));
        }
        if revisions.len() >= limits.max_xref_revisions {
            return Err(CosError::limit(format!(
                "the /Prev chain has more revisions than max_xref_revisions, {}",
                limits.max_xref_revisions
            )));
        }
        let (revision, section) = reader.section(offset)?;
        next = match revision.trailer.get(&b"Prev"[..]) {
            None => None,
            Some(value) => Some(
                value
                    .as_i64()
                    .and_then(|prev| u64::try_from(prev).ok())
                    .ok_or_else(|| CosError::malformed("/Prev is not a non-negative integer"))?,
            ),
        };
        revisions.push(revision);
        sections.push(section);
    }
    Ok((revisions, sections))
}

impl Reader<'_> {
    fn absolute(&self, offset: u64) -> Result<u64, CosError> {
        offset
            .checked_add(self.shift)
            .filter(|&at| at < self.source.len())
            .ok_or_else(|| CosError::malformed(format!("the offset {offset} is outside the file")))
    }

    fn charge(&mut self, count: u32) -> Result<(), CosError> {
        self.entries += u64::from(count);
        if self.entries > self.limits.max_xref_entries {
            return Err(CosError::limit(format!(
                "the cross-reference sections have more entries than max_xref_entries, {}",
                self.limits.max_xref_entries
            )));
        }
        Ok(())
    }

    fn section(&mut self, startxref: u64) -> Result<(XrefRevision, Section), CosError> {
        let at = self.absolute(startxref)?;
        let mut lexer = Lexer::new(self.source, at, self.limits.max_token_bytes);
        let (kind, trailer, end, section) = match lexer.next_token()? {
            Some((_, token)) if token.is_keyword(b"xref") => {
                let (table, trailer, end) = self.table(lexer)?;
                let stream = match trailer.get(&b"XRefStm"[..]) {
                    Some(offset) => {
                        let offset = offset
                            .as_i64()
                            .and_then(|offset| u64::try_from(offset).ok())
                            .ok_or_else(|| {
                                CosError::malformed("/XRefStm is not a non-negative integer")
                            })?;
                        Some(self.stream(offset)?.0)
                    }
                    None => None,
                };
                (XrefKind::Table, trailer, end, Section { table, stream })
            }
            Some((_, Token::Int(_))) => {
                let (rows, trailer, end) = self.stream(startxref)?;
                let section = Section {
                    table: Vec::new(),
                    stream: Some(rows),
                };
                (XrefKind::Stream, trailer, end, section)
            }
            _ => {
                return Err(CosError::malformed(
                    "startxref or /Prev does not point to a cross-reference section",
                )
                .at(at));
            }
        };
        let revision = XrefRevision {
            startxref,
            end: self.revision_end(end)?,
            kind,
            trailer,
        };
        Ok((revision, section))
    }

    fn table(&mut self, mut lexer: Lexer<'_>) -> Result<(Vec<Subsection>, Dict, u64), CosError> {
        let mut table = Vec::new();
        loop {
            let offset = lexer.offset();
            let Some((at, token)) = lexer.next_token()? else {
                return Err(
                    CosError::malformed("the file ends in a cross-reference table").at(offset),
                );
            };
            match token {
                Token::Keyword(word) if word == b"trailer" => break,
                Token::Int(first) => {
                    let count = match lexer.next_token()? {
                        Some((_, Token::Int(count))) => u32::try_from(count).ok(),
                        _ => None,
                    };
                    let range = u32::try_from(first).ok().zip(count);
                    let Some((first, count)) =
                        range.filter(|&(first, count)| first.checked_add(count).is_some())
                    else {
                        return Err(CosError::malformed(
                            "a cross-reference subsection header is not valid",
                        )
                        .at(at));
                    };
                    // An empty subsection costs one entry, so that the
                    // count of subsections has a limit too.
                    self.charge(count.max(1))?;
                    let rows = self.rows(&mut lexer, count)?;
                    table.push(Subsection { first, count, rows });
                }
                _ => {
                    return Err(CosError::malformed(
                        "a cross-reference table holds a token that is not a subsection",
                    )
                    .at(at));
                }
            }
        }
        let mut parser = Parser::from_lexer(lexer, self.limits);
        let CosValue::Dict(trailer) = parser.value()? else {
            return Err(CosError::malformed("the trailer is not a dictionary"));
        };
        sort_ranges(&mut table, |sub| (sub.first, sub.count))?;
        Ok((table, trailer, parser.lexer().offset()))
    }

    fn rows(&mut self, lexer: &mut Lexer<'_>, count: u32) -> Result<TableRows, CosError> {
        lexer.skip_space()?;
        let start = lexer.offset();
        let end = start + u64::from(count) * ROW;
        if count > 0 && self.fixed_rows(lexer, start, end)? {
            lexer.seek(end);
            return Ok(TableRows::Fixed(start));
        }
        lexer.seek(start);
        let mut rows = Vec::new();
        for _ in 0..count {
            let at = lexer.offset();
            let offset = row_number(lexer)?;
            let generation = row_number(lexer)?;
            let entry = match lexer.next_token()? {
                Some((_, token)) if token.is_keyword(b"n") => entry_in_file(offset, generation)?,
                Some((_, token)) if token.is_keyword(b"f") => Some(Entry::Free {
                    next: u32::try_from(offset).unwrap_or(0),
                    generation: u16::try_from(generation).unwrap_or(u16::MAX),
                }),
                _ => return Err(CosError::malformed("a cross-reference row has no n or f").at(at)),
            };
            rows.push(entry);
        }
        Ok(TableRows::Parsed(rows))
    }

    /// Returns `true` when the first row has the layout of `ROW` bytes and a
    /// subsection header or `trailer` follows the last row.
    fn fixed_rows(&self, lexer: &mut Lexer<'_>, start: u64, end: u64) -> Result<bool, CosError> {
        if end > self.source.len() {
            return Ok(false);
        }
        let mut row = [0u8; ROW as usize];
        self.source.read_exact_at(start, &mut row)?;
        if parse_row(&row).is_err() {
            return Ok(false);
        }
        lexer.seek(end);
        lexer.skip_space()?;
        Ok(matches!(lexer.cursor().peek()?, Some(b'0'..=b'9' | b't')))
    }

    /// Reads the cross-reference stream at `offset`. Returns its rows, its
    /// dictionary and the offset after `endstream`.
    fn stream(&mut self, offset: u64) -> Result<(StreamRows, Dict, u64), CosError> {
        let at = self.absolute(offset)?;
        let raw = parser::read_indirect(self.source, at, self.limits)?;
        let RawBody::Stream(dict, start) = raw.body else {
            return Err(CosError::malformed("the cross-reference stream is not a stream").at(at));
        };
        if dict.get(&b"Type"[..]).and_then(CosValue::as_name) != Some(b"XRef") {
            return Err(
                CosError::malformed("the cross-reference stream has no /Type /XRef").at(at),
            );
        }
        let length = dict
            .get(&b"Length"[..])
            .and_then(CosValue::as_i64)
            .and_then(|length| u64::try_from(length).ok())
            .ok_or_else(|| {
                CosError::malformed(
                    "the /Length of a cross-reference stream is not a direct integer",
                )
                .at(at)
            })?;
        let end = parser::stream_end(self.source, start, length, self.limits)?;
        let size = trailer_size(&dict, self.limits)?;
        let widths = widths(&dict)?;
        let ranges = self.index(&dict, size)?;
        let filters = filter::direct_filters(&dict)?;
        let max = self.limits.max_stream_bytes;
        let data = filter::decode(
            parser::read_range(self.source, start, length, max)?,
            &filters,
            max,
        )?;
        let rows = ranges
            .last()
            .map_or(0, |&(_, count, first)| first + count as usize);
        if (data.len() as u64) < rows as u64 * widths.iter().sum::<usize>() as u64 {
            return Err(CosError::malformed(
                "the cross-reference stream has fewer rows than its /Index",
            )
            .at(at));
        }
        Ok((
            StreamRows {
                widths,
                ranges,
                data,
            },
            dict,
            end,
        ))
    }

    /// Reads `/Index`, or `[0 /Size]` when it is missing.
    fn index(&mut self, dict: &Dict, size: u32) -> Result<Vec<(u32, u32, usize)>, CosError> {
        let pairs: Vec<u32> = match dict.get(&b"Index"[..]) {
            None => vec![0, size],
            Some(CosValue::Array(items)) if items.len() % 2 == 0 => items
                .iter()
                .map(|item| item.as_i64().and_then(|value| u32::try_from(value).ok()))
                .collect::<Option<_>>()
                .ok_or_else(|| CosError::malformed("an /Index item is not an object number"))?,
            Some(_) => return Err(CosError::malformed("/Index is not an array of pairs")),
        };
        let mut ranges = Vec::new();
        let mut row = 0usize;
        for &[first, count] in pairs.as_chunks::<2>().0 {
            if first.checked_add(count).is_none() {
                return Err(CosError::malformed("an /Index subsection is out of range"));
            }
            self.charge(count.max(1))?;
            ranges.push((first, count, row));
            row += count as usize;
        }
        sort_ranges(&mut ranges, |&(first, count, _)| (first, count))?;
        Ok(ranges)
    }

    /// Returns the offset after the `%%EOF` line that follows `from`.
    fn revision_end(&self, from: u64) -> Result<Option<u64>, CosError> {
        let size = self.source.len().saturating_sub(from).min(EOF_WINDOW) as usize;
        let mut window = vec![0u8; size];
        self.source.read_exact_at(from, &mut window)?;
        let Some(at) = window.windows(5).position(|bytes| bytes == b"%%EOF") else {
            return Ok(None);
        };
        let rest = &window[at + 5..];
        let eol = match rest {
            [b'\r', b'\n', ..] => 2,
            [b'\r' | b'\n', ..] => 1,
            _ => 0,
        };
        Ok(Some(from + (at + 5 + eol) as u64))
    }
}

fn row_number(lexer: &mut Lexer<'_>) -> Result<u64, CosError> {
    let at = lexer.offset();
    match lexer.next_token()? {
        Some((_, Token::Int(value))) => u64::try_from(value).ok(),
        _ => None,
    }
    .ok_or_else(|| CosError::malformed("a cross-reference row is not valid").at(at))
}

fn widths(dict: &Dict) -> Result<[usize; 3], CosError> {
    let invalid = || CosError::malformed("/W is not three widths of 0 to 8 bytes");
    let items = dict
        .get(&b"W"[..])
        .and_then(CosValue::as_array)
        .ok_or_else(invalid)?;
    let mut widths = [0usize; 3];
    if items.len() != 3 {
        return Err(invalid());
    }
    for (width, item) in widths.iter_mut().zip(items) {
        *width = item
            .as_i64()
            .and_then(|value| usize::try_from(value).ok())
            .filter(|&value| value <= 8)
            .ok_or_else(invalid)?;
    }
    if widths[1] == 0 && widths[2] == 0 && widths[0] == 0 {
        return Err(invalid());
    }
    Ok(widths)
}

/// Returns the `/Size` of a trailer.
pub(crate) fn trailer_size(trailer: &Dict, limits: &CosLimits) -> Result<u32, CosError> {
    let size = trailer
        .get(&b"Size"[..])
        .and_then(CosValue::as_i64)
        .and_then(|size| u32::try_from(size).ok())
        .ok_or_else(|| CosError::malformed("the trailer /Size is not an object count"))?;
    if size > limits.max_objects {
        return Err(CosError::limit(format!(
            "the trailer /Size is larger than max_objects, {}",
            limits.max_objects
        )));
    }
    Ok(size)
}
