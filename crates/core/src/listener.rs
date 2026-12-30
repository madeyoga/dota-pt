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
        for mut request in server.incoming_requests() {
            let status = handle(&mut request, &config.token, &state);
            // Dota ignores the reply; a dropped connection is not our problem.
            let _ = request.respond(Response::empty(status));
        }
    })?;
    Ok(bound)
}

fn handle(request: &mut Request, token: &str, state: &SharedState) -> u16 {
    if *request.method() != Method::Post {
        return 405;
    }
    let mut body = Vec::new();
    if request.as_reader().take(MAX_BODY + 1).read_to_end(&mut body).is_err() {
        return 400;
    }
    if body.len() as u64 > MAX_BODY {
        return 413;
    }
    let Ok(payload) = serde_json::from_slice::<Payload>(&body) else {
        return 400;
    };
    if payload.auth.and_then(|auth| auth.token).as_deref() != Some(token) {
        return 401;
    }
    state
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .update(payload.map.as_ref(), Instant::now());
    200
}
