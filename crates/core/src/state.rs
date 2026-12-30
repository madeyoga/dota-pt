use std::{
    fmt,
    time::{Duration, Instant},
};

use crate::gsi::Map;

/// Dota sends a heartbeat every 2 seconds even when nothing changes, so a
/// longer silence means the game closed or lost its connection.
const STALE_AFTER: Duration = Duration::from_secs(6);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchClock {
    pub seconds: i32,
    pub paused: bool,
}

impl MatchClock {
    fn from_map(map: &Map) -> Option<Self> {
        // The clock also ticks during the draft, where it is not the match time.
        let playing = matches!(
            map.game_state.as_str(),
            "DOTA_GAMERULES_STATE_PRE_GAME" | "DOTA_GAMERULES_STATE_GAME_IN_PROGRESS"
        );
        playing.then_some(Self { seconds: map.clock_time?, paused: map.paused })
    }
}

impl fmt::Display for MatchClock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.seconds < 0 { "-" } else { "" };
        let total = self.seconds.unsigned_abs();
        write!(f, "{sign}{}:{:02}", total / 60, total % 60)
    }
}

/// What the app can say about the match right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Dota is not sending updates, or none were accepted.
    NoData,
    /// Dota is sending updates, but no match clock is running.
    NoMatch,
    Playing(MatchClock),
}

#[derive(Debug, Default)]
pub struct MatchState {
    latest: Option<(Instant, Option<MatchClock>)>,
}

impl MatchState {
    pub fn update(&mut self, map: Option<&Map>, now: Instant) {
        self.latest = Some((now, map.and_then(MatchClock::from_map)));
    }

    pub fn status(&self, now: Instant) -> Status {
        match self.latest {
            Some((at, clock)) if now.saturating_duration_since(at) <= STALE_AFTER => {
                clock.map_or(Status::NoMatch, Status::Playing)
            }
            _ => Status::NoData,
        }
    }
}
