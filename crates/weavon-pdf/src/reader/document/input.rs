//! The bytes of a PDF file: a slice in memory, or a [`ByteSource`] that
//! the reader reads one window at a time.

use std::borrow::Cow;
use std::ops::{Deref, Range};

use weavon_core::byte_source::ByteSource;

use super::parse_error;
use crate::PdfResult as Result;

/// The size of the first window that a search or a parse reads from a
/// source.
pub(super) const FIRST_WINDOW: usize = 1 << 10;

pub(super) enum Input<'a> {
    Memory(&'a [u8]),
    Source {
        source: &'a dyn ByteSource,
        len: usize,
    },
}

/// Bytes of the file from the offset `base`.
pub(super) struct Window<'a> {
    pub(super) base: usize,
    /// `true` when the window ends at the end of the file.
    pub(super) complete: bool,
    data: Cow<'a, [u8]>,
}

impl Deref for Window<'_> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.data
    }
}

impl<'a> Input<'a> {
    pub(super) fn len(&self) -> usize {
        match self {
            Input::Memory(bytes) => bytes.len(),
            Input::Source { len, .. } => *len,
        }
    }

    /// Returns at least the bytes from `start` to `start + len`, or to the
    /// end of the file. A file in memory gives all its bytes.
    pub(super) fn window(&self, start: usize, len: usize) -> Result<Window<'a>> {
        Ok(match self {
            Input::Memory(bytes) => Window {
                base: 0,
                complete: true,
                data: Cow::Borrowed(*bytes),
            },
            Input::Source { source, len: size } => {
                let start = start.min(*size);
                let end = start.saturating_add(len).min(*size);
                Window {
                    base: start,
                    complete: end == *size,
                    data: Cow::Owned(read(*source, start..end)?),
                }
            }
        })
    }

    /// Returns the bytes of `range`, or no byte when `range` is not in the
    /// file.
    pub(super) fn bytes(&self, range: Range<usize>) -> Result<Cow<'a, [u8]>> {
        let valid = range.start <= range.end && range.end <= self.len();
        Ok(match self {
            _ if !valid => Cow::Borrowed(&[]),
            Input::Memory(bytes) => Cow::Borrowed(&bytes[range]),
            Input::Source { source, .. } => Cow::Owned(read(*source, range)?),
        })
    }

    pub(super) fn byte(&self, at: usize) -> Result<Option<u8>> {
        Ok(self.bytes(at..at.saturating_add(1))?.first().copied())
    }

    /// Returns the first position of `needle` from `from` to `to`.
    pub(super) fn find(&self, needle: &[u8], from: usize, to: usize) -> Result<Option<usize>> {
        let to = to.min(self.len());
        let mut start = from;
        let mut size = FIRST_WINDOW;
        while start < to {
            let window = self.window(start, size)?;
            let end = (window.base + window.len()).min(to);
            let found = window
                .get(..end - window.base)
                .and_then(|bytes| super::find(bytes, needle, start - window.base));
            if let Some(found) = found {
                return Ok(Some(window.base + found));
            }
            if end >= to {
                break;
            }
            start = (end + 1).saturating_sub(needle.len()).max(start + 1);
            size = size.saturating_mul(2).min(1 << 20);
        }
        Ok(None)
    }
}

fn read(source: &dyn ByteSource, range: Range<usize>) -> Result<Vec<u8>> {
    let mut data = vec![0; range.len()];
    source
        .read_exact_at(range.start as u64, &mut data)
        .map_err(|error| parse_error(format!("the input does not read: {error}")))?;
    Ok(data)
}
