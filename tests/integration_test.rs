use md5::{Digest, Md5};

use heroprotocol::{
    EventFilter, ReplayArchive, ATTRIBUTES_EVENTS, DETAILS, FILES, GAME_EVENTS, HEADER, INITDATA,
    MESSAGE_EVENTS, TRACKER_EVENTS,
};

const REPLAY_PATH: &str = "test/replays/towers-of-doom.StormReplay";

fn md5_hex(bytes: &[u8]) -> String {
    let mut hasher = Md5::new();
    hasher.update(bytes);
    let result = hasher.finalize();
    result.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn test_all_files() {
    let archive = ReplayArchive::open(REPLAY_PATH).expect("open replay");
    for &part in FILES {
        archive.get(part).unwrap_or_else(|e| panic!("failed {part}: {e}"));
    }
}

#[test]
fn test_header() {
    let archive = ReplayArchive::open(REPLAY_PATH).unwrap();
    let val = archive.get(HEADER).unwrap();
    let json = serde_json::to_string(&val).unwrap();
    assert_eq!(md5_hex(json.as_bytes()), "b8567cf64808cc62f87a73a65e4da3f0");
}

#[test]
fn test_replay_details() {
    let archive = ReplayArchive::open(REPLAY_PATH).unwrap();
    let val = archive.get(DETAILS).unwrap();
    // Rust preserves the exact 64-bit m_timeUTC (131765264972519794), whereas JS Number
    // loses precision above 2^53 - 1 (rounding to 131765264972519790).
    assert_eq!(
        val.get("m_timeUTC").and_then(|v| v.as_u64()),
        Some(131765264972519794)
    );
    let json = serde_json::to_string(&val).unwrap();
    assert_eq!(md5_hex(json.as_bytes()), "5df098040ef7196c24e97b0a99983041");
}

#[test]
fn test_replay_initdata() {
    let archive = ReplayArchive::open(REPLAY_PATH).unwrap();
    let val = archive.get(INITDATA).unwrap();
    // Rust decodes all 4 bytes of _fourcc fields (unlike JS decoders.js:120 which
    // omitted the offset argument in buff.writeUInt8).
    let json = serde_json::to_string(&val).unwrap();
    assert_eq!(md5_hex(json.as_bytes()), "7e7eef9992bca6b0203874d723b05ee7");
}

#[test]
fn test_replay_game_events() {
    let archive = ReplayArchive::open(REPLAY_PATH).unwrap();
    let val = archive.get(GAME_EVENTS).unwrap();
    let json = serde_json::to_string(&val).unwrap();
    assert_eq!(md5_hex(json.as_bytes()), "e73e83c0daba8189deccb89010d58372");
}

#[test]
fn test_replay_message_events() {
    let archive = ReplayArchive::open(REPLAY_PATH).unwrap();
    let val = archive.get(MESSAGE_EVENTS).unwrap();
    let json = serde_json::to_string(&val).unwrap();
    assert_eq!(md5_hex(json.as_bytes()), "4ac34f76e04589745a654ac0992eae47");
}

#[test]
fn test_replay_tracker_events() {
    let archive = ReplayArchive::open(REPLAY_PATH).unwrap();
    let val = archive.get(TRACKER_EVENTS).unwrap();
    let json = serde_json::to_string(&val).unwrap();
    assert_eq!(md5_hex(json.as_bytes()), "5f274a9ea723843d8335fed741c03f2b");
}

#[test]
fn test_replay_attributes_events() {
    let archive = ReplayArchive::open(REPLAY_PATH).unwrap();
    let val = archive.get(ATTRIBUTES_EVENTS).unwrap();
    let json = serde_json::to_string(&val).unwrap();
    assert_eq!(md5_hex(json.as_bytes()), "08039edd8ccafc62d272f9decfdc3d59");
}

#[test]
fn test_replay_server_battlelobby() {
    let archive = ReplayArchive::open(REPLAY_PATH).unwrap();
    let bytes = archive.read_raw("replay.server.battlelobby").unwrap();
    assert_eq!(md5_hex(&bytes), "80ddc671b40d3208037ce3e77bf57d2a");
}

#[test]
fn test_filtered_game_events() {
    let archive = ReplayArchive::open(REPLAY_PATH).unwrap();
    let all = archive.get(GAME_EVENTS).unwrap();
    let all_arr = all.as_array().unwrap();
    let expected_cmds: Vec<_> = all_arr
        .iter()
        .filter(|e| e["_eventid"] == 27)
        .cloned()
        .collect();

    let filter = EventFilter {
        names: None,
        ids: Some(&[27]),
    };
    let filtered = archive.get_filtered(GAME_EVENTS, Some(&filter)).unwrap();
    assert_eq!(filtered.as_array().unwrap(), expected_cmds.as_slice());
}
