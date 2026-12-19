//! Startup configuration discovery and initialization.

use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};

use akuna_core::config::AppConfig;
use akuna_core::indexing::Space;
use anyhow::{Context, Result, bail};

use crate::APP_NAME;

/// Loads project or user configuration, offering to create it when absent.
pub(crate) fn load() -> Result<AppConfig> {
    let start = std::env::current_dir()
        .context("Could not determine the working directory")?;
    let directory_name = format!(".{APP_NAME}");
    let user =
        dirs::home_dir().map(|directory| directory.join(&directory_name));
    if let Some((config, directory)) = find(&start, user.as_deref())? {
        tracing::debug!(path = %directory.display(), "Loaded configuration");
        return resolve(config, &directory, user.as_deref());
    }

    let local = start.join(directory_name);
    if !io::stdin().is_terminal() || !io::stderr().is_terminal() {
        bail!(
            "No configuration found. Run interactively to choose a local or user configuration, \
             or create a *.{APP_NAME}.yaml or *.{APP_NAME}.json file in {}.",
            local.display()
        );
    }
    let directory = choose(
        &local,
        user.as_deref(),
        &mut io::stdin().lock(),
        &mut io::stderr().lock(),
    )?;
    let source = if directory == local {
        Path::new(".")
    } else {
        &start
    };
    create(&directory, source)?;
    let config = AppConfig::load_dir(&directory)?
        .context("Created configuration could not be loaded")?;
    resolve(config, &directory, user.as_deref())
}

fn resolve(
    mut config: AppConfig,
    directory: &Path,
    user: Option<&Path>,
) -> Result<AppConfig> {
    let is_user = user.is_some_and(|user| directory == user);
    let base = if is_user {
        dirs::home_dir().context("User home directory is unavailable")?
    } else {
        directory
            .parent()
            .context("Project configuration has no parent directory")?
            .to_path_buf()
    };
    let data = if is_user {
        dirs::data_local_dir()
            .context("User application data directory is unavailable")?
            .join(APP_NAME)
            .join("index")
    } else {
        directory.join("data")
    };
    config
        .index
        .resolve_paths(&base, &data)
        .context("Could not resolve index paths")?;
    Ok(config)
}

fn find(
    start: &Path,
    user: Option<&Path>,
) -> Result<Option<(AppConfig, PathBuf)>> {
    for ancestor in start.ancestors() {
        let directory = ancestor.join(format!(".{APP_NAME}"));
        if let Some(config) = AppConfig::load_dir(&directory)? {
            return Ok(Some((config, directory)));
        }
    }
    if let Some(directory) = user
        && let Some(config) = AppConfig::load_dir(directory)?
    {
        return Ok(Some((config, directory.to_path_buf())));
    }
    Ok(None)
}

fn choose(
    local: &Path,
    user: Option<&Path>,
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> Result<PathBuf> {
    let source = local
        .parent()
        .context("Local configuration has no parent")?;
    writeln!(
        output,
        "No configuration found. Create a project Space for {}?",
        source.display()
    )?;
    writeln!(output, "  1) Local: {}", local.display())?;
    if let Some(user) = user {
        writeln!(output, "  2) User:  {}", user.display())?;
    }
    write!(output, "  3) Cancel\nChoice [3]: ")?;
    output.flush()?;
    let mut answer = String::new();
    input.read_line(&mut answer)?;
    match answer.trim() {
        "1" | "local" => Ok(local.to_path_buf()),
        "2" | "user" => user
            .map(Path::to_path_buf)
            .context("User configuration directory is unavailable"),
        "" | "3" | "cancel" => bail!("Configuration creation cancelled"),
        _ => bail!("Invalid choice; select local, user, or cancel"),
    }
}

fn create(directory: &Path, source: &Path) -> Result<()> {
    let mut config = AppConfig::default();
    config.index.spaces.push(Space {
        name: "project".into(),
        path: source.to_owned(),
        ..Space::default()
    });
    let schema = AppConfig::schema_json()?;
    let yaml = serde_saphyr::to_string(&config)
        .context("Could not serialize default configuration")?;
    let contents = format!(
        "# yaml-language-server: $schema=./config.schema.json\n\n{yaml}"
    );
    fs::create_dir_all(directory).with_context(|| {
        format!(
            "Could not create configuration directory {}",
            directory.display()
        )
    })?;
    let schema_path = directory.join("config.schema.json");
    write_new(&schema_path, &schema)?;
    if let Err(error) = write_new(
        &directory.join(format!("config.{APP_NAME}.yaml")),
        &contents,
    ) {
        fs::remove_file(&schema_path)
            .context("Could not remove unused configuration schema")?;
        return Err(error);
    }
    Ok(())
}

fn write_new(path: &Path, contents: &str) -> Result<()> {
    let mut file =
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .with_context(|| format!("Could not create {}", path.display()))?;
    if let Err(error) = file.write_all(contents.as_bytes()) {
        drop(file);
        fs::remove_file(path).with_context(|| {
            format!("Could not remove incomplete file {}", path.display())
        })?;
        return Err(error)
            .with_context(|| format!("Could not write {}", path.display()));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
