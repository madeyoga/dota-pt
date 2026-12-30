use std::{fmt::Write as _, fs, io::ErrorKind, path::Path};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub gsi: GsiConfig,
    #[serde(default)]
    pub overlay: OverlayConfig,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GsiConfig {
    pub port: u16,
    /// Shared secret Dota sends with every update.
    pub token: String,
}

/// Overlay position, in logical pixels from the top left of the main display.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct OverlayConfig {
    pub x: f32,
    pub y: f32,
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self { x: 24.0, y: 120.0 }
    }
}

impl Config {
    /// Reads the settings file, creating it with a fresh token on first run.
    pub fn load_or_create(path: &Path) -> Result<Self> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                let config = Self {
                    gsi: GsiConfig { port: 47474, token: new_token()? },
                    overlay: OverlayConfig::default(),
                };
                if let Some(dir) = path.parent() {
                    fs::create_dir_all(dir)
                        .with_context(|| format!("could not create {}", dir.display()))?;
                }
                fs::write(path, toml::to_string(&config)?)
                    .with_context(|| format!("could not write {}", path.display()))?;
                return Ok(config);
            }
            Err(error) => {
                return Err(error).with_context(|| format!("could not read {}", path.display()));
            }
        };
        let config: Self = toml::from_str(&text)
            .with_context(|| format!("invalid settings in {}", path.display()))?;
        // The token is pasted into a quoted Valve config string, and an empty
        // one would accept updates from anything on this computer.
        ensure!(
            !config.gsi.token.is_empty()
                && config.gsi.token.bytes().all(|b| b.is_ascii_alphanumeric()),
            "gsi.token in {} must be letters and digits only, and not empty",
            path.display()
        );
        Ok(config)
    }

    /// The file Dota reads to learn where to send updates. It asks only for the
    /// sections the app uses.
    pub fn gsi_file(&self) -> String {
        format!(
            r#""dota-pt"
{{
    "uri"       "http://127.0.0.1:{port}/"
    "timeout"   "5.0"
    "buffer"    "0.1"
    "throttle"  "0.1"
    "heartbeat" "2.0"
    "auth"
    {{
        "token" "{token}"
    }}
    "data"
    {{
        "provider" "1"
        "map"      "1"
    }}
}}
"#,
            port = self.gsi.port,
            token = self.gsi.token
        )
    }
}

fn new_token() -> Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| anyhow::anyhow!("no system randomness: {e}"))?;
    let mut token = String::with_capacity(32);
    for byte in bytes {
        write!(token, "{byte:02x}")?;
    }
    Ok(token)
}
