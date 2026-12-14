//! A large file opens and gives a late page with a small part of its
//! bytes read.

use std::io;
use std::sync::atomic::{AtomicU64, Ordering};

use weavon_core::byte_source::{ByteSource, SliceSource};
use weavon_core::locator::PageNo;
use weavon_cos::{CosDocument, CosErrorKind, CosLimits, CosValue};

use crate::fixture::{Pdf, id};

/// A source that counts the bytes of each read.
struct Counting<S> {
    inner: S,
    read: AtomicU64,
}

impl<S: ByteSource> ByteSource for Counting<S> {
    fn len(&self) -> u64 {
        self.inner.len()
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        let count = self.inner.read_at(offset, buf)?;
        self.read.fetch_add(count as u64, Ordering::Relaxed);
        Ok(count)
    }
}

const PAGES: u32 = 5000;
const FANOUT: u32 = 10;
const PADDING: usize = 1700;

/// A file of 5000 pages in a tree of 10 children for each node. Each page
/// has a content stream of `PADDING` bytes, so the file is much larger
/// than the read budget of the tests.
fn large_file() -> Vec<u8> {
    let mut pdf = Pdf::new();
    let mut next = 3u32;
    let mut level: Vec<(u32, u32)> = Vec::new();
    for _ in 0..PAGES {
        let (page, contents) = (next, next + 1);
        next += 2;
        let mut data = format!("BT (page {page}) Tj ET ").into_bytes();
        data.resize(PADDING, b' ');
        pdf.stream(contents, "", &data);
        pdf.object(page, format!("<< /Type /Page /Contents {contents} 0 R >>"));
        level.push((page, 1));
    }
    while level.len() > 1 {
        let mut parents = Vec::new();
        for group in level.chunks(FANOUT as usize) {
            let kids: Vec<String> = group.iter().map(|(kid, _)| format!("{kid} 0 R")).collect();
            let count: u32 = group.iter().map(|(_, count)| count).sum();
            let node = if level.len() <= FANOUT as usize {
                2
            } else {
                next
            };
            if node == next {
                next += 1;
            }
            pdf.object(
                node,
                format!(
                    "<< /Type /Pages /Kids [{}] /Count {count} /MediaBox [0 0 612 792] >>",
                    kids.join(" ")
                ),
            );
            parents.push((node, count));
        }
        level = parents;
    }
    pdf.object(1, "<< /Type /Catalog /Pages 2 0 R >>");
    let rows = pdf.rows();
    pdf.table(&rows, &format!("/Size {next} /Root 1 0 R"));
    pdf.bytes
}

#[test]
fn page_4999_of_a_large_file_reads_a_small_part_of_it() {
    let bytes = large_file();
    assert!(bytes.len() > 8 << 20, "the file has {} bytes", bytes.len());
    let budget = 256 << 10;
    let source = Counting {
        inner: SliceSource(bytes.as_slice()),
        read: AtomicU64::new(0),
    };
    let limits = crate::fixture::limits(|limits| {
        limits.max_read_bytes = budget;
    });
    let mut document = CosDocument::open(source, limits).unwrap();
    assert_eq!(document.page_count().unwrap(), PAGES);
    let page = document.page(PAGES - 1).unwrap();
    assert_eq!(page.media_box, Some([0.0, 0.0, 612.0, 792.0]));
    let CosValue::Stream(contents) = document.get_object(page.contents[0]).unwrap() else {
        panic!("not a stream");
    };
    let text = document.decode_stream(&contents).unwrap();
    assert!(text.starts_with(format!("BT (page {}) Tj ET", page.obj_id.number()).as_bytes()));
    assert_eq!(page.obj_id, id(3 + 2 * (PAGES - 1)));
    let same = document.page_by_no(PageNo::new(PAGES).unwrap()).unwrap();
    assert_eq!(same.obj_id, page.obj_id);
    let read = document.bytes_read();
    assert!(read < budget, "the reads took {read} bytes");
    // The table has a row of fixed width for each of the 10003 objects,
    // so a reader that reads the whole table fails this bound.
    assert!(
        read < 96 << 10,
        "the reads took {read} of {} bytes",
        bytes.len()
    );
}

#[test]
fn the_read_budget_stops_a_walk_that_reads_too_much() {
    let bytes = large_file();
    let limits = crate::fixture::limits(|limits| {
        limits.max_read_bytes = 16 << 10;
    });
    let mut document = CosDocument::open_bytes(&bytes, limits).unwrap();
    let error = (0..PAGES)
        .map(|index| document.page(index))
        .find_map(Result::err)
        .unwrap();
    assert_eq!(error.kind(), CosErrorKind::Limit);
    assert_eq!(error.code(), "E_PDF_LIMIT");
}

#[test]
fn a_large_stream_costs_no_read_until_a_caller_asks_for_its_bytes() {
    let mut pdf = Pdf::new();
    pdf.stream(1, "/Subtype /Image", &vec![7u8; 4 << 20]);
    let rows = pdf.rows();
    pdf.table(&rows, "/Size 2");
    let mut document = CosDocument::open_bytes(&pdf.bytes, CosLimits::default()).unwrap();
    let CosValue::Stream(stream) = document.get_object(id(1)).unwrap() else {
        panic!("not a stream");
    };
    assert!(
        document.bytes_read() < 16 << 10,
        "{}",
        document.bytes_read()
    );
    assert_eq!(document.stream_bytes(&stream).unwrap().len(), 4 << 20);
}
