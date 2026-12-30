//! Drives the listener over real HTTP, the way Dota does.

use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    time::{Duration, Instant},
};

use dota_pt_core::{
    config::GsiConfig,
    listener::{self, SharedState},
    state::{MatchClock, Status},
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

fn status(state: &SharedState) -> Status {
    state.lock().unwrap().status(Instant::now())
}

fn playing(seconds: i32, paused: bool) -> Status {
    Status::Playing(MatchClock { seconds, paused })
}

#[test]
fn follows_the_match_clock() {
    let (address, state) = start();
    assert_eq!(status(&state), Status::NoData);

    let before_horn = update("secret", "DOTA_GAMERULES_STATE_PRE_GAME", -90, false);
    assert_eq!(send(address, "POST", &before_horn), 200);
    assert_eq!(status(&state), playing(-90, false));

    assert_eq!(send(address, "POST", &update("secret", PLAYING, 605, true)), 200);
    assert_eq!(status(&state), playing(605, true));
}

#[test]
fn formats_the_clock_like_the_game() {
    let text = |seconds| MatchClock { seconds, paused: false }.to_string();
    assert_eq!([text(-90), text(-5), text(0), text(605)], ["-1:30", "-0:05", "0:00", "10:05"]);
}

#[test]
fn has_no_clock_outside_a_match() {
    let (address, state) = start();
    for body in [
        update("secret", "DOTA_GAMERULES_STATE_HERO_SELECTION", 20, false),
        r#"{"auth":{"token":"secret"}}"#.to_owned(),
    ] {
        send(address, "POST", &update("secret", PLAYING, 60, false));
        assert_eq!(status(&state), playing(60, false));
        assert_eq!(send(address, "POST", &body), 200);
        assert_eq!(status(&state), Status::NoMatch);
    }
}

#[test]
fn reports_no_data_when_updates_stop() {
    let (address, state) = start();
    send(address, "POST", &update("secret", PLAYING, 60, false));
    let later = Instant::now() + Duration::from_secs(30);
    assert_eq!(state.lock().unwrap().status(later), Status::NoData);
}

#[test]
fn rejects_bad_requests_without_changing_state() {
    let (address, state) = start();
    assert_eq!(send(address, "POST", &update("wrong", PLAYING, 60, false)), 401);
    assert_eq!(send(address, "POST", r#"{"map":null}"#), 401);
    assert_eq!(send(address, "POST", "not json"), 400);
    assert_eq!(send(address, "GET", ""), 405);
    assert_eq!(status(&state), Status::NoData);
}
