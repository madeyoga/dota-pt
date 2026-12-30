use std::{
    io::Read,
    net::{Ipv4Addr, SocketAddr},
    sync::{Arc, Mutex, PoisonError},
    thread,
    time::Instant,
};

use anyhow::{Result, anyhow};
use tiny_http::{Method, Request, Response, Server};

use crate::{config::GsiConfig, gsi::Payload, state::MatchState};

/// Far above any real update, so a bad client cannot use up memory.
const MAX_BODY: u64 = 1024 * 1024;

pub type SharedState = Arc<Mutex<MatchState>>;

/// Starts receiving updates on a background thread. Listens on this computer
/// only. Port 0 picks a free port; the bound address is returned.
pub fn spawn(config: GsiConfig, state: SharedState) -> Result<SocketAddr> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, config.port));
    let server =
        Server::http(address).map_err(|e| anyhow!("could not listen on {address}: {e}"))?;
    let bound =
        server.server_addr().to_ip().ok_or_else(|| anyhow!("listener has no IP address"))?;
    thread::Builder::new().name("gsi-listener".into()).spawn(move || {
        let mut last_report = String::new();
        for mut request in server.incoming_requests() {
            let (status, report) = handle(&mut request, &config.token, &state);
            // Updates arrive many times a second, so report only changes.
            if report != last_report {
                println!("{report}");
                last_report = report;
            }
            // Dota ignores the reply; a dropped connection is not our problem.
            let _ = request.respond(Response::empty(status));
        }
    })?;
    Ok(bound)
}

/// Returns the HTTP status and a line for the terminal.
fn handle(request: &mut Request, token: &str, state: &SharedState) -> (u16, String) {
    if *request.method() != Method::Post {
        return (405, format!("Ignored a {} request, which is not from Dota", request.method()));
    }
    let mut body = Vec::new();
    if let Err(error) = request.as_reader().take(MAX_BODY + 1).read_to_end(&mut body) {
        return (400, format!("Could not receive an update: {error}"));
    }
    if body.len() as u64 > MAX_BODY {
        return (413, "Rejected an update: too large".into());
    }
    let payload = match serde_json::from_slice::<Payload>(&body) {
        Ok(payload) => payload,
        Err(error) => return (400, format!("Rejected an update: unreadable ({error})")),
    };
    if payload.auth.and_then(|auth| auth.token).as_deref() != Some(token) {
        let hint = "copy the GSI file into Dota again and restart Dota";
        return (401, format!("Rejected an update: wrong token, {hint}"));
    }
    let map = payload.map.as_ref();
    state.lock().unwrap_or_else(PoisonError::into_inner).update(map, Instant::now());
    let game_state = map.map_or("in the menus", |map| map.game_state.as_str());
    (200, format!("Receiving updates from Dota: {game_state}"))
}
