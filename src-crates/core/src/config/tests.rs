use std::fs;
use std::path::PathBuf;

use anyhow::Result;
use serde_json::{Value, json};
use tempfile::tempdir;

use crate::config::{AppConfig, ConfigError, merge};
use crate::indexing::{Index, Space};

#[test]
fn roundtrips_json_and_yaml() -> Result<()> {
    let omitted: AppConfig = serde_json::from_str("{}")?;
    assert_eq!(omitted.server.port, 9876);
    assert!(omitted.server.interfaces.is_none());
    assert!(omitted.server.host_address.is_none());
    let config = AppConfig {
        schema: Some("./config.schema.json".into()),
        server: crate::config::ServerConfig {
            interfaces: Some(vec!["localhost".into(), "::1".into()]),
            port: 0,
            host_address: Some("https://reader.example:9443".into()),
        },
        index: Index {
            spaces: vec![Space {
                name: "notes".into(),
                path: PathBuf::from("notes"),
                ..Default::default()
            }],
            ..Default::default()
        },
    };
    let json = serde_json::to_string(&config)?;
    let yaml = serde_saphyr::to_string(&config)?;
    let from_json: AppConfig = serde_json::from_str(&json)?;
    let from_yaml: AppConfig = serde_saphyr::from_str(&yaml)?;
    for restored in [from_json, from_yaml] {
        assert_eq!(restored.schema.as_deref(), Some("./config.schema.json"));
        assert_eq!(restored.server.interfaces, config.server.interfaces);
        assert_eq!(restored.server.port, 0);
        assert_eq!(restored.server.host_address, config.server.host_address);
        assert_eq!(restored.index.spaces.len(), 1);
        assert_eq!(restored.index.spaces[0].path, PathBuf::from("notes"));
    }
    Ok(())
}

#[test]
fn merges_files_in_filename_order() -> Result<()> {
    let directory = tempdir()?;
    fs::write(
        directory
            .path()
            .join(format!("z.{}.yaml", crate::PACKAGE_NAME)),
        "index:\n  spaces:\n    - name: last\n      path: last\n",
    )?;
    fs::write(
        directory
            .path()
            .join(format!("a.{}.json", crate::PACKAGE_NAME)),
        r#"{"index":{"spaces":[{"name":"first","path":"first"}]}}"#,
    )?;
    fs::write(directory.path().join("unrelated.yaml"), "invalid: [")?;
    let config = AppConfig::load_dir(directory.path())?
        .expect("matching configuration exists");
    let paths: Vec<_> = config
        .index
        .spaces
        .into_iter()
        .map(|space| space.path)
        .collect();
    assert_eq!(paths, vec![PathBuf::from("first"), PathBuf::from("last")]);
    Ok(())
}

#[test]
fn rejects_conflicting_leaves() -> Result<()> {
    let directory = tempdir()?;
    for name in ["a", "b"] {
        fs::write(
            directory
                .path()
                .join(format!("{name}.{}.yaml", crate::PACKAGE_NAME)),
            format!("$schema: ./{name}.schema.json\n"),
        )?;
    }
    let result = AppConfig::load_dir(directory.path());
    assert!(matches!(result, Err(ConfigError::Duplicate { key, path })
        if key == "$schema" && path.ends_with(format!("b.{}.yaml", crate::PACKAGE_NAME))));
    Ok(())
}

#[test]
fn identical_settings_conflict_but_editor_references_do_not() -> Result<()> {
    let file = PathBuf::from("config.json");
    let mut setting = json!({"path": "notes"});
    assert!(
        matches!(merge(&mut setting, json!({"path": "notes"}), "", &file),
        Err(ConfigError::Duplicate { key, .. }) if key == "path")
    );
    let mut metadata = json!({"$schema": "./config.schema.json"});
    merge(
        &mut metadata,
        json!({"$schema": "./config.schema.json"}),
        "",
        &file,
    )?;
    Ok(())
}

#[test]
fn ignores_nulls_inside_mappings() -> Result<()> {
    let directory = tempdir()?;
    fs::write(
        directory
            .path()
            .join(format!("a.{}.yaml", crate::PACKAGE_NAME)),
        "index:\n  spaces:\n    - name: notes\n      path: notes\n",
    )?;
    fs::write(
        directory
            .path()
            .join(format!("b.{}.json", crate::PACKAGE_NAME)),
        r#"{"index":null}"#,
    )?;
    let config = AppConfig::load_dir(directory.path())?
        .expect("matching configuration exists");
    assert_eq!(config.index.spaces[0].path, PathBuf::from("notes"));
    Ok(())
}

#[test]
fn rejects_invalid_documents() -> Result<()> {
    let directory = tempdir()?;
    let path = directory
        .path()
        .join(format!("config.{}.yaml", crate::PACKAGE_NAME));
    for content in [
        "",
        "null",
        "[]",
        "index: [",
        "unexpected: true",
        "index:\n  spaces:\n    - {}",
    ] {
        fs::write(&path, content)?;
        assert!(
            AppConfig::load_dir(directory.path()).is_err(),
            "accepted {content:?}"
        );
    }
    Ok(())
}

#[test]
fn missing_or_empty_directory_returns_none() -> Result<()> {
    let directory = tempdir()?;
    assert!(AppConfig::load_dir(directory.path())?.is_none());
    assert!(AppConfig::load_dir(&directory.path().join("missing"))?.is_none());
    let defaults: AppConfig = serde_json::from_str("{}")?;
    assert!(defaults.index.spaces.is_empty());
    Ok(())
}

#[test]
fn schema_describes_nested_types() -> Result<()> {
    let schema: Value = serde_json::from_str(&AppConfig::schema_json()?)?;
    assert_eq!(
        schema["properties"]["index"]["$ref"],
        json!("#/$defs/Index")
    );
    assert_eq!(
        schema["$defs"]["Index"]["properties"]["spaces"]["items"]["$ref"],
        json!("#/$defs/Space")
    );
    assert_eq!(
        schema["$defs"]["Space"]["properties"]["path"]["type"],
        json!("string")
    );
    assert_eq!(schema["additionalProperties"], json!(false));
    assert_eq!(
        schema["$defs"]["Space"]["required"],
        json!(["name", "path"])
    );
    Ok(())
}
