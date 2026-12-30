mod overlay;

use std::fs;

use anyhow::{Context, Result, bail};
use dota_pt_core::{
    config::Config,
    listener::{self, SharedState},
};

const GSI_FILE: &str = "gamestate_integration_dota-pt.cfg";

fn main() -> Result<()> {
    if let Some(argument) = std::env::args().nth(1) {
        bail!("unknown argument: {argument}");
    }
    let dir = dirs::config_dir().context("no settings folder on this system")?.join("dota-pt");
    let config = Config::load_or_create(&dir.join("config.toml"))?;

    // Written next to the settings, never into the game folder: the player
    // decides whether to copy it there.
    let gsi_file = dir.join(GSI_FILE);
    fs::write(&gsi_file, config.gsi_file())
        .with_context(|| format!("could not write {}", gsi_file.display()))?;
    println!("Settings: {}", dir.join("config.toml").display());
    println!("GSI file to copy into Dota: {}", gsi_file.display());

    let state = SharedState::default();
    let address = listener::spawn(config.gsi, state.clone())?;
    println!("Listening for Dota on {address}");

    overlay::run(config.overlay, state)
}
