use std::fs;
use std::io::Cursor;
use std::path::Path;

use akuna_core::config::AppConfig;
use anyhow::Result;
use serde_json::Value;
use tempfile::tempdir;

use crate::APP_NAME;
use crate::config::{choose, create, find};

#[test]
fn walks_to_nearest_project_before_user() -> Result<()> {
    let root = tempdir()?;
    let project = root.path().join("project");
    let nested = project.join("nested");
    let start = nested.join("child");
    fs::create_dir_all(&start)?;
    let directory_name = format!(".{APP_NAME}");
    let user = root.path().join("user").join(&directory_name);
    create(&user, Path::new("."))?;
    let project_config = project.join(&directory_name);
    create(&project_config, Path::new("."))?;
    // An empty local config directory must not hide the nearest configured ancestor.
    fs::create_dir_all(start.join(&directory_name))?;
    let (_, found) =
        find(&start, Some(&user))?.expect("project configuration exists");
    assert_eq!(found, project_config);
    let nearer = nested.join(&directory_name);
    create(&nearer, Path::new("."))?;
    let (_, found) =
        find(&start, Some(&user))?.expect("nearer configuration exists");
    assert_eq!(found, nearer);
    Ok(())
}

#[test]
fn falls_back_to_user_but_not_past_invalid_project() -> Result<()> {
    let root = tempdir()?;
    let start = root.path().join("project");
    fs::create_dir(&start)?;
    let user = root.path().join("user");
    create(&user, Path::new("."))?;
    let (_, found) =
        find(&start, Some(&user))?.expect("user configuration exists");
    assert_eq!(found, user);
    let local = start.join(format!(".{APP_NAME}"));
    fs::create_dir(&local)?;
    fs::write(local.join(format!("bad.{APP_NAME}.yaml")), "index: [")?;
    assert!(find(&start, Some(&user)).is_err());
    Ok(())
}

#[test]
fn offers_both_locations_and_cancel() -> Result<()> {
    let root = tempdir()?;
    let local = root.path().join("local");
    let user = root.path().join("user");
    let mut output = Vec::new();
    assert_eq!(
        choose(&local, Some(&user), &mut Cursor::new("1\n"), &mut output)?,
        local
    );
    assert_eq!(
        choose(
            &local,
            Some(&user),
            &mut Cursor::new("2\n"),
            &mut Vec::new()
        )?,
        user
    );
    assert!(
        choose(&local, Some(&user), &mut Cursor::new("\n"), &mut Vec::new())
            .is_err()
    );
    assert!(
        choose(&local, None, &mut Cursor::new("2\n"), &mut Vec::new()).is_err()
    );
    let prompt = String::from_utf8(output)?;
    assert!(prompt.contains(&local.display().to_string()));
    assert!(prompt.contains(&user.display().to_string()));
    assert!(!local.exists());
    assert!(!user.exists());
    Ok(())
}

#[test]
fn creates_loadable_configuration_with_editor_schema() -> Result<()> {
    let root = tempdir()?;
    create(root.path(), Path::new("."))?;
    let path = root.path().join(format!("config.{APP_NAME}.yaml"));
    let contents = fs::read_to_string(&path)?;
    assert!(
        contents.starts_with(
            "# yaml-language-server: $schema=./config.schema.json\n"
        )
    );
    let schema: Value = serde_json::from_str(&fs::read_to_string(
        root.path().join("config.schema.json"),
    )?)?;
    assert!(schema["$defs"]["Space"].is_object());
    let config = AppConfig::load_dir(root.path())?
        .expect("created configuration exists");
    assert_eq!(config.index.spaces.len(), 1);
    assert_eq!(config.index.spaces[0].name, "project");
    assert_eq!(config.index.spaces[0].path, Path::new("."));
    Ok(())
}

#[test]
fn preserves_existing_schema_on_creation_failure() -> Result<()> {
    let root = tempdir()?;
    let schema = root.path().join("config.schema.json");
    fs::write(&schema, "existing schema")?;
    assert!(create(root.path(), Path::new(".")).is_err());
    assert_eq!(fs::read_to_string(schema)?, "existing schema");
    assert!(!root.path().join(format!("config.{APP_NAME}.yaml")).exists());
    Ok(())
}
