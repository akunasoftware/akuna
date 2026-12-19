use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

use tokio::sync::{Mutex, OnceCell};

use crate::extraction::{
    DocumentContent, ExtractionBbox, ExtractionPart, ExtractionPipelineStep,
    ExtractionPipelineStepKind, FileExtractionError, PartKind, pipeline,
    provenance,
};
use crate::ocr::{OcrEngine, OcrEngineOptions, OcrError, OcrPage};

pub(in crate::extraction) type Pages =
    Mutex<BTreeMap<String, Arc<OnceCell<OcrPage>>>>;

/// Extract OCR parts from encoded image bytes.
pub(in crate::extraction) async fn extract_bytes(
    bytes: &[u8],
    ocr_options: &OcrEngineOptions,
    cached: Option<(&Pages, &str)>,
) -> Result<DocumentContent, FileExtractionError> {
    let ocr = OcrEngine::new(ocr_options.clone())
        .await
        .map_err(ocr_extraction_error)?;
    let pipeline_config = ocr.pipeline();

    let started = Instant::now();
    let slot = if let Some((pages, hash)) = cached {
        let mut pages = pages.lock().await;
        // Bound retained pages even for large imports of unique images.
        if pages.len() >= 256 && !pages.contains_key(hash) {
            pages.clear();
        }
        pages.entry(hash.to_owned()).or_default().clone()
    } else {
        Arc::default()
    };
    let mut reused = true;
    let page = slot
        .get_or_try_init(|| async {
            reused = false;
            ocr.extract_bytes(bytes).map_err(ocr_extraction_error)
        })
        .await?;
    let duration_ms = started.elapsed().as_millis() as u64;

    let mut counts =
        BTreeMap::from([("texts".to_owned(), page.blocks.len() as u64)]);
    if reused {
        counts.insert("reused".to_owned(), 1);
    }
    let pipeline = vec![pipeline::step(
        ExtractionPipelineStepKind::Recognition,
        pipeline_config.recognition_model.to_string(),
        duration_ms,
        counts,
    )];

    Ok(from_ocr_page(page, pipeline))
}

/// Build extraction parts from OCR page output.
fn from_ocr_page(
    page: &OcrPage,
    pipeline: Vec<ExtractionPipelineStep>,
) -> DocumentContent {
    let parts = page
        .blocks
        .iter()
        .filter_map(|block| {
            let text = block.text.trim();
            (!text.is_empty()).then_some((block, text))
        })
        .enumerate()
        .map(|(index, (block, text))| ExtractionPart {
            index,
            kind: PartKind::Text,
            text: Some(text.to_owned()),
            provenance: Some(provenance::from_page_bbox(
                None,
                ExtractionBbox {
                    x: block.bbox.x,
                    y: block.bbox.y,
                    width: block.bbox.width,
                    height: block.bbox.height,
                },
                block.confidence,
            )),
        })
        .collect::<Vec<_>>();

    DocumentContent {
        canonical_text: None,
        parts,
        pipeline,
    }
}

/// Map OCR errors into extraction engine errors.
fn ocr_extraction_error(source: OcrError) -> FileExtractionError {
    FileExtractionError::ExtractionEngine {
        engine: "ocr",
        source: Box::new(source),
    }
}
