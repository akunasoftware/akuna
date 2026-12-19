use std::future::{Future, poll_fn};
use std::path::PathBuf;
use std::task::Poll;

use tokio::fs::File;
use tokio::io::duplex;

use crate::extraction::document::temporary_content_file;
use crate::extraction::{
    DetectionOrigin, DocumentContent, ExtractionConfig, ExtractionMetadata,
    ExtractionPart, ExtractionPipelineStepKind, FileExtractionError, PartKind,
    extract_bytes, extract_file,
};

/// Fetches an extraction fixture from the shared corpus.
fn get_extraction_fixture(name: &str) -> PathBuf {
    crate::testkit::corpus_fixture(name).unwrap_or_else(|error| {
        panic!("Could not fetch {name} in corpus fixtures: {error:#}")
    })
}

const SAMPLE_TEXT: &str = "life is but an instant; his substance";
const SAMPLE_CODE: &str = "extraction fixture marker: shared code sample";

/// Builds test-only extraction metadata.
fn test_metadata(mime_type: &str) -> ExtractionMetadata {
    ExtractionMetadata {
        stem: None,
        extension: None,
        label: "test".to_string(),
        mime_type: mime_type.to_string(),
        description: "test".to_string(),
        is_text: true,
        confidence: 1.0,
        origin: DetectionOrigin::Rule,
        hash: "test".to_string(),
    }
}

#[tokio::test]
async fn cleans_temporary_file_after_success() -> Result<(), FileExtractionError>
{
    let bytes = b"temporary content";
    let temporary_file =
        temporary_content_file(bytes, None, &test_metadata("application/pdf"))
            .await?;
    let path = temporary_file.path.clone();

    assert_eq!(
        path.extension().and_then(|value| value.to_str()),
        Some("pdf")
    );
    assert_eq!(std::fs::read(&path)?, bytes);
    drop(temporary_file);
    assert!(!path.try_exists()?);
    Ok(())
}

#[tokio::test]
async fn cleans_temporary_file_after_write_failure()
-> Result<(), FileExtractionError> {
    let temporary_file =
        temporary_content_file(b"", None, &test_metadata("application/pdf"))
            .await?;
    let path = temporary_file.path.clone();
    let file = File::from_std(std::fs::File::open(&path)?);

    let result = temporary_file.write(file, b"cannot write").await;

    assert!(matches!(result, Err(FileExtractionError::Io { .. })));
    assert!(!path.try_exists()?);
    Ok(())
}

#[tokio::test]
async fn cleans_temporary_file_after_write_cancellation()
-> Result<(), FileExtractionError> {
    let temporary_file =
        temporary_content_file(b"", None, &test_metadata("application/pdf"))
            .await?;
    let path = temporary_file.path.clone();
    // A live, unread peer forces the second byte to remain pending.
    let (writer, _reader) = duplex(1);
    let mut writing = Box::pin(temporary_file.write(writer, b"ab"));

    assert!(
        poll_fn(|cx| Poll::Ready(writing.as_mut().poll(cx).is_pending())).await
    );
    assert!(path.try_exists()?);
    drop(writing);
    assert!(!path.try_exists()?);
    Ok(())
}

// Encrypted fixture committed until the hosted corpus gains one; AES-128
// covers the legacy key-derivation path behind pdf_oxide's legacy-crypto.
const ENCRYPTED_FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/text.encrypted.pdf"
);

#[tokio::test]
async fn extracts_passwordless_encrypted_pdf() -> Result<(), FileExtractionError>
{
    let extraction = extract_file(
        &PathBuf::from(ENCRYPTED_FIXTURE),
        &ExtractionConfig {
            return_content: true,
            ..Default::default()
        },
    )
    .await?;
    let text = extraction.text.expect("encrypted pdf text");
    assert!(text.contains("Meditations"), "text: {text}");
    Ok(())
}

#[tokio::test]
async fn extracts_documents() -> Result<(), FileExtractionError> {
    for name in [
        "text.doc",
        "text.docx",
        "text.pptx",
        "text.pdf",
        "text.epub",
        "text.rss",
        "text.rtf",
        "text.xhtml",
        "text.xml",
    ] {
        let extraction = extract_file(
            &get_extraction_fixture(name),
            &ExtractionConfig {
                return_content: true,
                ..Default::default()
            },
        )
        .await?;
        assert!(
            extraction
                .text
                .as_deref()
                .is_some_and(|text| text.contains(SAMPLE_TEXT)),
            "{name} should contain document text"
        );
    }
    Ok(())
}

#[tokio::test]
async fn extracts_code_with_model_markup_and_rule()
-> Result<(), FileExtractionError> {
    for (file_name, origin) in [
        ("code.c", DetectionOrigin::Model),
        ("code.html", DetectionOrigin::Model),
        ("code.rs", DetectionOrigin::Rule),
    ] {
        let file_path = get_extraction_fixture(file_name);
        let extraction = extract_file(
            &file_path,
            &ExtractionConfig {
                return_content: true,
                ..Default::default()
            },
        )
        .await?;

        assert!(
            extraction
                .text
                .is_some_and(|text| text.contains(SAMPLE_CODE)),
            "{file_name} should contain the code sample"
        );
        let metadata =
            extraction.metadata.expect("metadata should be returned");
        assert_eq!(metadata.origin, origin, "{file_name}");
    }

    Ok(())
}

#[tokio::test]
async fn rejects_unsupported_formats() {
    for name in ["text.odt", "text.txt.zip"] {
        let error = extract_file(
            &get_extraction_fixture(name),
            &ExtractionConfig {
                return_content: true,
                ..Default::default()
            },
        )
        .await
        .expect_err("format should be unsupported");
        let FileExtractionError::UnsupportedFileType { metadata } = error
        else {
            panic!("{name} returned unexpected error: {error}");
        };
        if name.ends_with(".zip") {
            assert_eq!(metadata.mime_type, "application/zip");
        }
    }
}

#[tokio::test]
async fn extracts_text_with_metadata() -> Result<(), FileExtractionError> {
    let file_path = get_extraction_fixture("text.md");
    let extraction = extract_file(
        &file_path,
        &ExtractionConfig {
            return_content: true,
            ..Default::default()
        },
    )
    .await?;
    let Some(metadata) = extraction.metadata else {
        panic!("File text.md did not return metadata");
    };

    assert_eq!(metadata.extension.as_deref(), Some("md"));
    assert_eq!(metadata.stem.as_deref(), Some("text"));
    assert_eq!(metadata.label, "markdown");
    assert_eq!(metadata.origin, DetectionOrigin::Rule);
    assert!(
        extraction
            .text
            .as_deref()
            .is_some_and(|text| text.contains(SAMPLE_TEXT))
    );

    Ok(())
}

#[tokio::test]
async fn extracts_bytes_without_path_metadata()
-> Result<(), FileExtractionError> {
    let data = b"life is but an instant; his substance is fleeting\n";
    let extraction = extract_bytes(
        data,
        &ExtractionConfig {
            return_content: true,
            ..Default::default()
        },
    )
    .await?;
    let metadata = extraction.metadata.expect("bytes should return metadata");

    assert_eq!(metadata.extension, None);
    assert_eq!(metadata.stem, None);
    assert!(extraction.text.is_some_and(|text| text.contains("instant")));
    assert_eq!(
        extraction
            .pipeline
            .first()
            .expect("detection should be audited")
            .outputs
            .get("types"),
        Some(&1)
    );
    let direct = extraction
        .pipeline
        .iter()
        .find(|step| step.engine == "direct")
        .expect("direct parser should be audited");
    assert_eq!(direct.step, ExtractionPipelineStepKind::Parsing);
    assert_eq!(direct.outputs.get("parts"), Some(&1));
    assert_eq!(direct.outputs.get("texts"), Some(&1));

    Ok(())
}

#[test]
fn extracts_xml_suffix_bytes_as_text() -> Result<(), FileExtractionError> {
    let text = super::extractors::text::extract_bytes(
        &test_metadata("application/rdf+xml"),
        b"<rdf><label>life &amp; substance</label></rdf>",
    )?;

    assert_eq!(text, "life & substance");
    Ok(())
}

#[test]
fn extracts_markup_bytes_without_over_decoding_entities()
-> Result<(), FileExtractionError> {
    let text = super::extractors::text::extract_bytes(
        &test_metadata("text/html"),
        b"<p>&amp;lt;tag&amp;gt; &lt;real&gt;</p>",
    )?;

    assert_eq!(text, "&lt;tag&gt; <real>");
    Ok(())
}

#[test]
fn extracts_markup_bytes_with_quoted_delimiters()
-> Result<(), FileExtractionError> {
    let text = super::extractors::text::extract_bytes(
        &test_metadata("text/html"),
        b"<p title=\"a > b\">first</p><p title='c > d'>second</p>",
    )?;

    assert_eq!(text, "first second");
    Ok(())
}

#[test]
fn extracts_visible_markup_text() -> Result<(), FileExtractionError> {
    let text = super::extractors::text::extract_bytes(
        &test_metadata("text/html"),
        b"<style>.hidden::before { content: 'a < b'; }</style><p><![CDATA[visible <text>]]></p><SCRIPT type='text/javascript'>if (a < b) hidden()</SCRIPT>",
    )?;

    assert_eq!(text, "visible <text>");
    Ok(())
}

#[test]
fn trims_decoded_markup_entities() -> Result<(), FileExtractionError> {
    let text = super::extractors::text::extract_bytes(
        &test_metadata("text/html"),
        b"<p>&nbsp; text &nbsp;</p>",
    )?;

    assert_eq!(text, "text");
    Ok(())
}

#[tokio::test]
async fn extracts_office_bytes_without_path_extension()
-> Result<(), FileExtractionError> {
    let bytes = tokio::fs::read(get_extraction_fixture("text.docx")).await?;
    let extraction = extract_bytes(
        &bytes,
        &ExtractionConfig {
            return_content: true,
            ..Default::default()
        },
    )
    .await?;

    assert!(
        extraction
            .text
            .is_some_and(|text| text.contains(SAMPLE_TEXT))
    );
    assert_eq!(
        extraction
            .metadata
            .expect("bytes should return metadata")
            .origin,
        DetectionOrigin::Model
    );
    Ok(())
}

#[tokio::test]
async fn respects_output_flags() -> Result<(), FileExtractionError> {
    let file_path = get_extraction_fixture("text.txt");
    for (return_metadata, return_content, return_parts) in [
        (false, false, false),
        (true, false, false),
        (false, false, true),
        (false, true, false),
        (false, true, true),
    ] {
        let extraction = extract_file(
            &file_path,
            &ExtractionConfig {
                return_metadata,
                return_content,
                return_parts,
                ..Default::default()
            },
        )
        .await?;

        assert_eq!(extraction.metadata.is_some(), return_metadata);
        assert_eq!(extraction.text.is_some(), return_content);
        assert_eq!(extraction.parts.is_some(), return_parts);
        if let Some(text) = extraction.text {
            assert!(text.contains(SAMPLE_TEXT));
        }
        if let Some(parts) = extraction.parts {
            assert!(!parts.is_empty());
            assert!(parts.iter().any(|part| {
                part.text
                    .as_deref()
                    .is_some_and(|text| text.contains(SAMPLE_TEXT))
            }));
        }

        let expected_pipeline = if return_content || return_parts {
            vec![
                (ExtractionPipelineStepKind::Detection, "rule"),
                (ExtractionPipelineStepKind::Parsing, "direct"),
            ]
        } else if return_metadata {
            vec![(ExtractionPipelineStepKind::Detection, "rule")]
        } else {
            Vec::new()
        };
        assert_eq!(
            extraction
                .pipeline
                .iter()
                .map(|step| (step.step, step.engine.as_str()))
                .collect::<Vec<_>>(),
            expected_pipeline
        );
    }

    Ok(())
}

#[test]
fn preserves_plain_text_as_one_part() {
    let text = " first paragraph\n\nsecond paragraph ";
    let content = super::types::DocumentContent::from_text(text.to_string());

    assert_eq!(content.text().as_deref(), Some(text));
    assert_eq!(content.parts.len(), 1);
    assert_eq!(content.parts[0].kind, PartKind::Text);
    assert_eq!(content.parts[0].text.as_deref(), Some(text));
    assert!(content.parts[0].provenance.is_none());
}

#[test]
fn resolves_document_text() {
    for (canonical_text, parts, expected) in [
        (None, &[] as &[Option<&str>], None),
        (Some("canonical"), &[Some("part")], Some("canonical")),
        (Some(""), &[Some("part")], Some("")),
        (None, &[None, Some(""), None], None),
        (None, &[Some(""), None, Some("")], Some("\n\n")),
        (None, &[Some(" ")], Some(" ")),
        (
            None,
            &[Some(""), Some("text"), Some("")],
            Some("\n\ntext\n\n"),
        ),
        (
            None,
            &[Some("first"), Some("second")],
            Some("first\n\nsecond"),
        ),
    ] {
        let mut content = DocumentContent {
            canonical_text: canonical_text.map(str::to_owned),
            parts: parts
                .iter()
                .enumerate()
                .map(|(index, text)| ExtractionPart {
                    index,
                    kind: PartKind::Text,
                    text: text.map(str::to_owned),
                    provenance: None,
                })
                .collect(),
            pipeline: Vec::new(),
        };
        assert_eq!(content.has_text(), expected.is_some());
        assert_eq!(content.text().as_deref(), expected);
        assert_eq!(content.take_text().as_deref(), expected);
    }
}

#[test]
fn detection_io_errors_remain_io() {
    let error =
        FileExtractionError::from(crate::detection::DetectionError::Io {
            source: std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "missing test input",
            ),
        });

    assert!(matches!(
        error,
        FileExtractionError::Io { source }
            if source.kind() == std::io::ErrorKind::NotFound
    ));
}

#[cfg(feature = "ocr")]
#[test]
fn extracts_images_with_ocr() {
    crate::testkit::run_with_model_stack(|| {
        let runtime =
            tokio::runtime::Runtime::new().expect("tokio runtime should start");
        runtime.block_on(async {
            for name in [
                "text-hidpi.jpg",
                "text-hidpi.png",
                "text-hidpi.heic",
                "text-lowdpi.heic",
            ] {
                let file_path = get_extraction_fixture(name);
                let config = ExtractionConfig {
                    return_content: true,
                    return_parts: true,
                    ..Default::default()
                };
                let extraction = extract_file(&file_path, &config)
                    .await
                    .expect("OCR extraction should succeed");

                #[cfg(feature = "indexing")]
                if name == "text-hidpi.png" {
                    use crate::extraction::{
                        ExtractionCache, from_bytes_with_source_path,
                    };
                    let bytes =
                        std::fs::read(&file_path).expect("read OCR fixture");
                    let hash = blake3::hash(&bytes).to_hex().to_string();
                    let cache = ExtractionCache::default();
                    for (path, reused) in [
                        (&file_path, None),
                        (&file_path.with_file_name("copy.png"), Some(&1)),
                    ] {
                        let indexed = from_bytes_with_source_path(
                            &bytes,
                            Some(path),
                            &config,
                            Some((&hash, &cache)),
                        )
                        .await
                        .expect("indexed OCR");
                        assert_eq!(indexed.text, extraction.text);
                        assert_eq!(
                            serde_json::to_value(indexed.parts)
                                .expect("indexed parts with provenance"),
                            serde_json::to_value(&extraction.parts)
                                .expect("original parts with provenance")
                        );
                        assert_eq!(
                            indexed.pipeline[1].outputs.get("reused"),
                            reused
                        );
                    }
                }
                let text = extraction.text.expect("OCR should return text");
                assert!(text.contains("On Looking Inward"), "{name}");
                let parts = extraction.parts.expect("OCR should return parts");
                assert!(parts.len() > 1, "{name}");
                for (index, part) in parts.iter().enumerate() {
                    assert_eq!(part.index, index);
                    assert_eq!(part.kind, PartKind::Text);
                    let provenance = part
                        .provenance
                        .as_ref()
                        .expect("OCR part should have provenance");
                    assert!(provenance.bbox.is_some());
                    assert!(provenance.confidence.is_some());
                    assert_eq!(provenance.page, None);
                }
                assert_eq!(
                    text,
                    parts
                        .iter()
                        .map(|part| part
                            .text
                            .as_deref()
                            .expect("OCR part has text"))
                        .collect::<Vec<_>>()
                        .join("\n\n")
                );
                let recognition_engine = config
                    .ocr
                    .as_ref()
                    .expect("ocr configured")
                    .recognition_model
                    .to_string();
                // HEIC types resolve through the misdetection override rule.
                let detection_engine = if name.ends_with(".heic") {
                    "rule"
                } else {
                    "magika"
                };
                assert_eq!(
                    extraction
                        .pipeline
                        .iter()
                        .map(|step| (step.step, step.engine.as_str()))
                        .collect::<Vec<_>>(),
                    vec![
                        (
                            ExtractionPipelineStepKind::Detection,
                            detection_engine
                        ),
                        (
                            ExtractionPipelineStepKind::Recognition,
                            recognition_engine.as_str(),
                        ),
                    ]
                );
                assert_eq!(
                    extraction.pipeline[1].outputs.get("texts"),
                    Some(&(parts.len() as u64))
                );
            }
        });

        Ok(())
    })
    .expect("OCR test thread should finish");
}

#[cfg(feature = "ocr")]
#[test]
fn extracts_webp_with_ocr() {
    crate::testkit::run_with_model_stack(|| {
        let runtime =
            tokio::runtime::Runtime::new().expect("tokio runtime should start");
        runtime.block_on(async {
            for name in ["image-excel-barchart.webp", "image-excel-table.webp"]
            {
                let extraction = extract_file(
                    &get_extraction_fixture(name),
                    &ExtractionConfig {
                        return_content: true,
                        ..Default::default()
                    },
                )
                .await
                .expect("OCR extraction should succeed");
                let text = extraction.text.expect("OCR should return text");
                assert!(
                    !text.trim().is_empty(),
                    "{name} should OCR to some text"
                );
            }
        });

        Ok(())
    })
    .expect("OCR test thread should finish");
}

#[tokio::test]
async fn visible_spreadsheet_cells() -> anyhow::Result<()> {
    use std::io::{Cursor, Write};
    use zip::{ZipWriter, write::SimpleFileOptions};

    fn workbook(sheet: &str, chart: &str) -> anyhow::Result<Vec<u8>> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, source) in [
            (
                "[Content_Types].xml",
                r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
                <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
                <Override PartName="/xl/worksheets/data.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
                <Override PartName="/xl/worksheets/private.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
                <Override PartName="/xl/chartsheets/plot.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.chartsheet+xml"/>
                </Types>"#,
            ),
            (
                "_rels/.rels",
                r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#,
            ),
            (
                "xl/workbook.xml",
                r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
                <sheets><sheet name="Budget" sheetId="1" r:id="rId1"/><sheet name="Confidential" state="veryHidden" sheetId="2" r:id="rId2"/><sheet name="Plot" sheetId="3" r:id="rId4"/></sheets></workbook>"#,
            ),
            (
                "xl/_rels/workbook.xml.rels",
                r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
                <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/data.xml"/>
                <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/private.xml"/>
                <Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/chartsheet" Target="chartsheets/plot.xml"/>
                <Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/></Relationships>"#,
            ),
            (
                "xl/sharedStrings.xml",
                r#"<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><si><t>Coastal</t></si></sst>"#,
            ),
            (
                "xl/worksheets/private.xml",
                r#"<worksheet><sheetData><row><c t="str"><v>hidden</v></c></row></sheetData></worksheet>"#,
            ),
            ("xl/chartsheets/plot.xml", chart),
            ("xl/worksheets/data.xml", sheet),
        ] {
            zip.start_file(name, SimpleFileOptions::default())?;
            zip.write_all(source.as_bytes())?;
        }
        Ok(zip.finish()?.into_inner())
    }

    let sheet = r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
        <cols><col min="2" max="2" hidden="1"/></cols>
        <sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1"><v>999</v></c><c r="C1"><v>42</v></c></row>
        <row r="2" hidden="true"><c r="A2"><v>123</v></c></row>
        <row r="3"><c r="A3" t="inlineStr"><is><t>North &amp; South</t></is></c>
        <c r="C3"><f>WEBSERVICE("https://invalid.example")</f><v>666</v></c></row></sheetData></worksheet>"#;
    let chart = r#"<chartsheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetViews><sheetView workbookViewId="0"/></sheetViews></chartsheet>"#;
    let bytes = workbook(sheet, chart)?;
    let tmp = tempfile::tempdir()?;
    let file = tmp.path().join("sample.XLSX");
    std::fs::write(&file, &bytes)?;
    let options = ExtractionConfig {
        return_content: true,
        return_parts: true,
        ..Default::default()
    };
    for output in [
        extract_bytes(&bytes, &options).await?,
        extract_file(&file, &options).await?,
    ] {
        assert_eq!(
            output.text.as_deref(),
            Some("Budget\nCoastal\t42\nNorth & South")
        );
        let parts = output.parts.expect("visible sheet");
        assert_eq!(parts.len(), 1);
        assert!(matches!(parts[0].kind, PartKind::Table));
        assert_eq!(
            output.pipeline.last().expect("parse step").engine,
            "office_oxide"
        );
    }
    let spaced = workbook(
        r#"<worksheet><sheetData><row>
        <c t="s"><v> 0 </v></c><c><v> 42 </v></c><c t="b"><v> 1 </v></c>
        <c t="inlineStr"><is><t xml:space="preserve"> end </t></is></c>
        </row></sheetData></worksheet>"#,
        chart,
    )?;
    assert_eq!(
        extract_bytes(&spaced, &options).await?.text.as_deref(),
        Some("Budget\nCoastal\t42\tTRUE\t end ")
    );
    for invalid in [
        &bytes[..bytes.len() - 8],
        &workbook(
            r#"<worksheet><sheetData><row><c t="b"><v> 2 </v></c></row></sheetData></worksheet>"#,
            chart,
        )?,
        &workbook("<worksheet><sheetData>", chart)?,
        &workbook(sheet, "<chartsheet><sheetViews>")?,
        b"\xd0\xcf\x11\xe0encrypted",
    ] {
        std::fs::write(&file, invalid)?;
        assert!(matches!(
            extract_file(&file, &options).await,
            Err(FileExtractionError::ExtractionEngine { .. })
        ));
    }
    Ok(())
}
