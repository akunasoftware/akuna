use tempfile::TempDir;

use crate::search::{SearchError, WalkOptions, walk};

fn tree() -> TempDir {
    let dir = TempDir::new().expect("temp dir");
    std::fs::write(dir.path().join("a.rs"), "fn a() {}\n").expect("write a.rs");
    std::fs::write(dir.path().join("b.md"), "# b\n").expect("write b.md");
    std::fs::write(dir.path().join(".hidden.txt"), "hidden\n")
        .expect("write .hidden.txt");
    dir
}

fn names(
    paths: impl Iterator<Item = Result<std::path::PathBuf, SearchError>>,
) -> Vec<String> {
    let mut names: Vec<String> = paths
        .map(|path| {
            let path = path.expect("walk fixture");
            path.file_name()
                .expect("file name")
                .to_string_lossy()
                .to_string()
        })
        .collect();
    names.sort();
    names
}

#[test]
fn walks_files_excluding_hidden() {
    let dir = tree();
    let found = walk(&WalkOptions::default(), &[dir.path().to_path_buf()])
        .expect("valid rules");
    assert_eq!(names(found), ["a.rs", "b.md"]);
}

#[test]
fn walks_hidden_when_requested() {
    let dir = tree();
    let options = WalkOptions {
        hidden: true,
        ..WalkOptions::default()
    };
    let found =
        walk(&options, &[dir.path().to_path_buf()]).expect("valid rules");
    assert_eq!(names(found), [".hidden.txt", "a.rs", "b.md"]);
}

#[test]
fn walks_filtered_by_glob_whitelist() {
    let dir = tree();
    let options = WalkOptions {
        globs: vec!["*.rs".to_owned()],
        ..WalkOptions::default()
    };
    let found =
        walk(&options, &[dir.path().to_path_buf()]).expect("valid rules");
    assert_eq!(names(found), ["a.rs"]);
}

#[test]
fn walks_single_file_root() {
    let dir = tree();
    let root = dir.path().join("a.rs");
    let found = walk(&WalkOptions::default(), &[root]).expect("valid rules");
    assert_eq!(names(found), ["a.rs"]);
}

#[test]
fn reports_invalid_globs_and_missing_roots() {
    let dir = tree();
    let options = WalkOptions {
        globs: vec!["[z-a]".into()],
        ..WalkOptions::default()
    };
    assert!(matches!(
        walk(&options, &[dir.path().to_owned()]),
        Err(SearchError::Walk(_))
    ));
    let mut paths = walk(&WalkOptions::default(), &[dir.path().join("absent")])
        .expect("valid rules");
    assert!(matches!(paths.next(), Some(Err(SearchError::Walk(_)))));
}
