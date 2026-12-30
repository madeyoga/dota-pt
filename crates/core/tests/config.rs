use std::{fs, path::PathBuf};

use dota_pt_core::config::Config;

fn temp_file(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    dir.join("config.toml")
}

#[test]
fn first_run_creates_settings_that_later_runs_reuse() {
    let path = temp_file("first-run");
    let first = Config::load_or_create(&path).unwrap();
    assert_eq!(first.gsi.token.len(), 32);
    assert_eq!(Config::load_or_create(&path).unwrap(), first);
    assert!(first.gsi_file().contains(&format!(r#""token" "{}""#, first.gsi.token)));
}

#[test]
fn rejects_an_empty_or_unquotable_token() {
    let path = temp_file("bad-token");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    for token in ["", r#"a\"b"#] {
        fs::write(&path, format!("[gsi]\nport = 1\ntoken = \"{token}\"\n")).unwrap();
        assert!(Config::load_or_create(&path).is_err());
    }
}
