//! The parts of Dota's GSI payload that the app reads.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Payload {
    pub auth: Option<Auth>,
    /// Missing while the player is in the menus.
    pub map: Option<Map>,
}

#[derive(Debug, Deserialize)]
pub struct Auth {
    pub token: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Map {
    /// In-game clock in seconds. Negative before the horn.
    pub clock_time: Option<i32>,
    #[serde(default)]
    pub paused: bool,
    #[serde(default)]
    pub game_state: String,
}
