//! Bound the ZIP directory before the library reserves space for entries.

use std::io::Cursor;

use anyhow::{Context, Result, ensure};
use zip::ZipArchive;

pub(crate) type Package<'a> = ZipArchive<Cursor<&'a [u8]>>;

pub(crate) fn open(bytes: &[u8]) -> Result<Package<'_>> {
    // Accept one classic directory ending at EOF. ZIP64, split volumes and
    // concatenated/self-extracting archives are outside these small budgets.
    ensure!(bytes.len() <= 32 << 20, "ZIP exceeds 32 MiB");
    let tail = &bytes[bytes.len().saturating_sub(65535 + 22)..];
    // A signature inside the last 21 comment bytes cannot start a footer.
    let end = tail
        .windows(22)
        .rposition(|s| s.starts_with(b"PK\x05\x06"))
        .context("missing ZIP directory")?;
    let footer = &tail[end..];
    let short =
        |i: usize| u16::from_le_bytes([footer[i], footer[i + 1]]) as usize;
    let long = |i: usize| short(i) | (short(i + 2) << 16);
    ensure!(
        short(4) == 0
            && short(6) == 0
            && short(8) == short(10)
            && short(10) <= 2048
            && short(20) + 22 == footer.len(),
        "invalid ZIP or over 2048 entries"
    );
    ensure!(
        long(12) <= 2 << 20
            && long(16).checked_add(long(12))
                == Some(bytes.len() - footer.len()),
        "invalid or oversized ZIP directory"
    );
    let end = bytes.len() - footer.len();
    ensure!(
        end < 20 || &bytes[end - 20..end - 16] != b"PK\x06\x07",
        "ZIP64 is not supported"
    );
    let config = zip::read::Config {
        archive_offset: zip::read::ArchiveOffset::Known(0),
    };
    let mut zip = ZipArchive::with_config(config, Cursor::new(bytes))?;
    ensure!(zip.len() == short(10), "duplicate ZIP member");
    zip.validate_header_consistency()?;
    Ok(zip)
}

// Candidate detection keeps package internals out of the folder tree.
// Only validated_document can authorize the original without member checks.
pub(crate) fn document(zip: &Package<'_>) -> bool {
    let has = |name: &str| zip.index_for_name(name).is_some();
    (has("[Content_Types].xml")
        && has("_rels/.rels")
        && (has("xl/workbook.xml")
            || has("word/document.xml")
            || has("ppt/presentation.xml")))
        || (has("mimetype") && has("META-INF/container.xml"))
}

#[cfg(feature = "keyword")]
pub(crate) fn signature(bytes: &[u8]) -> bool {
    bytes.starts_with(b"PK\x03\x04") || bytes.starts_with(b"PK\x05\x06")
}

#[cfg(feature = "keyword")]
pub(crate) fn nested(bytes: &[u8]) -> bool {
    signature(bytes) && !open(bytes).is_ok_and(|zip| document(&zip))
}

#[cfg(feature = "extraction")]
pub(crate) fn check_parts(zip: &mut Package<'_>) -> Result<()> {
    use std::io::Read;
    ensure!(
        zip.decompressed_size().is_some_and(|n| n <= 128 << 20),
        "document package limit exceeded"
    );
    for i in 0..zip.len() {
        let item = zip.by_index_data(i)?;
        ensure!(
            !item.encrypted() && !item.is_symlink() && item.size() <= 32 << 20,
            "encrypted, linked or oversized document part"
        );
        let size = item.size();
        let actual = std::io::copy(
            &mut zip.by_index(i)?.take(size + 1),
            &mut std::io::sink(),
        )?;
        ensure!(actual == size, "incorrect document part size");
    }
    Ok(())
}

#[cfg(feature = "keyword")]
pub(crate) fn validated_document(bytes: &[u8]) -> bool {
    #[cfg(feature = "extraction")]
    {
        open(bytes).is_ok_and(|mut zip| {
            document(&zip)
                && crate::extraction::validate_package(bytes, &mut zip).is_ok()
        })
    }
    #[cfg(not(feature = "extraction"))]
    {
        // No Office/EPUB parsers in a keyword-only build.
        let _ = bytes;
        false
    }
}

#[cfg(feature = "keyword")]
pub(crate) fn member_original(bytes: &[u8]) -> bool {
    !signature(bytes) || validated_document(bytes)
}
