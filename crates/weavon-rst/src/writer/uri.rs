//! The test that decides when the writer writes a link as a bare URL.

use weavon_ast::Inline;

/// Returns the text that Pandoc 3.14 writes for a link with a bare URL. The
/// label must be one `Str` that is the URL, or the address of a `mailto:`
/// URL, and the URL must be a URI with a known scheme.
pub(super) fn bare_link<'a>(label: &'a [Inline], url: &str) -> Option<&'a str> {
    let text = sole_text(label)?;
    let same = match url.strip_prefix("mailto:") {
        Some(address) => text == address,
        None => text == url,
    };
    (same && is_uri(url)).then_some(text)
}

/// Returns the text of the one `Str` in `label`. Emphasis, a citation, spaces,
/// and empty text around it do not count.
fn sole_text(label: &[Inline]) -> Option<&str> {
    let mut found = None;
    for inline in label {
        let text = match inline {
            Inline::Space | Inline::SoftBreak => continue,
            Inline::Str(text) if text.is_empty() => continue,
            Inline::Str(text) => text.as_str(),
            Inline::Emph(ils)
            | Inline::Strong(ils)
            | Inline::Underline(ils)
            | Inline::SmallCaps(ils)
            | Inline::Strikeout(ils)
            | Inline::Subscript(ils)
            | Inline::Superscript(ils) => sole_text(ils)?,
            Inline::Cite(b) => sole_text(&b.1)?,
            _ => return None,
        };
        if found.replace(text).is_some() {
            return None;
        }
    }
    found
}

/// Returns `true` when `url` is a URI with a known scheme. The host is a
/// name, never an IP literal.
fn is_uri(url: &str) -> bool {
    let Some((scheme, rest)) = url.split_once(':') else {
        return false;
    };
    let (rest, fragment) = rest.split_once('#').unwrap_or((rest, ""));
    let (rest, query) = rest.split_once('?').unwrap_or((rest, ""));
    let path = match rest.strip_prefix("//") {
        Some(rest) => {
            let (authority, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
            let (user, host) = authority.split_once('@').unwrap_or(("", authority));
            let (host, port) = host.split_once(':').unwrap_or((host, ""));
            if !uri_text(user, ":")
                || !uri_text(host, "")
                || !port.bytes().all(|b| b.is_ascii_digit())
            {
                return false;
            }
            path
        }
        None => rest,
    };
    weavon_core::shared::is_uri_scheme(scheme)
        && uri_text(path, ":@/")
        && uri_text(query, ":@/?")
        && uri_text(fragment, ":@/?")
}

/// Returns `true` when `text` has only unreserved characters, percent codes,
/// the sub-delimiters of RFC 3986, and the characters of `extra`.
fn uri_text(text: &str, extra: &str) -> bool {
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        let valid = if c == '%' {
            chars.next().is_some_and(|h| h.is_ascii_hexdigit())
                && chars.next().is_some_and(|h| h.is_ascii_hexdigit())
        } else {
            c.is_ascii_alphanumeric()
                || !c.is_ascii()
                || "-._~!$&'()*+,;=".contains(c)
                || extra.contains(c)
        };
        if !valid {
            return false;
        }
    }
    true
}
