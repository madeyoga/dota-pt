//! Drives the listener over real HTTP, the way Dota does.

use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    time::{Duration, Instant},
};

use dota_pt_core::{
    config::GsiConfig,
    listener::{self, SharedState},
    state::MatchClock,
};

fn start() -> (SocketAddr, SharedState) {
    let state = SharedState::default();
    let config = GsiConfig { port: 0, token: "secret".into() };
    (listener::spawn(config, state.clone()).unwrap(), state)
}

fn send(address: SocketAddr, method: &str, body: &str) -> u16 {
    let mut stream = TcpStream::connect(address).unwrap();
    write!(
        stream,
        "{method} / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).unwrap();
    reply.split(' ').nth(1).unwrap().parse().unwrap()
}

fn update(token: &str, game_state: &str, clock_time: i32, paused: bool) -> String {
    format!(
        r#"{{"provider":{{"name":"Dota 2","appid":570}},
            "map":{{"matchid":"1","game_time":500,"clock_time":{clock_time},
                    "paused":{paused},"game_state":"{game_state}"}},
            "previously":{{"map":{{"clock_time":1}}}},
            "auth":{{"token":"{token}"}}}}"#
    )
}

const PLAYING: &str = "DOTA_GAMERULES_STATE_GAME_IN_PROGRESS";

fn clock(state: &SharedState) -> Option<MatchClock> {
    state.lock().unwrap().clock(Instant::now())
}

#[test]
fn follows_the_match_clock() {
    let (address, state) = start();
    assert_eq!(clock(&state), None);

    assert_eq!(
        send(address, "POST", &update("secret", "DOTA_GAMERULES_STATE_PRE_GAME", -90, false)),
        200
    );
    assert_eq!(clock(&state).unwrap().to_string(), "-1:30");

    assert_eq!(send(address, "POST", &update("secret", PLAYING, 605, true)), 200);
    assert_eq!(clock(&state), Some(MatchClock { seconds: 605, paused: true }));
    assert_eq!(clock(&state).unwrap().to_string(), "10:05");
}

#[test]
fn has_no_clock_outside_a_match() {
    let (address, state) = start();
    for body in [
        update("secret", "DOTA_GAMERULES_STATE_HERO_SELECTION", 20, false),
        r#"{"auth":{"token":"secret"}}"#.to_owned(),
    ] {
        send(address, "POST", &update("secret", PLAYING, 60, false));
        assert!(clock(&state).is_some());
        assert_eq!(send(address, "POST", &body), 200);
        assert_eq!(clock(&state), None);
    }
}

#[test]
fn drops_the_clock_when_updates_stop() {
    let (address, state) = start();
    send(address, "POST", &update("secret", PLAYING, 60, false));
    let later = Instant::now() + Duration::from_secs(30);
    assert_eq!(state.lock().unwrap().clock(later), None);
}

#[test]
fn rejects_bad_requests_without_changing_state() {
    let (address, state) = start();
    assert_eq!(send(address, "POST", &update("wrong", PLAYING, 60, false)), 401);
    assert_eq!(send(address, "POST", r#"{"map":null}"#), 401);
    assert_eq!(send(address, "POST", "not json"), 400);
    assert_eq!(send(address, "GET", ""), 405);
    assert_eq!(clock(&state), None);
}
