//! Shared application configuration.
//!
//! ```
//! use std::sync::Arc;
//!
//! use akuna_core::config::AppConfig;
//!
//! let config = Arc::new(AppConfig::default());
//! ```

mod error;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::indexing::Index;

pub use crate::config::error::ConfigError;

/// Configuration shared for the lifetime of an application.
#[derive(Debug, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct AppConfig {
    /// Optional JSON Schema reference for config-aware editors.
    #[serde(rename = "$schema", skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    /// Index configuration.
    pub index: Index,
    /// HTTP and MCP listener configuration.
    pub server: ServerConfig,
}

/// Network settings for the embedded HTTP and MCP host.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ServerConfig {
    /// Bind IPs or hostnames. Omit to select listeners for the environment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interfaces: Option<Vec<String>>,
    /// One TCP port for all listeners. Zero requests an available port.
    pub port: u16,
    /// External HTTP or HTTPS origin advertised to clients.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_address: Option<String>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            interfaces: None,
            port: 9876,
            host_address: None,
        }
    }
}

impl AppConfig {
    /// Loads and merges matching JSON/YAML files in a directory.
    ///
    /// Files are merged in filename order.
    /// Lists append; duplicate non-null leaf values are errors.
    /// Identical editor schema references may appear in multiple files.
    /// Missing directories or directories without matching files return `None`.
    pub fn load_dir(directory: &Path) -> Result<Option<Self>, ConfigError> {
        let entries = match fs::read_dir(directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(None);
            }
            Err(source) => {
                return Err(ConfigError::Io {
                    path: directory.to_path_buf(),
                    source,
                });
            }
        };
        let yaml_suffix = format!(".{}.yaml", crate::PACKAGE_NAME);
        let json_suffix = format!(".{}.json", crate::PACKAGE_NAME);
        let mut files = Vec::new();
        for entry in entries {
            let path = entry
                .map_err(|source| ConfigError::Io {
                    path: directory.to_path_buf(),
                    source,
                })?
                .path();
            if !path.file_name().and_then(|name| name.to_str()).is_some_and(
                |name| {
                    name.ends_with(&yaml_suffix) || name.ends_with(&json_suffix)
                },
            ) {
                continue;
            }
            let metadata =
                fs::metadata(&path).map_err(|source| ConfigError::Io {
                    path: path.clone(),
                    source,
                })?;
            if metadata.is_file() {
                files.push(path);
            }
        }
        if files.is_empty() {
            return Ok(None);
        }
        files.sort();

        let mut merged = Value::Object(Default::default());
        for file in files {
            let content = fs::read_to_string(&file).map_err(|source| {
                ConfigError::Io {
                    path: file.clone(),
                    source,
                }
            })?;
            let value: Value = if file
                .extension()
                .is_some_and(|extension| extension == "json")
            {
                serde_json::from_str(&content).map_err(|source| {
                    ConfigError::Json {
                        path: file.clone(),
                        source,
                    }
                })?
            } else {
                serde_saphyr::from_str(&content).map_err(|source| {
                    ConfigError::Yaml {
                        path: file.clone(),
                        source: Box::new(source),
                    }
                })?
            };
            if !value.is_object() {
                return Err(ConfigError::Root { path: file });
            }
            merge(&mut merged, value, "", &file)?;
        }
        serde_json::from_value(merged)
            .map(Some)
            .map_err(ConfigError::Deserialize)
    }

    /// Generates a standalone JSON Schema for this configuration.
    pub fn schema_json() -> Result<String, ConfigError> {
        serde_json::to_string_pretty(&schemars::schema_for!(Self))
            .map_err(ConfigError::Serialize)
    }
}

fn merge(
    base: &mut Value,
    incoming: Value,
    key: &str,
    file: &Path,
) -> Result<(), ConfigError> {
    if incoming.is_null() {
        return Ok(());
    }
    if base.is_null() {
        *base = incoming;
        return Ok(());
    }
    // Each JSON fragment can reference the same editor schema without redefining a setting.
    if key == "$schema" && base == &incoming {
        return Ok(());
    }
    match (base, incoming) {
        (Value::Object(base), Value::Object(incoming)) => {
            for (name, value) in incoming {
                let child = if key.is_empty() {
                    name.clone()
                } else {
                    format!("{key}.{name}")
                };
                merge(
                    base.entry(name).or_insert(Value::Null),
                    value,
                    &child,
                    file,
                )?;
            }
            Ok(())
        }
        (Value::Array(base), Value::Array(incoming)) => {
            base.extend(incoming);
            Ok(())
        }
        _ => Err(ConfigError::Duplicate {
            key: if key.is_empty() {
                "<root>".into()
            } else {
                key.into()
            },
            path: PathBuf::from(file),
        }),
    }
}

#[cfg(test)]
mod tests;
