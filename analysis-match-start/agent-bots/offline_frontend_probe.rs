#[allow(dead_code)]
#[path = "C:/Users/Pablo/overprime-revival/server/src/json.rs"]
mod json;
#[allow(dead_code)]
#[path = "C:/Users/Pablo/overprime-revival/server/src/crypto.rs"]
mod crypto;
#[allow(dead_code)]
#[path = "C:/Users/Pablo/overprime-revival/server/src/rooms.rs"]
mod rooms;

#[allow(dead_code)]
mod overprime {
    include!("C:/Users/Pablo/overprime-revival/server/src/overprime.rs");

    pub fn dispatch(
        packet: &str,
        response_dir: &Path,
        rooms: &RoomService,
    ) -> Result<RoomOutcome, String> {
        response_for(
            packet,
            SocketAddr::from(([127, 0, 0, 1], 19001)),
            SocketAddr::from(([127, 0, 0, 1], 7777)),
            Some(response_dir),
            "offline-vs-ai-probe",
            rooms,
        )
    }
}

use json::JsonValue;
use rooms::RoomService;
use std::path::Path;

const RESPONSE_DIR: &str = "C:/Users/Pablo/overprime-revival/server/responses-auto-join";
const MM_REQUEST: &str = r#"{"Protocol":"mm_request","is_rank":false,"num_players":5,"map":"LV_Agolith_P","region":"Local","extend":false,"matchingType":"3","language_code":"es-419","sound_language_code":"es-419"}"#;

fn send(rooms: &RoomService, packet: &str) -> Vec<String> {
    overprime::dispatch(packet, Path::new(RESPONSE_DIR), rooms)
        .expect("dispatch must succeed")
        .responses
}

fn maps(lobby: &JsonValue) -> &Vec<JsonValue> {
    match lobby
        .get("matchmaking_setting")
        .and_then(|value| value.get("maps"))
    {
        Some(JsonValue::Array(values)) => values,
        _ => panic!("matchmaking_setting.maps must be an array"),
    }
}

fn lookup_map<'a>(lobby: &'a JsonValue, key: &str, match_type: i64) -> Option<&'a JsonValue> {
    maps(lobby).iter().find(|entry| {
        entry.get("key").and_then(JsonValue::as_str) == Some(key)
            && entry.get("match_type").and_then(JsonValue::as_i64) == Some(match_type)
    })
}

fn selectable(entry: &JsonValue, num_players: i64) -> bool {
    let allowed = match entry.get("numplayers") {
        Some(JsonValue::Array(values)) => values
            .iter()
            .any(|value| value.as_i64() == Some(num_players)),
        _ => false,
    };
    allowed
        && entry.get("use").and_then(JsonValue::as_bool) == Some(true)
        && entry.get("lock").and_then(JsonValue::as_bool) == Some(false)
}

fn encrypted_roundtrip(logical: &str) {
    let encoded = overprime::encode_session_frame(
        logical,
        &overprime::SESSION_KEY,
        &overprime::SESSION_IV,
    );
    let mut buffer = encoded;
    let frame = overprime::next_frame(&mut buffer).expect("one delimited session frame");
    assert!(buffer.is_empty());
    let decoded = overprime::decode_session_frame(
        &frame,
        &overprime::SESSION_KEY,
        &overprime::SESSION_IV,
    )
    .expect("session frame must decrypt");
    assert_eq!(decoded, logical);
}

fn main() {
    let candidates_text = std::fs::read_to_string(
        "C:/Users/Pablo/overprime-revival/analysis-match-start/agent-bots/candidatos-vs-ai.json",
    )
    .expect("candidate JSON must be readable");
    let candidates = json::parse(&candidates_text).expect("candidate JSON must parse");
    let matched = candidates
        .get("protocol_shaped_mm_matched_candidate")
        .and_then(|value| value.get("mm_matched"))
        .expect("mm_matched candidate");
    assert_eq!(matched.get("matchingType").and_then(JsonValue::as_i64), Some(3));
    println!("candidates_json\tparser=server_json\tmm_matched_matchingType=3\tpass");

    let empty = json::parse(r#"{"Protocol":"lobby_response","matchmaking_setting":{"maps":[]}}"#)
        .expect("empty baseline JSON");
    assert!(lookup_map(&empty, "LV_Agolith_P", 3).is_none());
    println!("baseline_empty_maps\tlookup=none\tmm_request_send_gate=false\tpass");

    let rejected = json::parse(
        r#"{"Protocol":"lobby_response","matchmaking_setting":{"maps":[{"key":"LV_Agolith_P","use":false,"lock":false,"numplayers":[5],"match_type":3}]}}"#,
    )
    .expect("rejected candidate JSON");
    let rejected_entry = lookup_map(&rejected, "LV_Agolith_P", 3).expect("lookup still finds key/type");
    assert!(!selectable(rejected_entry, 5));
    println!("use_false\tlookup=found\tmap_selector=false\tpass");

    let rooms = RoomService::new();
    let lobby_responses = send(&rooms, r#"{"Protocol":"lobby_request"}"#);
    assert_eq!(lobby_responses.len(), 1);
    let lobby = json::parse(&lobby_responses[0]).expect("lobby response must parse");
    let entry = lookup_map(&lobby, "LV_Agolith_P", 3).expect("VS_AI map entry");
    assert!(selectable(entry, 5));
    assert_eq!(maps(&lobby).len(), 1);
    println!("active_lobby\tkey=LV_Agolith_P\tmatch_type=3\tnumplayers=5\tuse=true\tlock=false\tpass");

    let request = json::parse(MM_REQUEST).expect("mm_request must parse");
    assert!(request.get("pid").is_none());
    assert_eq!(request.get("matchingType").and_then(JsonValue::as_str), Some("3"));
    assert_eq!(request.get("num_players").and_then(JsonValue::as_i64), Some(5));
    assert_eq!(request.get("map").and_then(JsonValue::as_str), Some("LV_Agolith_P"));
    encrypted_roundtrip(MM_REQUEST);
    println!("mm_request\tmatchingType=string:3\tnum_players=5\tmap=LV_Agolith_P\tpid=absent\tencrypted_roundtrip=pass");

    let start_responses = send(&rooms, MM_REQUEST);
    assert_eq!(start_responses.len(), 1);
    let start = json::parse(&start_responses[0]).expect("start response must parse");
    assert_eq!(start.get("Protocol").and_then(JsonValue::as_str), Some("custom_ls_gameStart_Not"));
    assert_eq!(start.get("UseDediServer").and_then(JsonValue::as_bool), Some(true));
    let force_join = start.get("force_join").expect("force_join");
    assert_eq!(force_join.get("ip").and_then(JsonValue::as_str), Some("127.0.0.1"));
    assert_eq!(force_join.get("port").and_then(JsonValue::as_i64), Some(7777));
    assert_eq!(force_join.get("match_type").and_then(JsonValue::as_i64), Some(3));
    encrypted_roundtrip(&lobby_responses[0]);
    encrypted_roundtrip(&start_responses[0]);
    println!("active_mm_response\tforce_join=127.0.0.1:7777\tmatch_type=3\tencrypted_roundtrip=pass");

    assert!(send(&rooms, r#"{"Protocol":"mm_request_extend_region","extend":false}"#).is_empty());
    assert!(send(&rooms, r#"{"Protocol":"join_game_mode_noserver","matching_type":4}"#).is_empty());
    assert!(send(&rooms, r#"{"Protocol":"join_game_mode_noserver","matching_type":6}"#).is_empty());
    println!("separate_routes\textend_region=silent\tpractice_4=silent\ttutorial_6=silent\tpass");
}
