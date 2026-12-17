use std::collections::BTreeMap;

use weavon_archive::xml::{XmlElement, XmlNode};
use weavon_ast::{Attr, Block, Meta, MetaValue};
use weavon_plugin_kit::doc::{DocumentWriter, meta_text, table, text_cell, words};
use weavon_plugin_kit::markup::{Dialect, Role, Walker, html_role};
use weavon_plugin_kit::xml::{attr, local};
use weavon_plugin_sdk::{Failure, Output};

pub(crate) const INSTANCE: &str = "http://www.xbrl.org/2003/instance";
pub(crate) const INLINE: [&str; 2] = [
    "http://www.xbrl.org/2013/inlineXBRL",
    "http://www.xbrl.org/2008/inlineXBRL",
];
const LINKBASE: &str = "http://www.xbrl.org/2003/linkbase";
const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";
const INLINE_FACTS: [&str; 3] = ["nonFraction", "nonNumeric", "fraction"];
pub(crate) const MAX_CELL_BYTES: usize = 1 << 10;
const MAX_TABLE_ROWS: usize = 1_000;
const MAX_TABLE_WORDS: usize = 1 << 14;
const MAX_SCALE: i64 = 64;

fn is_inline(element: &XmlElement) -> bool {
    element
        .name
        .ns
        .as_deref()
        .is_some_and(|ns| INLINE.contains(&ns))
}

fn is_in(element: &XmlElement, namespace: &str) -> bool {
    element.name.ns.as_deref() == Some(namespace)
}

struct InlineXbrl;

impl Dialect for InlineXbrl {
    fn role(&self, element: &XmlElement) -> Role {
        if !is_inline(element) {
            return html_role(&element.name.local);
        }
        match element.name.local.as_str() {
            "nonFraction" | "fraction" => Role::Span("fact"),
            "header" | "hidden" | "references" | "resources" | "relationship" => Role::Skip,
            _ => Role::Transparent,
        }
    }
}

/// The text of a table cell. Each run of white space is one space, the text
/// of Inline XBRL `exclude` elements is not in it, and an ellipsis ends a
/// text longer than [`MAX_CELL_BYTES`].
#[derive(Default)]
struct Brief {
    text: String,
    space: bool,
    full: bool,
}

impl Brief {
    fn push_str(&mut self, text: &str) {
        for c in text.chars() {
            if self.full {
                return;
            }
            if c.is_whitespace() {
                self.space = !self.text.is_empty();
            } else if self.text.len() >= MAX_CELL_BYTES {
                self.text.push('\u{2026}');
                self.full = true;
            } else {
                if std::mem::take(&mut self.space) {
                    self.text.push(' ');
                }
                self.text.push(c);
            }
        }
    }

    fn push_nodes(&mut self, nodes: &[XmlNode]) {
        for node in nodes {
            match node {
                XmlNode::Text(text) => self.push_str(text),
                XmlNode::Element(element)
                    if is_inline(element) && element.name.local == "exclude" => {}
                XmlNode::Element(element) => self.push_nodes(&element.children),
            }
        }
    }
}

fn brief(element: &XmlElement) -> String {
    let mut brief = Brief::default();
    brief.push_nodes(&element.children);
    brief.text
}

fn brief_str(text: &str) -> String {
    let mut brief = Brief::default();
    brief.push_str(text);
    brief.text
}

fn child_text(element: &XmlElement, local: &str) -> String {
    element.child_local(local).map(brief).unwrap_or_default()
}

fn period(context: &XmlElement) -> String {
    let Some(period) = context.child_local("period") else {
        return String::new();
    };
    if period.child_local("instant").is_some() {
        return child_text(period, "instant");
    }
    if period.child_local("forever").is_some() {
        return "forever".to_owned();
    }
    let start = child_text(period, "startDate");
    let end = child_text(period, "endDate");
    format!("{start}/{end}")
}

/// The dimensions of a context, with each member of its segment and its
/// scenario as `dimension=member`.
fn dimensions(context: &XmlElement) -> String {
    let entity = context.child_local("entity");
    let holders = [
        entity.and_then(|entity| entity.child_local("segment")),
        context.child_local("scenario"),
    ];
    let mut brief = Brief::default();
    for member in holders.into_iter().flatten().flat_map(XmlElement::elements) {
        if !brief.text.is_empty() {
            brief.push_str("; ");
        }
        brief.push_str(attr(member, "dimension").unwrap_or(member.name.local.as_str()));
        brief.push_str("=");
        brief.push_nodes(&member.children);
    }
    brief.text
}

fn context_row(context: &XmlElement) -> [String; 4] {
    let entity = context
        .child_local("entity")
        .map(|entity| child_text(entity, "identifier"))
        .unwrap_or_default();
    let id = brief_str(attr(context, "id").unwrap_or_default());
    [id, entity, period(context), dimensions(context)]
}

fn context_title(context: &XmlElement) -> String {
    let [id, _, period, dimensions] = context_row(context);
    if dimensions.is_empty() {
        format!("{id}: {period}")
    } else {
        format!("{id}: {period}, {dimensions}")
    }
}

fn measures(holder: &XmlElement) -> String {
    let mut brief = Brief::default();
    for measure in holder.children_local("measure") {
        brief.push_str(" ");
        brief.push_nodes(&measure.children);
    }
    brief.text
}

fn unit_row(unit: &XmlElement) -> [String; 2] {
    let measure = match unit.child_local("divide") {
        Some(divide) => {
            let part = |local: &str| divide.child_local(local).map(measures).unwrap_or_default();
            format!("{} / {}", part("unitNumerator"), part("unitDenominator"))
        }
        None => measures(unit),
    };
    [brief_str(attr(unit, "id").unwrap_or_default()), measure]
}

/// The value of an Inline XBRL `nonFraction` fact. The value is its text
/// after the transformation of `format`, the power of ten of `scale`, and
/// the sign.
/// `None` for a format that the plugin does not know.
fn number(
    shown: &str,
    format: Option<&str>,
    scale: Option<&str>,
    negative: bool,
) -> Option<String> {
    let format = format.map(|format| format.rsplit_once(':').map_or(format, |(_, local)| local));
    let digits: String = match format {
        None => shown.to_owned(),
        Some("num-dot-decimal" | "numdotdecimal" | "numcommadot" | "numspacedot") => shown
            .chars()
            .filter(|c| c.is_ascii_digit() || *c == '.')
            .collect(),
        Some(
            "num-comma-decimal" | "numcommadecimal" | "numdotcomma" | "numspacecomma" | "numcomma",
        ) => shown
            .chars()
            .filter_map(|c| match c {
                '0'..='9' => Some(c),
                ',' => Some('.'),
                _ => None,
            })
            .collect(),
        Some("fixed-zero" | "zerodash") => "0".to_owned(),
        Some(_) => return None,
    };
    let scale = match scale {
        Some(scale) => scale.trim().parse::<i64>().ok()?,
        None => 0,
    };
    let value = shift(&digits, scale)?;
    Some(if negative && value != "0" {
        format!("-{value}")
    } else {
        value
    })
}

/// Moves the decimal point of the decimal number `digits` `scale` places
/// to the right. `None` when `digits` is not a decimal number or `scale`
/// is larger than [`MAX_SCALE`].
fn shift(digits: &str, scale: i64) -> Option<String> {
    if !(-MAX_SCALE..=MAX_SCALE).contains(&scale) {
        return None;
    }
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let all = [whole, fraction].concat();
    if all.is_empty() || !all.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let point = i64::try_from(whole.len()).ok()? + scale;
    let width = usize::try_from(point.unsigned_abs()).ok()?;
    let (whole, fraction) = if point <= 0 {
        ("0".to_owned(), "0".repeat(width) + &all)
    } else if width >= all.len() {
        (all.clone() + &"0".repeat(width - all.len()), String::new())
    } else {
        let (left, right) = all.split_at(width);
        (left.to_owned(), right.to_owned())
    };
    let whole = whole.trim_start_matches('0');
    let whole = if whole.is_empty() { "0" } else { whole };
    let fraction = fraction.trim_end_matches('0');
    Some(if fraction.is_empty() {
        whole.to_owned()
    } else {
        format!("{whole}.{fraction}")
    })
}

fn inline_value(fact: &XmlElement) -> String {
    match fact.name.local.as_str() {
        "nonFraction" => {
            let shown = brief(fact);
            let negative = attr(fact, "sign") == Some("-");
            number(&shown, attr(fact, "format"), attr(fact, "scale"), negative).unwrap_or(shown)
        }
        "fraction" => {
            let numerator = child_text(fact, "numerator");
            let denominator = child_text(fact, "denominator");
            format!("{numerator}/{denominator}")
        }
        _ => brief(fact),
    }
}

fn concept(fact: &XmlElement) -> String {
    let mut brief = Brief::default();
    if is_inline(fact) {
        brief.push_str(attr(fact, "name").unwrap_or_default());
        return brief.text;
    }
    if let Some(prefix) = &fact.name.prefix {
        brief.push_str(prefix);
        brief.push_str(":");
    }
    brief.push_str(&fact.name.local);
    brief.text
}

/// The local part of the concept name of `fact`.
fn concept_local(fact: &XmlElement) -> &str {
    if is_inline(fact) {
        return local(attr(fact, "name").unwrap_or_default());
    }
    &fact.name.local
}

fn fact_row(fact: &XmlElement) -> [String; 4] {
    let value = if fact.attr(XSI, "nil") == Some("true") {
        "nil".to_owned()
    } else if is_inline(fact) {
        inline_value(fact)
    } else {
        brief(fact)
    };
    [
        concept(fact),
        value,
        brief_str(attr(fact, "unitRef").unwrap_or_default()),
        brief_str(attr(fact, "decimals").unwrap_or_default()),
    ]
}

/// Writes one table for each [`MAX_TABLE_ROWS`] rows or
/// [`MAX_TABLE_WORDS`] words, each with the header row `head`.
fn write_rows<const N: usize>(
    doc: &mut DocumentWriter<'_>,
    head: [&str; N],
    rows: impl Iterator<Item = [String; N]>,
) -> Result<(), Failure> {
    let head: Vec<Vec<Block>> = head.into_iter().map(text_cell).collect();
    let mut chunk = Vec::new();
    let mut count = 0;
    for row in rows {
        count += row
            .iter()
            .map(|text| text.split_whitespace().count())
            .sum::<usize>();
        chunk.push(row.iter().map(|text| text_cell(text)).collect());
        if chunk.len() == MAX_TABLE_ROWS || count > MAX_TABLE_WORDS {
            doc.block(&table(head.clone(), std::mem::take(&mut chunk)))?;
            count = 0;
        }
    }
    if !chunk.is_empty() {
        doc.block(&table(head, chunk))?;
    }
    Ok(())
}

fn header(doc: &mut DocumentWriter<'_>, level: i64, text: &str) -> Result<(), Failure> {
    doc.block(&Block::header(level, Attr::default(), words(text)))
}

/// The contexts, the units, and the facts of one XBRL report, in document
/// order.
#[derive(Default)]
struct Report<'e> {
    contexts: Vec<&'e XmlElement>,
    units: Vec<&'e XmlElement>,
    facts: Vec<&'e XmlElement>,
}

impl<'e> Report<'e> {
    /// Adds the facts of an instance. A fact is each element with a context
    /// outside the instance and linkbase namespaces, also in a tuple.
    fn instance_facts(&mut self, element: &'e XmlElement) {
        for child in element.elements() {
            if is_in(child, INSTANCE) || is_in(child, LINKBASE) {
                continue;
            }
            if attr(child, "contextRef").is_some() {
                self.facts.push(child);
            } else {
                self.instance_facts(child);
            }
        }
    }

    /// Adds the facts, the contexts, and the units of an Inline XBRL
    /// document.
    fn inline_parts(&mut self, element: &'e XmlElement) {
        for child in element.elements() {
            if is_inline(child) {
                let local = child.name.local.as_str();
                if INLINE_FACTS.contains(&local) {
                    self.facts.push(child);
                } else if local == "resources" {
                    self.contexts.extend(child.children_local("context"));
                    self.units.extend(child.children_local("unit"));
                }
            }
            self.inline_parts(child);
        }
    }

    fn meta(&self, meta: &mut Meta) {
        for &fact in &self.facts {
            match concept_local(fact) {
                "EntityRegistrantName" if meta.get("title").is_none() => {
                    if let Some(title) = meta_text(&brief(fact)) {
                        meta.insert("title", title);
                    }
                }
                "DocumentPeriodEndDate" if meta.get("date").is_none() => {
                    meta.insert("date", MetaValue::MetaString(brief(fact).into()));
                }
                _ => {}
            }
        }
    }

    fn write(self, doc: &mut DocumentWriter<'_>) -> Result<(), Failure> {
        header(doc, 1, "Contexts")?;
        let contexts = self.contexts.iter().map(|context| context_row(context));
        write_rows(doc, ["Context", "Entity", "Period", "Dimensions"], contexts)?;
        header(doc, 1, "Units")?;
        let units = self.units.iter().map(|unit| unit_row(unit));
        write_rows(doc, ["Unit", "Measure"], units)?;
        header(doc, 1, "Facts")?;
        let index: BTreeMap<&str, usize> = self
            .contexts
            .iter()
            .enumerate()
            .filter_map(|(at, context)| Some((attr(context, "id")?, at)))
            .collect();
        let mut facts: Vec<(usize, &XmlElement)> = self
            .facts
            .into_iter()
            .map(|fact| {
                let context = attr(fact, "contextRef").unwrap_or_default();
                (index.get(context).copied().unwrap_or(usize::MAX), fact)
            })
            .collect();
        facts.sort_by_key(|&(context, _)| context);
        for group in facts.chunk_by(|a, b| a.0 == b.0) {
            let Some(&(context, first)) = group.first() else {
                continue;
            };
            let title = match self.contexts.get(context) {
                Some(context) => context_title(context),
                None => brief_str(attr(first, "contextRef").unwrap_or_default()),
            };
            header(doc, 2, &title)?;
            let rows = group.iter().map(|&(_, fact)| fact_row(fact));
            write_rows(doc, ["Concept", "Value", "Unit", "Decimals"], rows)?;
        }
        Ok(())
    }
}

pub(crate) fn write_instance(root: &XmlElement, output: &mut Output) -> Result<(), Failure> {
    let mut report = Report {
        contexts: root.children_local("context").collect(),
        units: root.children_local("unit").collect(),
        facts: Vec::new(),
    };
    report.instance_facts(root);
    let mut meta = Meta::default();
    report.meta(&mut meta);
    let mut doc = DocumentWriter::start(output, &meta)?;
    report.write(&mut doc)?;
    doc.finish()
}

pub(crate) fn write_inline(root: &XmlElement, output: &mut Output) -> Result<(), Failure> {
    let mut report = Report::default();
    report.inline_parts(root);
    let mut meta = Meta::default();
    let title = root
        .child_local("head")
        .and_then(|head| head.child_local("title"))
        .and_then(|title| meta_text(&brief(title)));
    if let Some(title) = title {
        meta.insert("title", title);
    }
    report.meta(&mut meta);
    let mut doc = DocumentWriter::start(output, &meta)?;
    if let Some(body) = root.child_local("body") {
        Walker::new(&InlineXbrl).write(&body.children, 1, &mut doc)?;
    }
    report.write(&mut doc)?;
    doc.finish()
}

#[cfg(test)]
mod tests {
    use super::{number, shift};

    #[test]
    fn scale_moves_the_decimal_point() {
        assert_eq!(shift("1234.5", 6).as_deref(), Some("1234500000"));
        assert_eq!(shift("12.5", -2).as_deref(), Some("0.125"));
        assert_eq!(shift("0.50", 0).as_deref(), Some("0.5"));
        assert_eq!(shift("1", 65), None);
        assert_eq!(shift("1.2.3", 0), None);
    }

    #[test]
    fn formats_give_xbrl_numbers() {
        let dot = Some("ixt:num-dot-decimal");
        assert_eq!(
            number("1,234.5", dot, Some("3"), true).as_deref(),
            Some("-1234500")
        );
        let comma = Some("ixt:numcommadecimal");
        assert_eq!(
            number("1.234,5", comma, None, false).as_deref(),
            Some("1234.5")
        );
        let zero = Some("ixt:fixed-zero");
        assert_eq!(number("-", zero, Some("6"), true).as_deref(), Some("0"));
        assert_eq!(number("ten", Some("ixt-sec:numwordsen"), None, false), None);
    }
}
