use weavon_core::byte_source::SliceSource;

use super::*;

/// A file with a catalog and a stream with a wrong `/Length`, and no
/// cross-reference table.
fn file(data: &[u8]) -> Vec<u8> {
    let mut file = b"%PDF-1.7\n1 0 obj\n<< /Type /Catalog >>\nendobj\n".to_vec();
    file.extend(b"2 0 obj\n<< /Length 99 >>\nstream\n");
    file.extend(data);
    file.extend(b"endstream\nendobj\n");
    file
}

fn stream_data(document: &mut Document<'_>, file: &[u8]) -> Vec<u8> {
    match document.get(2) {
        Ok(Object::Stream(stream)) => file[stream.data.clone()].to_vec(),
        other => panic!("object 2 is not a stream: {other:?}"),
    }
}

#[test]
fn a_stream_with_a_wrong_length_ends_before_the_line_end_of_endstream() {
    let context = Context::pure();
    let password = Password::default();
    let cases: [(&[u8], &[u8]); 6] = [
        (b"abc\r\n", b"abc"),
        (b"abc\n", b"abc"),
        (b"abc\r", b"abc"),
        (b"abc", b"abc"),
        (b"abc\n\n", b"abc\n"),
        (b"\n", b""),
    ];
    for (data, expected) in cases {
        let file = file(data);
        let source = SliceSource(file.as_slice());
        let mut memory = Document::open(&file, &context, &password).expect("open the file");
        let mut windows =
            Document::open_source(&source, &context, &password).expect("open the source");
        assert_eq!(stream_data(&mut memory, &file), expected, "{data:?}");
        assert_eq!(stream_data(&mut windows, &file), expected, "{data:?}");
    }
}
