use tempfile::TempDir;

use super::{GrepOptions, GrepSearcher, WalkOptions};

fn options(pattern: &str) -> GrepOptions {
    GrepOptions {
        pattern: pattern.to_owned(),
        line_number: true,
        ocr: false,
        ..GrepOptions::default()
    }
}

async fn search_tree(options: &GrepOptions, dir: &TempDir) -> String {
    let searcher = GrepSearcher::new(options).expect("searcher");
    let mut output = Vec::new();
    searcher
        .search(
            &WalkOptions::default(),
            &[dir.path().to_path_buf()],
            &mut output,
        )
        .await
        .expect("search");
    String::from_utf8(output).expect("utf-8")
}

#[tokio::test]
async fn matches_line_with_path_and_number() {
    let dir = TempDir::new().expect("temp dir");
    std::fs::write(dir.path().join("notes.txt"), "plain\nrevenue increased\n")
        .expect("write notes");

    let output = search_tree(&options("revenue"), &dir).await;
    assert!(output.contains("notes.txt:2:revenue increased"));
}

#[tokio::test]
async fn matches_case_insensitively() {
    let dir = TempDir::new().expect("temp dir");
    std::fs::write(dir.path().join("notes.txt"), "Revenue increased\n")
        .expect("write notes");

    let options = GrepOptions {
        ignore_case: true,
        ..options("revenue")
    };
    let output = search_tree(&options, &dir).await;
    assert!(output.contains("Revenue"));
}

#[tokio::test]
async fn searches_extracted_pdf_with_source_path() {
    let fixture =
        crate::testkit::corpus_fixture("text.pdf").expect("corpus fixture");
    let dir = TempDir::new().expect("temp dir");
    std::fs::copy(fixture, dir.path().join("report.pdf"))
        .expect("copy fixture");

    let output = search_tree(&options("instant"), &dir).await;
    assert!(output.contains("report.pdf:"), "found: {output}");
    assert!(output.contains("instant"), "found: {output}");
}

#[tokio::test]
async fn skips_images_unless_ocr_is_opted_in() {
    let fixture = crate::testkit::corpus_fixture("text-lowdpi.png")
        .expect("corpus fixture");
    let dir = TempDir::new().expect("temp dir");
    std::fs::copy(fixture, dir.path().join("scan.png")).expect("copy fixture");

    let output = search_tree(&options("instant"), &dir).await;
    assert_eq!(output, "", "image skipped without ocr");
}

#[tokio::test]
async fn groups_matches_under_path_headings() {
    let dir = TempDir::new().expect("temp dir");
    std::fs::write(dir.path().join("one.txt"), "hit\n").expect("write one");
    std::fs::write(dir.path().join("two.txt"), "hit\n").expect("write two");

    let options = GrepOptions {
        heading: true,
        ..options("hit")
    };
    let output = search_tree(&options, &dir).await;
    let one = dir.path().join("one.txt").display().to_string();
    let two = dir.path().join("two.txt").display().to_string();
    // Walk order is readdir order; assert grouped blocks, not sequence.
    assert!(
        output.contains(&format!("{one}\n1:hit\n"))
            && output.contains(&format!("{two}\n1:hit\n"))
            && output.contains("\n\n"),
        "output: {output}"
    );
}

#[tokio::test]
async fn searches_stdin_bytes() {
    let searcher = GrepSearcher::new(&options("world")).expect("searcher");
    let mut output = Vec::new();
    searcher
        .search_input(b"hello\nworld\n", &mut output)
        .await
        .expect("search input");

    // rg prints bare lines for stdin input.
    assert_eq!(String::from_utf8(output).expect("utf-8"), "2:world\n");
}

#[tokio::test]
async fn counts_matches_per_file() {
    let dir = TempDir::new().expect("temp dir");
    std::fs::write(dir.path().join("notes.txt"), "hit\nhit\nmiss\n")
        .expect("write notes");

    let options = GrepOptions {
        count: true,
        ..options("hit")
    };
    let output = search_tree(&options, &dir).await;
    assert_eq!(
        output,
        format!("{}:2\n", dir.path().join("notes.txt").display())
    );
}

#[tokio::test]
async fn lists_files_with_matches() {
    let dir = TempDir::new().expect("temp dir");
    std::fs::write(dir.path().join("one.txt"), "hit\n").expect("write one");
    std::fs::write(dir.path().join("two.txt"), "miss\n").expect("write two");

    let options = GrepOptions {
        files_with_matches: true,
        ..options("hit")
    };
    let output = search_tree(&options, &dir).await;
    assert_eq!(
        output,
        format!("{}\n", dir.path().join("one.txt").display())
    );
}

#[test]
fn defaults_enable_ocr() {
    assert!(GrepOptions::default().ocr);
}

#[tokio::test]
async fn colors_matches_when_enabled() {
    let options = GrepOptions {
        color: true,
        ..options("world")
    };
    let searcher = GrepSearcher::new(&options).expect("searcher");
    let mut output = Vec::new();
    searcher
        .search_input(b"hello\nworld\n", &mut output)
        .await
        .expect("search input");

    assert!(
        String::from_utf8_lossy(&output).contains("\u{1b}["),
        "output: {output:?}"
    );
}

#[tokio::test]
async fn keeps_matches_on_partial_walk() -> anyhow::Result<()> {
    let dir = TempDir::new()?;
    let file = dir.path().join("present.txt");
    std::fs::write(&file, "needle\n")?;
    let missing = dir.path().join("missing");
    let searcher = GrepSearcher::new(&options("needle"))?;
    for roots in [[file.clone(), missing.clone()], [missing, file]] {
        let mut output = Vec::new();
        let result = searcher
            .search(&WalkOptions::default(), &roots, &mut output)
            .await;
        assert!(matches!(result, Err(crate::search::SearchError::Walk(_))));
        assert!(String::from_utf8(output)?.contains("present.txt:1:needle"));
    }
    Ok(())
}
