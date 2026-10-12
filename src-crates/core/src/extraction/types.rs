use std::collections::BTreeMap;

use serde::Serialize;

use crate::detection::DetectionOrigin;

/// Top-level extraction configuration.
pub struct ExtractionConfig {
    /// Include inferred file metadata in the result.
    pub return_metadata: bool,
    /// Include extracted content in the result.
    pub return_content: bool,
    /// Include structured content parts in the result.
    pub return_parts: bool,
    /// OCR configuration for image extraction; `None` skips images.
    #[cfg(feature = "ocr")]
    pub ocr: Option<crate::ocr::OcrEngineOptions>,
}

impl Default for ExtractionConfig {
    fn default() -> Self {
        Self {
            return_metadata: true,
            return_content: false,
            return_parts: false,
            #[cfg(feature = "ocr")]
            ocr: Some(crate::ocr::OcrEngineOptions::default()),
        }
    }
}

/// Structured extraction output.
#[derive(Debug, Serialize)]
pub struct ExtractionResult {
    /// Detected file metadata, when requested
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<ExtractionMetadata>,
    /// Processing steps applied to this document, when available.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pipeline: Vec<ExtractionPipelineStep>,
    /// Extracted text, when requested.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Structured content parts derived from extraction, when content was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parts: Option<Vec<ExtractionPart>>,
}

/// Closed set of extraction pipeline step roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtractionPipelineStepKind {
    /// File type detection.
    Detection,
    /// Structured or plain content parsing.
    Parsing,
    /// Text recognition from image regions.
    Recognition,
}

/// Semantic kind for extracted content.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PartKind {
    /// Caption or source attribution.
    Caption,
    /// Page footer content.
    Footer,
    /// Heading or title content.
    Heading,
    /// List item content.
    ListItem,
    /// Paragraph text.
    Paragraph,
    /// Table content.
    Table,
    /// Plain text content.
    Text,
    /// Unclassified content.
    Unknown,
}

/// Structured content part derived from a source document.
#[derive(Clone, Debug, Serialize)]
pub struct ExtractionPart {
    /// Zero-based part index.
    pub index: usize,
    /// Semantic part kind.
    pub kind: PartKind,
    /// Extracted part text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Source location and extractor details for this part, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provenance: Option<ExtractionProvenance>,
}

/// Source location details for an extracted part.
#[derive(Clone, Debug, Serialize)]
pub struct ExtractionProvenance {
    /// Recognition confidence from 0 to 1, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f32>,
    /// One-based page number, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<usize>,
    /// Bounding box in source coordinate space, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bbox: Option<ExtractionBbox>,
}

/// One step in the extraction pipeline that processed a document.
#[derive(Clone, Debug, Serialize)]
pub struct ExtractionPipelineStep {
    /// Step role.
    pub step: ExtractionPipelineStepKind,
    /// Engine that performed this step (e.g. model identifier, library name).
    pub engine: String,
    /// Wall-clock duration of this step in milliseconds.
    pub duration_ms: u64,
    /// Throughput metrics.
    ///
    /// Known keys:
    ///
    /// - `pages`: pages parsed.
    /// - `parts`: structured parts emitted.
    /// - `texts`: recognized text blocks.
    /// - `types`: file types detected.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub outputs: BTreeMap<String, u64>,
}

/// Bounding box in source coordinates.
#[derive(Clone, Debug, Serialize)]
pub struct ExtractionBbox {
    /// Left coordinate.
    pub x: f32,
    /// Top coordinate.
    pub y: f32,
    /// Box width.
    pub width: f32,
    /// Box height.
    pub height: f32,
}

/// Metadata detected during extraction.
#[derive(Clone, Debug, Serialize)]
pub struct ExtractionMetadata {
    /// File stem from the path, without the extension, when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stem: Option<String>,
    /// File extension from the path, when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extension: Option<String>,
    /// Unique label identifying the detected content type.
    pub label: String,
    /// Detected MIME type.
    pub mime_type: String,
    /// Detected file type description.
    pub description: String,
    /// Whether the file can be treated as text.
    pub is_text: bool,
    /// Detection confidence from 0 to 1.
    pub confidence: f32,
    /// Whether a rule or model resolved the file type.
    pub origin: DetectionOrigin,
    /// Blake3 hash of raw file bytes.
    pub hash: String,
}

impl std::fmt::Display for ExtractionMetadata {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let json =
            serde_json::to_string_pretty(self).map_err(|_| std::fmt::Error)?;
        write!(f, "{json}")
    }
}

/// Internal normalized document content.
pub(in crate::extraction) struct DocumentContent {
    pub(in crate::extraction) canonical_text: Option<String>,
    pub(in crate::extraction) parts: Vec<ExtractionPart>,
    pub(in crate::extraction) pipeline: Vec<ExtractionPipelineStep>,
}

impl DocumentContent {
    /// Build a plain text document part from extractor text.
    pub(in crate::extraction) fn from_text(text: String) -> Self {
        Self {
            canonical_text: None,
            parts: vec![ExtractionPart {
                index: 0,
                kind: PartKind::Text,
                text: Some(text),
                provenance: None,
            }],
            pipeline: Vec::new(),
        }
    }

    /// Returns canonical text by joining text-bearing parts in order.
    pub(in crate::extraction) fn text(&self) -> Option<String> {
        if let Some(text) = self.canonical_text.clone() {
            return Some(text);
        }

        let text = self
            .parts
            .iter()
            .filter_map(|part| part.text.as_deref())
            .collect::<Vec<_>>()
            .join("\n\n");

        (!text.is_empty()).then_some(text)
    }

    /// Returns whether canonical text can be produced without allocating it.
    pub(in crate::extraction) fn has_text(&self) -> bool {
        if self.canonical_text.is_some() {
            return true;
        }

        let mut texts = self.parts.iter().filter_map(|part| part.text.as_ref());
        texts
            .next()
            .is_some_and(|first| !first.is_empty() || texts.next().is_some())
    }

    /// Moves canonical text out when structured parts will not be returned.
    pub(in crate::extraction) fn take_text(&mut self) -> Option<String> {
        if self.canonical_text.is_some() {
            return self.canonical_text.take();
        }

        let mut text: Option<String> = None;
        for part in &mut self.parts {
            let Some(part_text) = part.text.take() else {
                continue;
            };
            match text.as_mut() {
                Some(text) => {
                    text.push_str("\n\n");
                    text.push_str(&part_text);
                }
                None => text = Some(part_text),
            }
        }
        text.filter(|text| !text.is_empty())
    }
}
