//! Read only worksheet data. The Office plain-text renderer also includes
//! charts, comments and hidden rows and columns.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Cursor;
use std::time::Instant;

use anyhow::{Context, Result, bail, ensure};
use office_oxide::core::opc::OpcReader;
use office_oxide::core::relationships::{TargetMode, rel_types};
use office_oxide::xlsx::cell::{CellRef, MAX_COL};
use office_oxide::xlsx::shared_strings::SharedStringTable;
use office_oxide::xlsx::workbook::{SheetState, WorkbookInfo};
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::extraction::{
    DocumentContent, ExtractionPart, ExtractionPipelineStepKind,
    FileExtractionError, PartKind, pipeline,
};

const WORKBOOK: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml";
const WORKSHEET: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml";
const CHARTSHEET: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.chartsheet+xml";

pub(in crate::extraction) fn is_workbook(bytes: &[u8]) -> bool {
    bytes.starts_with(b"PK\x03\x04")
        && crate::package::open(bytes).is_ok_and(|zip| {
            crate::package::document(&zip)
                && zip.index_for_name("[Content_Types].xml").is_some()
                && zip.index_for_name("xl/workbook.xml").is_some()
        })
}

pub(in crate::extraction) fn extract(
    bytes: &[u8],
) -> Result<DocumentContent, FileExtractionError> {
    let started = Instant::now();
    let parts = workbook(bytes).map_err(|error| {
        FileExtractionError::ExtractionEngine {
            engine: "office_oxide",
            source: error.into_boxed_dyn_error(),
        }
    })?;
    let step = pipeline::step(
        ExtractionPipelineStepKind::Parsing,
        "office_oxide",
        started.elapsed().as_millis() as u64,
        BTreeMap::from([("parts".to_owned(), parts.len() as u64)]),
    );
    Ok(DocumentContent {
        canonical_text: None,
        parts,
        pipeline: vec![step],
    })
}

pub(super) fn workbook(bytes: &[u8]) -> Result<Vec<ExtractionPart>> {
    ensure!(
        bytes.starts_with(b"PK\x03\x04"),
        "invalid or encrypted XLSX package"
    );
    let mut zip = crate::package::open(bytes)?;
    crate::package::check_parts(&mut zip)?;
    let mut package = OpcReader::new(Cursor::new(bytes))?;
    ensure!(
        package
            .package_rels()
            .first_by_type(rel_types::OFFICE_DOCUMENT)
            .is_some_and(|rel| rel.target_mode == TargetMode::Internal),
        "missing internal workbook relationship"
    );
    let main = package.main_document_part()?;
    ensure!(
        package
            .content_types()
            .overrides()
            .get(&main)
            .is_some_and(|v| v == WORKBOOK),
        "missing XLSX workbook"
    );
    let xml = package.read_part(&main)?;
    validate(&xml, b"workbook")?;
    let workbook = WorkbookInfo::parse(&xml)?;
    let rels = package.read_rels_for(&main)?;
    ensure!(
        rels.duplicate_ids().is_empty(),
        "duplicate workbook relationship"
    );
    let strings = if let Some(rel) =
        rels.first_by_type(rel_types::SHARED_STRINGS)
    {
        ensure!(
            rel.target_mode == TargetMode::Internal,
            "external shared strings"
        );
        let xml = package.read_part(&rels.resolve_target(&rel.id, &main)?)?;
        validate(&xml, b"sst")?;
        SharedStringTable::parse(&xml)?
    } else {
        SharedStringTable::empty()
    };
    // OPC bounds ZIP parts and total inflation. Bound repeated references to
    // the same string separately, before appending it to the output.
    let mut remaining: usize = 16 * 1024 * 1024;
    let mut parts = Vec::new();
    let mut seen = BTreeSet::new();
    for sheet in workbook.sheets {
        let rel = rels
            .get_by_id(&sheet.rel_id)
            .context("missing worksheet relationship")?;
        ensure!(
            rel.target_mode == TargetMode::Internal,
            "external sheet relationship"
        );
        let (content_type, root) = match rel.rel_type.as_str() {
            rel_types::WORKSHEET => (WORKSHEET, b"worksheet".as_slice()),
            rel_types::CHARTSHEET => (CHARTSHEET, b"chartsheet".as_slice()),
            _ => bail!("invalid worksheet relationship"),
        };
        let target = rels.resolve_target(&sheet.rel_id, &main)?;
        ensure!(
            seen.insert(target.as_str().to_owned())
                && package
                    .content_types()
                    .overrides()
                    .get(&target)
                    .is_some_and(|v| v == content_type),
            "invalid or repeated worksheet"
        );
        ensure!(!sheet.name.is_empty(), "unnamed worksheet");
        let xml = package.read_part(&target)?;
        validate(&xml, root)?;
        // Chart sheets have no cells. Never follow their drawing relationships.
        if content_type == CHARTSHEET || sheet.state != SheetState::Visible {
            continue;
        }
        let mut text = sheet.name;
        remaining = remaining
            .checked_sub(text.len())
            .context("workbook text limit exceeded")?;
        cells(&xml, &strings, &mut text, &mut remaining)?;
        parts.push(ExtractionPart {
            index: parts.len(),
            kind: PartKind::Table,
            text: Some(text),
            provenance: None,
        });
    }
    ensure!(!parts.is_empty(), "no visible worksheets");
    ensure!(
        package.crc_mismatched_parts().is_empty(),
        "damaged XLSX part"
    );
    Ok(parts)
}

// Office readers recover partial XML. Reject incomplete parts before using it.
pub(super) fn validate(xml: &[u8], root: &[u8]) -> Result<()> {
    let mut reader = Reader::from_reader(xml);
    reader.config_mut().expand_empty_elements = true;
    let mut depth = 0usize;
    let mut started = false;
    loop {
        match reader.read_event()? {
            Event::Start(e) => {
                if depth == 0 {
                    ensure!(
                        !started && e.local_name().as_ref() == root,
                        "invalid XLSX root"
                    );
                    started = true;
                }
                depth += 1;
                ensure!(depth <= 128, "XLSX nesting limit exceeded");
                if e.local_name().as_ref() == b"sheet" {
                    ensure!(
                        matches!(
                            attr(&e, b"state")?.as_deref(),
                            None | Some("hidden" | "veryHidden" | "visible")
                        ),
                        "invalid sheet visibility"
                    );
                }
            }
            Event::End(_) => {
                depth = depth.checked_sub(1).context("unbalanced XLSX part")?
            }
            Event::DocType(_) => bail!("XLSX document types are forbidden"),
            Event::Eof => break,
            _ => {}
        }
    }
    ensure!(started && depth == 0, "truncated XLSX part");
    Ok(())
}

fn attr(e: &BytesStart<'_>, name: &[u8]) -> Result<Option<String>> {
    Ok(e.try_get_attribute(name)?
        .map(|a| {
            a.normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .map(|v| v.into_owned())
        })
        .transpose()?)
}

fn hidden(e: &BytesStart<'_>, dimension: &[u8]) -> Result<bool> {
    let hidden = match attr(e, b"hidden")?.as_deref() {
        Some("1" | "true") => true,
        None | Some("0" | "false") => false,
        _ => bail!("invalid visibility"),
    };
    Ok(hidden
        || attr(e, dimension)?
            .map(|size| size.parse::<f64>())
            .transpose()?
            .is_some_and(|n| n <= 0.0))
}

fn cells(
    xml: &[u8],
    strings: &SharedStringTable,
    text: &mut String,
    remaining: &mut usize,
) -> Result<()> {
    let mut reader = Reader::from_reader(xml);
    reader.config_mut().expand_empty_elements = true;
    let mut hidden_columns = vec![false; MAX_COL as usize + 1];
    let mut data = false;
    let mut row_hidden = false;
    let mut first = true;
    let mut col = 0;
    let mut kind = String::new();
    let mut value = String::new();
    let mut formula = false;
    let mut path = Vec::new();
    loop {
        match reader.read_event()? {
            Event::Start(e) => {
                path.push(e.local_name().as_ref().to_vec());
                let tags = path.iter().map(Vec::as_slice).collect::<Vec<_>>();
                match tags.as_slice() {
                    [b"worksheet", b"cols", b"col"] => {
                        ensure!(!data, "late worksheet column definition");
                        if hidden(&e, b"width")? {
                            let start: usize = attr(&e, b"min")?
                                .context("missing column start")?
                                .parse()?;
                            let end: usize = attr(&e, b"max")?
                                .context("missing column end")?
                                .parse()?;
                            ensure!(
                                start >= 1
                                    && start <= end
                                    && end <= hidden_columns.len(),
                                "invalid hidden columns"
                            );
                            hidden_columns[start - 1..end].fill(true);
                        }
                    }
                    [b"worksheet", b"sheetData"] => {
                        ensure!(!data, "duplicate sheet data");
                        data = true;
                    }
                    [b"worksheet", b"sheetData", b"row"] => {
                        row_hidden = hidden(&e, b"ht")?;
                        first = true;
                        col = 0;
                    }
                    [b"worksheet", b"sheetData", b"row", b"c"] => {
                        if let Some(reference) = attr(&e, b"r")? {
                            col = CellRef::parse(&reference)
                                .context("invalid cell reference")?
                                .col as usize;
                        }
                        ensure!(
                            col < hidden_columns.len(),
                            "column out of range"
                        );
                        kind = attr(&e, b"t")?.unwrap_or_default();
                        value.clear();
                        formula = false;
                    }
                    [b"worksheet", b"sheetData", b"row", b"c", b"f"] => {
                        formula = true
                    }
                    [b"worksheet", b"sheetData", b"row", b"c", b"v"]
                    | [b"worksheet", b"sheetData", b"row", b"c", b"is", b"t"]
                    | [
                        b"worksheet",
                        b"sheetData",
                        b"row",
                        b"c",
                        b"is",
                        b"r",
                        b"t",
                    ] => {
                        let raw = reader.read_text(e.name())?;
                        value.push_str(&quick_xml::escape::unescape(
                            &raw.decode()?,
                        )?);
                        path.pop();
                    }
                    _ => {}
                }
            }
            Event::End(e) => {
                if e.local_name().as_ref() == b"c"
                    && path.len() == 4
                    && path[1] == b"sheetData"
                    && path[2] == b"row"
                {
                    if !formula
                        && !value.is_empty()
                        && !row_hidden
                        && !hidden_columns[col]
                    {
                        let scalar =
                            value.trim_matches([' ', '\t', '\r', '\n']);
                        let display = match kind.as_str() {
                            "s" => strings
                                .get(scalar.parse()?)
                                .context("missing shared string")?,
                            "b" => match scalar {
                                "1" | "true" => "TRUE",
                                "0" | "false" => "FALSE",
                                _ => bail!("invalid Boolean cell"),
                            },
                            "" | "n" => {
                                ensure!(
                                    scalar.parse::<f64>()?.is_finite(),
                                    "invalid number"
                                );
                                scalar
                            }
                            "str" | "inlineStr" | "e" | "d" => &value,
                            _ => bail!("invalid cell type"),
                        };
                        *remaining = remaining
                            .checked_sub(display.len() + 1)
                            .context("workbook text limit exceeded")?;
                        text.push(if first { '\n' } else { '\t' });
                        text.push_str(display);
                        first = false;
                    }
                    col += 1;
                }
                path.pop();
            }
            Event::Eof => break,
            _ => {}
        }
    }
    ensure!(data, "missing worksheet data");
    Ok(())
}
