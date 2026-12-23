//! Pure-Rust OOXML DOCX structural diff engine with bounded ZIP extraction.

use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use zip::ZipArchive;

use crate::contracts::{
    DiffReport, DocxSectionDelta, DocxStructuralDiff, DocxTableCellDelta, SCHEMA_VERSION,
};
use crate::digest::digest_bytes;
use crate::error::{CoreError, CoreResult};
use crate::radar::{self, TextChangeContext};

/// Safety limits enforced while reading untrusted DOCX ZIP archives.
#[derive(Debug, Clone, Copy)]
pub struct DocxLimits {
    pub max_archive_bytes: usize,
    pub max_entries: usize,
    pub max_entry_uncompressed_bytes: u64,
    pub max_total_uncompressed_bytes: u64,
    pub max_table_nesting: usize,
}

impl Default for DocxLimits {
    fn default() -> Self {
        Self {
            max_archive_bytes: 50 * 1024 * 1024,
            max_entries: 512,
            max_entry_uncompressed_bytes: 16 * 1024 * 1024,
            max_total_uncompressed_bytes: 32 * 1024 * 1024,
            max_table_nesting: 32,
        }
    }
}

#[derive(Debug, Clone, Default)]
struct ParsedTable {
    index: u32,
    rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Default)]
struct ParsedSection {
    heading: String,
    index: u32,
    paragraphs: Vec<String>,
    tables: Vec<ParsedTable>,
}

#[derive(Debug, Clone, Default)]
struct ParsedDocx {
    author: Option<String>,
    unresolved_tracked_changes: u32,
    header_footer_parts: BTreeMap<String, String>,
    sections: Vec<ParsedSection>,
}

struct TableFrame {
    table_slot: usize,
    row_index: usize,
    col_index: usize,
    in_cell: bool,
    cell_paragraphs: Vec<String>,
}

fn local_name(raw: &[u8]) -> &[u8] {
    raw.rsplit(|&b| b == b':').next().unwrap_or(raw)
}

fn attr_value_local(e: &BytesStart<'_>, target: &[u8]) -> Option<String> {
    for attr in e.attributes().flatten() {
        if local_name(attr.key.as_ref()) == target {
            if let Ok(val) = attr.unescape_value() {
                return Some(val.into_owned());
            }
        }
    }
    None
}

fn read_entry_bounded(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    name: &str,
    limits: DocxLimits,
    total_read: &mut u64,
) -> CoreResult<String> {
    let entry = archive
        .by_name(name)
        .map_err(|e| CoreError::InvalidZip(format!("failed to read entry {name}: {e}")))?;

    let mut buf = Vec::new();
    let max_entry = limits.max_entry_uncompressed_bytes;
    let mut reader = entry.take(max_entry.saturating_add(1));
    reader
        .read_to_end(&mut buf)
        .map_err(|e| CoreError::InvalidZip(format!("failed to decompress entry {name}: {e}")))?;

    let n = buf.len() as u64;
    if n > max_entry {
        return Err(CoreError::ArchiveLimitExceeded {
            detail: format!("entry {name} exceeds {max_entry} uncompressed bytes"),
        });
    }

    *total_read = total_read.saturating_add(n);
    if *total_read > limits.max_total_uncompressed_bytes {
        return Err(CoreError::ArchiveLimitExceeded {
            detail: format!(
                "archive total exceeds {} uncompressed bytes",
                limits.max_total_uncompressed_bytes
            ),
        });
    }

    String::from_utf8(buf).map_err(|e| CoreError::MalformedXml {
        entry: name.to_string(),
        detail: format!("invalid UTF-8: {e}"),
    })
}

fn normalize_text(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parse_core_author(xml: &str, entry_name: &str) -> CoreResult<Option<String>> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().check_end_names = true;

    let mut stack: Vec<Vec<u8>> = Vec::new();
    let mut last_modified_by = None::<String>;
    let mut creator = None::<String>;
    let mut current_field: Option<&'static str> = None;
    let mut current_text = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let local = local_name(e.name().as_ref()).to_vec();
                match local.as_slice() {
                    b"lastModifiedBy" => {
                        current_field = Some("lastModifiedBy");
                        current_text.clear();
                    }
                    b"creator" => {
                        current_field = Some("creator");
                        current_text.clear();
                    }
                    _ => {}
                }
                stack.push(local);
            }
            Ok(Event::Text(e)) => {
                if current_field.is_some() {
                    let text = e.unescape().map_err(|err| CoreError::MalformedXml {
                        entry: entry_name.to_string(),
                        detail: err.to_string(),
                    })?;
                    current_text.push_str(&text);
                }
            }
            Ok(Event::End(e)) => {
                let local = local_name(e.name().as_ref()).to_vec();
                if let Some(open) = stack.pop() {
                    if open != local {
                        return Err(CoreError::MalformedXml {
                            entry: entry_name.to_string(),
                            detail: "mismatched closing tag".to_string(),
                        });
                    }
                }
                if let Some(field) = current_field {
                    let matches = (field == "lastModifiedBy" && local == b"lastModifiedBy")
                        || (field == "creator" && local == b"creator");
                    if matches {
                        let trimmed = current_text.trim();
                        if !trimmed.is_empty() {
                            if field == "lastModifiedBy" {
                                last_modified_by = Some(trimmed.to_string());
                            } else {
                                creator = Some(trimmed.to_string());
                            }
                        }
                        current_field = None;
                        current_text.clear();
                    }
                }
            }
            Ok(Event::Empty(_)) => {}
            Ok(Event::Eof) => break,
            Err(err) => {
                return Err(CoreError::MalformedXml {
                    entry: entry_name.to_string(),
                    detail: err.to_string(),
                });
            }
            _ => {}
        }
    }

    if !stack.is_empty() {
        return Err(CoreError::MalformedXml {
            entry: entry_name.to_string(),
            detail: "unclosed XML element".to_string(),
        });
    }

    Ok(last_modified_by.or(creator))
}

fn parse_flat_text(xml: &str, entry_name: &str) -> CoreResult<String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().check_end_names = true;

    let mut stack: Vec<Vec<u8>> = Vec::new();
    let mut in_text = false;
    let mut in_del = 0usize;
    let mut out = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let local = local_name(e.name().as_ref()).to_vec();
                match local.as_slice() {
                    b"del" => in_del += 1,
                    b"t" if in_del == 0 => in_text = true,
                    _ => {}
                }
                stack.push(local);
            }
            Ok(Event::Text(e)) => {
                if in_text && in_del == 0 {
                    let text = e.unescape().map_err(|err| CoreError::MalformedXml {
                        entry: entry_name.to_string(),
                        detail: err.to_string(),
                    })?;
                    out.push_str(&text);
                }
            }
            Ok(Event::End(e)) => {
                let local = local_name(e.name().as_ref()).to_vec();
                if let Some(open) = stack.pop() {
                    if open != local {
                        return Err(CoreError::MalformedXml {
                            entry: entry_name.to_string(),
                            detail: "mismatched closing tag".to_string(),
                        });
                    }
                }
                match local.as_slice() {
                    b"del" => in_del = in_del.saturating_sub(1),
                    b"t" => in_text = false,
                    b"p" => out.push(' '),
                    _ => {}
                }
            }
            Ok(Event::Empty(_)) => {}
            Ok(Event::Eof) => break,
            Err(err) => {
                return Err(CoreError::MalformedXml {
                    entry: entry_name.to_string(),
                    detail: err.to_string(),
                });
            }
            _ => {}
        }
    }

    if !stack.is_empty() {
        return Err(CoreError::MalformedXml {
            entry: entry_name.to_string(),
            detail: "unclosed XML element".to_string(),
        });
    }

    Ok(normalize_text(&out))
}

fn ensure_current_section(sections: &mut Vec<ParsedSection>) -> &mut ParsedSection {
    if sections.is_empty() {
        sections.push(ParsedSection {
            heading: "Document".to_string(),
            index: 0,
            paragraphs: Vec::new(),
            tables: Vec::new(),
        });
    }
    sections.last_mut().expect("section exists")
}

fn is_heading_style(val: &str) -> bool {
    let lower = val.to_ascii_lowercase();
    lower.starts_with("heading") || lower == "title"
}

fn parse_document_xml(
    xml: &str,
    entry_name: &str,
    limits: DocxLimits,
) -> CoreResult<(Vec<ParsedSection>, u32)> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().check_end_names = true;

    let mut stack: Vec<Vec<u8>> = Vec::new();
    let mut sections: Vec<ParsedSection> = Vec::new();
    let mut tracked_changes: u32 = 0;

    let mut table_stack: Vec<TableFrame> = Vec::new();
    let mut del_depth: usize = 0;
    let mut in_text = false;
    let mut current_para_text = String::new();
    let mut current_para_is_heading = false;
    let mut in_paragraph = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let local = local_name(e.name().as_ref()).to_vec();
                match local.as_slice() {
                    b"del" => {
                        del_depth += 1;
                        tracked_changes = tracked_changes.saturating_add(1);
                    }
                    b"ins" => {
                        tracked_changes = tracked_changes.saturating_add(1);
                    }
                    b"t" if del_depth == 0 => {
                        in_text = true;
                    }
                    b"p" => {
                        in_paragraph = true;
                        current_para_text.clear();
                        current_para_is_heading = false;
                    }
                    b"pStyle" if in_paragraph && table_stack.is_empty() => {
                        if let Some(val) = attr_value_local(&e, b"val") {
                            if is_heading_style(&val) {
                                current_para_is_heading = true;
                            }
                        }
                    }
                    b"tbl" => {
                        if table_stack.len() >= limits.max_table_nesting {
                            return Err(CoreError::ArchiveLimitExceeded {
                                detail: format!(
                                    "table nesting exceeds limit {}",
                                    limits.max_table_nesting
                                ),
                            });
                        }
                        let section = ensure_current_section(&mut sections);
                        let slot = section.tables.len();
                        section.tables.push(ParsedTable {
                            index: slot as u32,
                            rows: Vec::new(),
                        });
                        table_stack.push(TableFrame {
                            table_slot: slot,
                            row_index: 0,
                            col_index: 0,
                            in_cell: false,
                            cell_paragraphs: Vec::new(),
                        });
                    }
                    b"tr" => {
                        if let Some(frame) = table_stack.last_mut() {
                            let section = ensure_current_section(&mut sections);
                            let row_idx = section.tables[frame.table_slot].rows.len();
                            section.tables[frame.table_slot].rows.push(Vec::new());
                            frame.row_index = row_idx;
                            frame.col_index = 0;
                        }
                    }
                    b"tc" => {
                        if let Some(frame) = table_stack.last_mut() {
                            frame.in_cell = true;
                            frame.cell_paragraphs.clear();
                        }
                    }
                    _ => {}
                }
                stack.push(local);
            }
            Ok(Event::Empty(e)) => {
                let qname = e.name();
                let local = local_name(qname.as_ref());
                match local {
                    b"pStyle" if in_paragraph && table_stack.is_empty() => {
                        if let Some(val) = attr_value_local(&e, b"val") {
                            if is_heading_style(&val) {
                                current_para_is_heading = true;
                            }
                        }
                    }
                    b"del" | b"ins" => {
                        tracked_changes = tracked_changes.saturating_add(1);
                    }
                    b"tab" if in_paragraph && del_depth == 0 => {
                        current_para_text.push(' ');
                    }
                    b"br" if in_paragraph && del_depth == 0 => {
                        current_para_text.push(' ');
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(e)) => {
                if in_text && del_depth == 0 {
                    let text = e.unescape().map_err(|err| CoreError::MalformedXml {
                        entry: entry_name.to_string(),
                        detail: err.to_string(),
                    })?;
                    current_para_text.push_str(&text);
                }
            }
            Ok(Event::End(e)) => {
                let local = local_name(e.name().as_ref()).to_vec();
                if let Some(open) = stack.pop() {
                    if open != local {
                        return Err(CoreError::MalformedXml {
                            entry: entry_name.to_string(),
                            detail: "mismatched closing tag".to_string(),
                        });
                    }
                }
                match local.as_slice() {
                    b"del" => del_depth = del_depth.saturating_sub(1),
                    b"t" => in_text = false,
                    b"p" => {
                        let norm = normalize_text(&current_para_text);
                        if !norm.is_empty() {
                            if let Some(frame) = table_stack.last_mut() {
                                if frame.in_cell {
                                    frame.cell_paragraphs.push(norm);
                                }
                            } else if current_para_is_heading {
                                let idx = sections.len() as u32;
                                sections.push(ParsedSection {
                                    heading: norm,
                                    index: idx,
                                    paragraphs: Vec::new(),
                                    tables: Vec::new(),
                                });
                            } else {
                                ensure_current_section(&mut sections).paragraphs.push(norm);
                            }
                        }
                        in_paragraph = false;
                        current_para_text.clear();
                        current_para_is_heading = false;
                    }
                    b"tc" => {
                        if let Some(frame) = table_stack.last_mut() {
                            let cell_text = frame.cell_paragraphs.join("\n");
                            let section = ensure_current_section(&mut sections);
                            let row = &mut section.tables[frame.table_slot].rows[frame.row_index];
                            row.push(cell_text);
                            frame.col_index += 1;
                            frame.in_cell = false;
                            frame.cell_paragraphs.clear();
                        }
                    }
                    b"tbl" => {
                        table_stack.pop();
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => {
                return Err(CoreError::MalformedXml {
                    entry: entry_name.to_string(),
                    detail: err.to_string(),
                });
            }
            _ => {}
        }
    }

    if !stack.is_empty() {
        return Err(CoreError::MalformedXml {
            entry: entry_name.to_string(),
            detail: "unclosed XML element".to_string(),
        });
    }

    Ok((sections, tracked_changes))
}

fn parse_docx(bytes: &[u8], limits: DocxLimits) -> CoreResult<ParsedDocx> {
    if bytes.len() > limits.max_archive_bytes {
        return Err(CoreError::ArchiveLimitExceeded {
            detail: format!(
                "archive byte size {} exceeds {}",
                bytes.len(),
                limits.max_archive_bytes
            ),
        });
    }

    let cursor = Cursor::new(bytes);
    let mut archive = ZipArchive::new(cursor).map_err(|e| CoreError::InvalidZip(e.to_string()))?;

    if archive.len() > limits.max_entries {
        return Err(CoreError::ArchiveLimitExceeded {
            detail: format!(
                "archive entry count {} exceeds {}",
                archive.len(),
                limits.max_entries
            ),
        });
    }

    let mut names = Vec::with_capacity(archive.len());
    for i in 0..archive.len() {
        let entry = archive
            .by_index(i)
            .map_err(|e| CoreError::InvalidZip(e.to_string()))?;
        names.push(entry.name().to_string());
    }

    if !names.iter().any(|n| n == "word/document.xml") {
        return Err(CoreError::MissingEntry("word/document.xml"));
    }

    let mut total_read = 0u64;
    let doc_xml = read_entry_bounded(&mut archive, "word/document.xml", limits, &mut total_read)?;
    let (sections, unresolved_tracked_changes) =
        parse_document_xml(&doc_xml, "word/document.xml", limits)?;

    let author = if names.iter().any(|n| n == "docProps/core.xml") {
        let core_xml =
            read_entry_bounded(&mut archive, "docProps/core.xml", limits, &mut total_read)?;
        parse_core_author(&core_xml, "docProps/core.xml")?
    } else {
        None
    };

    let mut header_footer_names: Vec<String> = names
        .into_iter()
        .filter(|n| {
            n.starts_with("word/header") && n.ends_with(".xml")
                || n.starts_with("word/footer") && n.ends_with(".xml")
        })
        .collect();
    header_footer_names.sort();

    let mut header_footer_parts = BTreeMap::new();
    for hf_name in header_footer_names {
        let xml = read_entry_bounded(&mut archive, &hf_name, limits, &mut total_read)?;
        let text = parse_flat_text(&xml, &hf_name)?;
        header_footer_parts.insert(hf_name, text);
    }

    Ok(ParsedDocx {
        author,
        unresolved_tracked_changes,
        header_footer_parts,
        sections,
    })
}

fn diff_tables(tables_a: &[ParsedTable], tables_b: &[ParsedTable]) -> Vec<DocxTableCellDelta> {
    let mut deltas = Vec::new();
    let max_tables = tables_a.len().max(tables_b.len());

    for t_idx in 0..max_tables {
        let ta = tables_a.get(t_idx);
        let tb = tables_b.get(t_idx);
        let table_index = ta.or(tb).map(|t| t.index).unwrap_or(t_idx as u32);
        let rows_a = ta.map(|t| t.rows.as_slice()).unwrap_or(&[]);
        let rows_b = tb.map(|t| t.rows.as_slice()).unwrap_or(&[]);
        let max_rows = rows_a.len().max(rows_b.len());

        for r_idx in 0..max_rows {
            let cols_a = rows_a.get(r_idx).map(Vec::as_slice).unwrap_or(&[]);
            let cols_b = rows_b.get(r_idx).map(Vec::as_slice).unwrap_or(&[]);
            let max_cols = cols_a.len().max(cols_b.len());

            for c_idx in 0..max_cols {
                let before = cols_a.get(c_idx).map(String::as_str).unwrap_or("");
                let after = cols_b.get(c_idx).map(String::as_str).unwrap_or("");
                if before != after {
                    deltas.push(DocxTableCellDelta {
                        table_index,
                        row: r_idx as u32,
                        col: c_idx as u32,
                        before: before.to_string(),
                        after: after.to_string(),
                    });
                }
            }
        }
    }

    deltas
}

/// Compares two DOCX OOXML packages using [`DocxLimits::default`].
pub fn compare_docx(
    name_a: &str,
    bytes_a: &[u8],
    name_b: &str,
    bytes_b: &[u8],
) -> CoreResult<DiffReport> {
    compare_docx_with_limits(name_a, bytes_a, name_b, bytes_b, DocxLimits::default())
}

/// Compares two DOCX OOXML packages directly in Rust without LibreOffice.
///
/// Enforces archive, entry, cumulative decompression, and table-nesting limits
/// before parsing `word/document.xml`, headers/footers, and author metadata.
pub fn compare_docx_with_limits(
    name_a: &str,
    bytes_a: &[u8],
    name_b: &str,
    bytes_b: &[u8],
    limits: DocxLimits,
) -> CoreResult<DiffReport> {
    let doc_a = parse_docx(bytes_a, limits)?;
    let doc_b = parse_docx(bytes_b, limits)?;

    let header_footer_identical = doc_a.header_footer_parts == doc_b.header_footer_parts;
    let unresolved_tracked_changes = doc_a
        .unresolved_tracked_changes
        .saturating_add(doc_b.unresolved_tracked_changes);

    let max_sections = doc_a.sections.len().max(doc_b.sections.len());
    let mut section_deltas = Vec::new();
    let mut change_contexts = Vec::new();

    for i in 0..max_sections {
        let sa = doc_a.sections.get(i);
        let sb = doc_b.sections.get(i);
        let heading = sb
            .or(sa)
            .map(|s| s.heading.clone())
            .unwrap_or_else(|| format!("Section {}", i + 1));
        let index = sb.or(sa).map(|s| s.index).unwrap_or(i as u32);
        let before = sa.map(|s| s.paragraphs.join("\n")).unwrap_or_default();
        let after = sb.map(|s| s.paragraphs.join("\n")).unwrap_or_default();
        let tables_a = sa.map(|s| s.tables.as_slice()).unwrap_or(&[]);
        let tables_b = sb.map(|s| s.tables.as_slice()).unwrap_or(&[]);
        let table_deltas = diff_tables(tables_a, tables_b);

        if before == after && table_deltas.is_empty() {
            continue;
        }

        if before != after {
            change_contexts.push(TextChangeContext {
                page: 1,
                section: Some(heading.clone()),
                before: before.clone(),
                after: after.clone(),
                box_a: None,
                box_b: None,
            });
        }

        for cell in &table_deltas {
            change_contexts.push(TextChangeContext {
                page: 1,
                section: Some(heading.clone()),
                before: cell.before.clone(),
                after: cell.after.clone(),
                box_a: None,
                box_b: None,
            });
        }

        section_deltas.push(DocxSectionDelta {
            heading,
            index,
            before,
            after,
            table_deltas,
        });
    }

    let findings = radar::analyze_changes(&change_contexts);
    let pages_a = doc_a.sections.len().max(1) as u32;
    let pages_b = doc_b.sections.len().max(1) as u32;

    Ok(DiffReport {
        schema_version: SCHEMA_VERSION,
        file_a: digest_bytes(name_a, bytes_a, pages_a),
        file_b: digest_bytes(name_b, bytes_b, pages_b),
        pages: Vec::new(),
        findings,
        docx: Some(DocxStructuralDiff {
            author_a: doc_a.author,
            author_b: doc_b.author,
            unresolved_tracked_changes,
            sections: section_deltas,
            header_footer_identical,
        }),
    })
}
