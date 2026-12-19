//! Only extract and grep bypass application configuration.

use std::fs;
use std::process::{Command, Stdio};

use akuna_core::PACKAGE_NAME;
use anyhow::Result;
use tempfile::tempdir;

#[test]
fn config_scope() -> Result<()> {
    let root = tempdir()?;
    for ancestor in root.path().ancestors().skip(1) {
        anyhow::ensure!(
            !ancestor.join(format!(".{PACKAGE_NAME}")).try_exists()?,
            "refusing inherited project configuration"
        );
    }
    let home = root.path().join("home");
    fs::create_dir(&home)?;
    fs::write(root.path().join("input.txt"), "needle\n")?;
    let directory = root.path().join(format!(".{PACKAGE_NAME}"));
    let config = directory.join(format!("config.{PACKAGE_NAME}.yaml"));

    for contents in [None, Some("index: [")] {
        if let Some(contents) = contents {
            fs::create_dir(&directory)?;
            fs::write(&config, contents)?;
        }
        for args in [
            vec!["extract", "input.txt", "--text"],
            vec!["grep", "needle", "input.txt", "--color", "never"],
            vec!["index"],
            vec!["search", "needle"],
            vec!["spaces"],
            vec!["files", "--space", "docs"],
            vec!["read", "--space", "docs", "input.txt"],
            vec!["serve"],
            vec!["mcp"],
        ] {
            let output = Command::new(env!("CARGO_BIN_EXE_akuna"))
                .args(&args)
                .current_dir(root.path())
                .env("HOME", &home)
                .env("XDG_DATA_HOME", home.join("data"))
                .env("XDG_CONFIG_HOME", home.join("config"))
                .env("XDG_STATE_HOME", home.join("state"))
                .env("XDG_CACHE_HOME", home.join("cache"))
                .env("LOCALAPPDATA", home.join("data"))
                .env("APPDATA", home.join("config"))
                .env("RUST_LOG", "off")
                .stdin(Stdio::null())
                .output()?;
            let stderr = String::from_utf8(output.stderr)?;
            if !matches!(args[0], "extract" | "grep") {
                assert!(!output.status.success(), "{contents:?}: {stderr}");
                if contents.is_none() {
                    assert!(stderr.contains("No configuration found"));
                } else {
                    assert!(stderr.contains(&config.display().to_string()));
                }
            } else {
                assert!(
                    output.status.success(),
                    "{args:?}, {contents:?}: {stderr}"
                );
                assert!(String::from_utf8(output.stdout)?.contains("needle"));
                assert!(stderr.is_empty(), "{args:?}: {stderr}");
            }
            assert_eq!(fs::read_dir(&home)?.count(), 0);
            if let Some(contents) = contents {
                assert_eq!(fs::read_to_string(&config)?, contents);
                assert_eq!(fs::read_dir(&directory)?.count(), 1);
            } else {
                assert!(!directory.exists());
            }
        }
    }
    Ok(())
}
