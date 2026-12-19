use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

use office_oxide::Document;

use crate::extraction::{
    DocumentContent, ExtractionPipelineStepKind, FileExtractionError, pipeline,
};

/// Extract structured text and parts from Office documents.
pub(in crate::extraction) fn extract_file(
    file_path: &Path,
) -> Result<DocumentContent, FileExtractionError> {
    let started = Instant::now();
    let document = Document::open(file_path)?;
    let mut content = DocumentContent::from_text(document.plain_text());
    let duration_ms = started.elapsed().as_millis() as u64;
    let audit = pipeline::step(
        ExtractionPipelineStepKind::Parsing,
        "office_oxide",
        duration_ms,
        BTreeMap::from([("parts".to_owned(), content.parts.len() as u64)]),
    );

    content.pipeline.push(audit);
    Ok(content)
}

/// The original-file exception requires a real document relationship,
/// matching content type and well-formed main part, not marker files.
#[cfg(feature = "keyword")]
pub(crate) fn validate_package(
    bytes: &[u8],
    zip: &mut crate::package::Package<'_>,
) -> anyhow::Result<()> {
    use anyhow::ensure;
    use office_oxide::core::opc::OpcReader;
    use office_oxide::core::relationships::{TargetMode, rel_types};
    use std::io::Cursor;

    if zip.index_for_name("xl/workbook.xml").is_some() {
        super::xlsx::workbook(bytes)?;
        return Ok(());
    }
    crate::package::check_parts(zip)?;
    if zip.index_for_name("META-INF/container.xml").is_some() {
        rbook::Epub::read(Cursor::new(bytes.to_vec()))?;
        return Ok(());
    }
    let mut package = OpcReader::new(Cursor::new(bytes))?;
    ensure!(
        package
            .package_rels()
            .first_by_type(rel_types::OFFICE_DOCUMENT)
            .is_some_and(|rel| rel.target_mode == TargetMode::Internal),
        "missing internal Office document"
    );
    let main = package.main_document_part()?;
    let (content_type, root) = match main.as_str().trim_start_matches('/') {
        "word/document.xml" => (
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml",
            b"document".as_slice(),
        ),
        "ppt/presentation.xml" => (
            "application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml",
            b"presentation".as_slice(),
        ),
        _ => anyhow::bail!("unknown Office document"),
    };
    ensure!(
        package
            .content_types()
            .overrides()
            .get(&main)
            .is_some_and(|v| v == content_type),
        "Office content type mismatch"
    );
    super::xlsx::validate(&package.read_part(&main)?, root)
}
