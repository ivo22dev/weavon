//! The bytes of a value, in the syntax that the lexer reads back to the
//! same value.

use std::io::Write;

use crate::error::CosError;
use crate::object::{CosValue, ObjId};

/// Writes `value`. A stream is not a value here, and the nesting of
/// arrays and dictionaries is at most `depth`.
pub(crate) fn write_value(
    out: &mut Vec<u8>,
    value: &CosValue,
    depth: usize,
) -> Result<(), CosError> {
    match value {
        CosValue::Null => out.extend_from_slice(b"null"),
        CosValue::Bool(true) => out.extend_from_slice(b"true"),
        CosValue::Bool(false) => out.extend_from_slice(b"false"),
        CosValue::Int(value) => push_display(out, value),
        CosValue::Real(value) => write_real(out, *value)?,
        CosValue::Name(name) => write_name(out, name),
        CosValue::String(bytes) => write_string(out, bytes),
        CosValue::Ref(id) => write_ref(out, *id),
        CosValue::Array(items) => {
            let depth = deeper(depth)?;
            out.push(b'[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(b' ');
                }
                write_value(out, item, depth)?;
            }
            out.push(b']');
        }
        CosValue::Dict(dict) => {
            let depth = deeper(depth)?;
            out.extend_from_slice(b"<<");
            for (key, item) in dict {
                write_name(out, key);
                out.push(b' ');
                write_value(out, item, depth)?;
            }
            out.extend_from_slice(b">>");
        }
        CosValue::Stream(_) => {
            return Err(CosError::malformed(
                "a stream can only be the value of an indirect object",
            ));
        }
    }
    Ok(())
}

fn deeper(depth: usize) -> Result<usize, CosError> {
    depth
        .checked_sub(1)
        .ok_or_else(|| CosError::limit("a value nests deeper than max_nesting_depth"))
}

fn push_display(out: &mut Vec<u8>, value: impl std::fmt::Display) {
    let _ = write!(out, "{value}");
}

pub(crate) fn write_ref(out: &mut Vec<u8>, id: ObjId) {
    push_display(out, id);
}

/// Writes a finite real number in the shortest form that reads back to the
/// same value, always with a decimal point so that it reads back as a real
/// number.
fn write_real(out: &mut Vec<u8>, value: f64) -> Result<(), CosError> {
    if !value.is_finite() {
        return Err(CosError::malformed("a real number is not finite"));
    }
    let start = out.len();
    push_display(out, value);
    if !out[start..].contains(&b'.') {
        out.extend_from_slice(b".0");
    }
    Ok(())
}

/// Writes a name with a `#xx` escape for each byte that is not a regular
/// printable character.
pub(crate) fn write_name(out: &mut Vec<u8>, name: &[u8]) {
    out.push(b'/');
    for &byte in name {
        let plain = (0x21..=0x7E).contains(&byte)
            && !matches!(
                byte,
                b'#' | b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
            );
        if plain {
            out.push(byte);
        } else {
            let _ = write!(out, "#{byte:02X}");
        }
    }
}

/// Writes a literal string. The escapes keep each parenthesis, each
/// backslash and each end-of-line byte.
fn write_string(out: &mut Vec<u8>, bytes: &[u8]) {
    out.push(b'(');
    for &byte in bytes {
        match byte {
            b'(' | b')' | b'\\' => out.extend_from_slice(&[b'\\', byte]),
            b'\r' => out.extend_from_slice(b"\\r"),
            b'\n' => out.extend_from_slice(b"\\n"),
            _ => out.push(byte),
        }
    }
    out.push(b')');
}
