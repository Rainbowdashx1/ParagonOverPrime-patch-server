use crate::crypto::{
    aes_256_cbc_decrypt, aes_256_cbc_encrypt, base64_encode, derive_static_key_iv, snappy_compress,
    snappy_decompress,
};
use crate::json;
use crate::rooms::{self, RoomOutcome, RoomService, RoomSink};
use crate::unlocked_catalog;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

pub const DELIMITER: &[u8; 8] = b"@z#6*#4$";
pub const ESCAPED_DELIMITER: &str = "@7#u$t%4";
pub const SESSION_KEY: [u8; 32] = [
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
    0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f,
];
pub const SESSION_IV: [u8; 16] = [
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
];

pub const TUTORIAL_STATE_ALL_COMPLETE: i64 = 4;
const EMPTY_PARTY_INFO_RESPONSE: &str =
    r#"{"Protocol":"oneway","party_info":[],"party_guid":-1,"party_region":"Local"}"#;
static SKIP_TUTORIAL: AtomicBool = AtomicBool::new(false);

pub fn set_skip_tutorial(skip: bool) {
    SKIP_TUTORIAL.store(skip, Ordering::Relaxed);
}

struct SessionWriter {
    stream: TcpStream,
    sent_capture: File,
    packet_log: File,
}

struct SessionSink {
    writer: Mutex<SessionWriter>,
    key: [u8; 32],
    iv: [u8; 16],
    connected: AtomicBool,
}

impl SessionSink {
    fn new(stream: &TcpStream, sent_capture: File, packet_log: File) -> Result<Self, String> {
        let writer = SessionWriter {
            stream: stream.try_clone().map_err(|error| error.to_string())?,
            sent_capture,
            packet_log,
        };
        Ok(Self {
            writer: Mutex::new(writer),
            key: SESSION_KEY,
            iv: SESSION_IV,
            connected: AtomicBool::new(true),
        })
    }

    fn send_initial(&self, frame: &[u8]) -> Result<(), String> {
        let mut writer = self.lock()?;
        let writer = &mut *writer;
        write_frame(&mut writer.stream, &mut writer.sent_capture, frame)
    }

    fn log_incoming(&self, packet: &str) -> Result<(), String> {
        let mut writer = self.lock()?;
        writeln!(writer.packet_log, "in {}", json::quote(packet))
            .map_err(|error| error.to_string())?;
        writer.packet_log.flush().map_err(|error| error.to_string())
    }

    fn close(&self) {
        let _writer = self
            .writer
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.connected.store(false, Ordering::Release);
    }

    fn lock(&self) -> Result<MutexGuard<'_, SessionWriter>, String> {
        self.writer
            .lock()
            .map_err(|_| "session writer lock poisoned".to_string())
    }
}

impl RoomSink for SessionSink {
    fn send(&self, message: &str) -> Result<(), String> {
        if !self.connected.load(Ordering::Acquire) {
            return Err("session connection is closed".to_string());
        }
        let encoded = encode_session_frame(message, &self.key, &self.iv);
        let mut writer = self.lock()?;
        if !self.connected.load(Ordering::Acquire) {
            return Err("session connection is closed".to_string());
        }
        writeln!(writer.packet_log, "out {}", json::quote(message))
            .map_err(|error| error.to_string())?;
        writer
            .packet_log
            .flush()
            .map_err(|error| error.to_string())?;
        let writer = &mut *writer;
        write_frame(&mut writer.stream, &mut writer.sent_capture, &encoded)?;
        println!("Overprime sent {message}");
        Ok(())
    }
}

struct ConnectionCleanup {
    connection_id: String,
    sink: Arc<SessionSink>,
    rooms: &'static RoomService,
}

impl Drop for ConnectionCleanup {
    fn drop(&mut self) {
        self.sink.close();
        for push in self.rooms.disconnect(&self.connection_id) {
            if let Err(error) = push.send() {
                eprintln!(
                    "Overprime disconnect push to {} failed: {error}",
                    push.connection_id()
                );
            }
        }
    }
}

pub fn encode_initial_frame(json_text: &str) -> Vec<u8> {
    let escaped = json_text.replace(std::str::from_utf8(DELIMITER).unwrap(), ESCAPED_DELIMITER);
    let compressed = snappy_compress(escaped.as_bytes());
    let mut frame = xor_initial(compressed);
    frame.extend_from_slice(DELIMITER);
    frame
}

pub fn decode_initial_frame(frame: &[u8]) -> Result<String, String> {
    let compressed = xor_initial(frame.to_vec());
    let json_bytes = snappy_decompress(&compressed)?;
    let json_text = String::from_utf8(json_bytes).map_err(|error| error.to_string())?;
    Ok(json_text.replace(ESCAPED_DELIMITER, std::str::from_utf8(DELIMITER).unwrap()))
}

pub fn encode_session_frame(json_text: &str, key: &[u8; 32], iv: &[u8; 16]) -> Vec<u8> {
    let mut frame = aes_256_cbc_encrypt(key, iv, json_text.as_bytes());
    frame.extend_from_slice(DELIMITER);
    frame
}

pub fn decode_session_frame(frame: &[u8], key: &[u8; 32], iv: &[u8; 16]) -> Result<String, String> {
    let json_bytes = aes_256_cbc_decrypt(key, iv, frame)?;
    String::from_utf8(json_bytes).map_err(|error| error.to_string())
}

pub fn welcome_frame(key: &[u8; 32], iv: &[u8; 16]) -> Vec<u8> {
    let inner = format!(
        "{{\"type\":\"Rijndael\",\"key\":{},\"iv\":{}}}",
        json::quote(&base64_encode(key)),
        json::quote(&base64_encode(iv))
    );
    let (static_key, static_iv) = derive_static_key_iv();
    let encrypted = aes_256_cbc_encrypt(&static_key, &static_iv, inner.as_bytes());
    let outer = format!(
        "{{\"Protocol\":\"welcome\",\"param\":{}}}",
        json::quote(&base64_encode(&encrypted))
    );
    encode_initial_frame(&outer)
}

pub fn next_frame(buffer: &mut Vec<u8>) -> Option<Vec<u8>> {
    let position = buffer
        .windows(DELIMITER.len())
        .position(|window| window == DELIMITER)?;
    let end = position + DELIMITER.len();
    let frame = buffer[..position].to_vec();
    buffer.drain(..end);
    Some(frame)
}

pub fn serve_connection(
    stream: &mut TcpStream,
    capture_dir: &Path,
    stem: &str,
    advertise: SocketAddr,
    game_endpoint: SocketAddr,
    response_dir: Option<&Path>,
) -> Result<(), String> {
    fs::create_dir_all(capture_dir).map_err(|error| error.to_string())?;
    let mut received_capture = File::create(capture_dir.join(format!("{stem}-received.bin")))
        .map_err(|error| error.to_string())?;
    let sent_capture = File::create(capture_dir.join(format!("{stem}-sent.bin")))
        .map_err(|error| error.to_string())?;
    let packet_log = File::create(capture_dir.join(format!("{stem}-packets.jsonl")))
        .map_err(|error| error.to_string())?;
    let connection = Arc::new(SessionSink::new(stream, sent_capture, packet_log)?);
    let rooms = rooms::shared();
    rooms.register_connection(stem, connection.clone());
    let _cleanup = ConnectionCleanup {
        connection_id: stem.to_string(),
        sink: connection.clone(),
        rooms,
    };

    let welcome = welcome_frame(&SESSION_KEY, &SESSION_IV);
    connection.send_initial(&welcome)?;
    println!("Overprime welcome sent bytes={}", welcome.len());

    let mut buffer = Vec::new();
    let mut party_info_initialized = false;
    let mut my_profile_initialized = false;
    let mut read_buffer = [0_u8; 16 * 1024];
    stream
        .set_read_timeout(Some(std::time::Duration::from_millis(500)))
        .map_err(|error| error.to_string())?;
    loop {
        if let Some(outcome) = rooms.expire_matchmaking(stem) {
            for response in outcome.responses {
                connection.send(&response)?;
            }
        }
        let count = match stream.read(&mut read_buffer) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    || error.kind() == std::io::ErrorKind::TimedOut =>
            {
                continue;
            }
            Err(error) => return Err(error.to_string()),
        };
        received_capture
            .write_all(&read_buffer[..count])
            .map_err(|error| error.to_string())?;
        received_capture
            .flush()
            .map_err(|error| error.to_string())?;
        buffer.extend_from_slice(&read_buffer[..count]);

        while let Some(frame) = next_frame(&mut buffer) {
            let packet = match decode_session_frame(&frame, &SESSION_KEY, &SESSION_IV) {
                Ok(packet) => packet,
                Err(session_error) => match decode_initial_frame(&frame) {
                    Ok(packet) => {
                        println!("Overprime decoded initial-transport packet");
                        packet
                    }
                    Err(initial_error) => {
                        return Err(format!(
                            "cannot decode packet (session: {session_error}; initial: {initial_error})"
                        ));
                    }
                },
            };
            connection.log_incoming(&packet)?;
            println!("Overprime received {packet}");

            let mut outcome =
                response_for(&packet, advertise, game_endpoint, response_dir, stem, rooms)?;
            append_empty_party_info_once(&mut outcome, &mut party_info_initialized)?;
            append_my_profile_once(&mut outcome, &mut my_profile_initialized, stem, rooms)?;
            for response in outcome.responses {
                connection.send(&response)?;
            }
            for push in outcome.pushes {
                if let Err(error) = push.send() {
                    eprintln!("Overprime push to {} failed: {error}", push.connection_id());
                }
            }
        }
    }
    Ok(())
}

fn append_empty_party_info_once(
    outcome: &mut RoomOutcome,
    party_info_initialized: &mut bool,
) -> Result<(), String> {
    if *party_info_initialized {
        return Ok(());
    }
    let mut lobby_response_index = None;
    let mut has_authoritative_party = false;
    for (index, response) in outcome.responses.iter().enumerate() {
        let value = json::parse(response)?;
        if value.get("party_info").is_some() {
            has_authoritative_party = true;
        }
        if lobby_response_index.is_none()
            && value.get("Protocol").and_then(|value| value.as_str()) == Some("lobby_response")
        {
            lobby_response_index = Some(index);
        }
    }
    let Some(index) = lobby_response_index else {
        return Ok(());
    };
    *party_info_initialized = true;
    if !has_authoritative_party {
        outcome
            .responses
            .insert(index + 1, EMPTY_PARTY_INFO_RESPONSE.to_string());
    }
    Ok(())
}

fn append_my_profile_once(
    outcome: &mut RoomOutcome,
    my_profile_initialized: &mut bool,
    connection_id: &str,
    rooms: &RoomService,
) -> Result<(), String> {
    if *my_profile_initialized {
        return Ok(());
    }
    let mut has_lobby_response = false;
    for response in &outcome.responses {
        let value = json::parse(response)?;
        if value.get("Protocol").and_then(|value| value.as_str()) == Some("lobby_response") {
            has_lobby_response = true;
            break;
        }
    }
    if !has_lobby_response {
        return Ok(());
    }
    let Some(profile) = rooms.session_profile(connection_id) else {
        return Ok(());
    };
    outcome.responses.push(format!(
        "{{\"Protocol\":\"oneway\",\"my_profile\":{}}}",
        my_profile_json(&profile)
    ));
    *my_profile_initialized = true;
    Ok(())
}

fn my_profile_json(profile: &rooms::SessionProfile) -> String {
    format!(
        "{{\"account_id\":{},\"nickname\":{},\"region\":\"Local\"}}",
        json::quote(&profile.account_id),
        json::quote(&profile.nickname)
    )
}

fn request_userprofile_response(
    request: &json::JsonValue,
    connection_id: &str,
    rooms: &RoomService,
) -> Result<RoomOutcome, String> {
    let pid = request
        .get("pid")
        .and_then(|value| value.as_i64())
        .ok_or_else(|| "request_userprofile has no numeric pid".to_string())?;
    let user_id = request
        .get("user_id")
        .and_then(|value| value.as_str())
        .ok_or_else(|| "request_userprofile has no string user_id".to_string())?;
    let Some(profile) = rooms.session_profile(connection_id) else {
        return Ok(RoomOutcome::new(Vec::new()));
    };
    if user_id != profile.account_id {
        return Ok(RoomOutcome::new(Vec::new()));
    }
    let account_id = json::quote(user_id);
    let nickname = json::quote(&profile.nickname);
    Ok(RoomOutcome::new(vec![format!(
        "{{\"Protocol\":\"request_userprofile\",\"ack\":{pid},\"user_profile\":{{\"account_id\":{account_id},\"nickname\":{nickname}}},\"my_profile\":{}}}",
        my_profile_json(&profile)
    )]))
}

fn response_for(
    packet: &str,
    advertise: SocketAddr,
    game_endpoint: SocketAddr,
    response_dir: Option<&Path>,
    connection_id: &str,
    rooms: &RoomService,
) -> Result<RoomOutcome, String> {
    let value = json::parse(packet)?;
    let protocol = value
        .get("Protocol")
        .and_then(|value| value.as_str())
        .unwrap_or_default();
    if protocol == "enter_server" {
        if let Some(machine_id) = value.get("machine_id").and_then(|value| value.as_str()) {
            rooms.register_identity(connection_id, machine_id);
        }
    }
    if protocol == "request_userprofile" {
        return request_userprofile_response(&value, connection_id, rooms);
    }
    if matches!(
        protocol,
        "tutorial_state_set"
            | "checkpoint_set"
            | "mm_request"
            | "mm_request_extend_region"
            | "mm_accept"
            | "mm_decline"
            | "mm_remove"
    ) {
        if let Some(outcome) = rooms.handle(protocol, &value, connection_id, game_endpoint)? {
            return Ok(outcome);
        }
    }
    let tutorial_progress = if protocol == "lobby_request" {
        rooms.tutorial_progress(connection_id)
    } else {
        None
    };
    let hero_loadout = rooms.hero_loadout(connection_id);
    if protocol == "emotion_change_equip" {
        return Ok(RoomOutcome::new(vec![emotion_change_equip_response(
            &value,
        )?]));
    }
    if let Some(directory) = response_dir {
        if let Some(responses) = load_template_responses(
            directory,
            protocol,
            &value,
            advertise,
            game_endpoint,
            hero_loadout,
        )? {
            let mut responses = add_tutorial_progress(responses, tutorial_progress.as_ref())?;
            match protocol {
                "lobby_inven_info" => {
                    responses.push(skin_equip_notification(hero_loadout)?);
                }
                "lobby_inven_change_equip" => {
                    let loadout = requested_hero_loadout(&value)?;
                    rooms.set_hero_loadout(connection_id, loadout)?;
                    responses.push(skin_equip_notification(loadout)?);
                }
                _ => {}
            }
            return Ok(RoomOutcome::new(responses));
        }
    }
    if let Some(outcome) = rooms.handle(protocol, &value, connection_id, game_endpoint)? {
        return Ok(outcome);
    }
    match protocol {
        "login" => {
            let pid = value
                .get("pid")
                .and_then(|value| value.as_i64())
                .ok_or_else(|| "login packet has no numeric pid".to_string())?;
            let response = format!(
                "{{\"Protocol\":\"login\",\"ack\":{pid},\"s_result\":true,\"error_code\":0,\"enter_server_info\":{{\"ip\":{},\"port\":{},\"token\":\"local-token\"}}}}",
                json::quote(&advertise.ip().to_string()),
                advertise.port()
            );
            Ok(RoomOutcome::new(vec![response]))
        }
        "enter_server" => Ok(RoomOutcome::new(vec![
            "{\"Protocol\":\"enter_server_response\",\"result\":0}".to_string(),
            "{\"Protocol\":\"login_load_ok\"}".to_string(),
        ])),
        "user_region_setting_request" => {
            let Some(pid) = value.get("pid").and_then(|value| value.as_i64()) else {
                return Ok(RoomOutcome::new(Vec::new()));
            };
            let region = value
                .get("region")
                .and_then(|value| value.as_str())
                .ok_or_else(|| "user_region_setting_request has no string region".to_string())?;
            let region = if region.is_empty() { "Local" } else { region };
            Ok(RoomOutcome::new(vec![format!(
                "{{\"Protocol\":\"user_region_setting_request\",\"ack\":{pid},\"s_result\":true,\"region\":{}}}",
                json::quote(region)
            )]))
        }
        "ls_add" if value.get("no_add").and_then(|value| value.as_bool()) == Some(true) => {
            let pid = value
                .get("pid")
                .and_then(|value| value.as_i64())
                .ok_or_else(|| "ls_add with no_add=true has no numeric pid".to_string())?;
            Ok(RoomOutcome::new(vec![format!(
                "{{\"Protocol\":\"ls_add\",\"ack\":{pid}}}"
            )]))
        }
        "lobby_request" => Ok(RoomOutcome::new(add_tutorial_progress(
            vec!["{\"Protocol\":\"lobby_response\",\"lobby_response\":0}".to_string()],
            tutorial_progress.as_ref(),
        )?)),
        _ => Ok(RoomOutcome::new(Vec::new())),
    }
}

fn requested_hero_loadout(request: &json::JsonValue) -> Result<rooms::HeroLoadout, String> {
    let hero_id = request
        .get("hero_id")
        .and_then(|value| value.as_i64())
        .ok_or_else(|| "hero equipment has no numeric hero_id".to_string())?;
    let requested_skin_id = request
        .get("equip_skin_id")
        .and_then(|value| value.as_i64())
        .ok_or_else(|| "lobby_inven_change_equip has no numeric equip_skin_id".to_string())?;
    let catalog_hero_id = i32::try_from(hero_id)
        .map_err(|_| "lobby_inven_change_equip hero_id is out of range".to_string())?;
    let catalog_skin_id = i32::try_from(requested_skin_id)
        .map_err(|_| "lobby_inven_change_equip equip_skin_id is out of range".to_string())?;
    let selected_skin = unlocked_catalog::resolve_skin_request(catalog_hero_id, catalog_skin_id)
        .map_err(|error| format!("lobby_inven_change_equip {error}"))?;
    Ok(rooms::HeroLoadout {
        hero_id,
        skin_id: i64::from(selected_skin.id),
    })
}

fn skin_equip_notification(loadout: rooms::HeroLoadout) -> Result<String, String> {
    let hero_id = i32::try_from(loadout.hero_id)
        .map_err(|_| "selected hero_id is out of range".to_string())?;
    let skin_id = i32::try_from(loadout.skin_id)
        .map_err(|_| "selected skin_id is out of range".to_string())?;
    unlocked_catalog::skin_equip_not_json(hero_id, skin_id).map_err(|error| error.to_string())
}

fn emotion_change_equip_response(request: &json::JsonValue) -> Result<String, String> {
    let hero_id = request
        .get("hero_id")
        .and_then(|value| value.as_i64())
        .ok_or_else(|| "emotion_change_equip has no numeric hero_id".to_string())?;
    let hero_id = i32::try_from(hero_id)
        .map_err(|_| "emotion_change_equip hero_id is out of range".to_string())?;
    let json::JsonValue::Array(values) = request
        .get("equip_info")
        .ok_or_else(|| "emotion_change_equip has no equip_info".to_string())?
    else {
        return Err("emotion_change_equip equip_info must be an array".to_string());
    };
    let emotion_ids = values
        .iter()
        .map(|value| {
            value
                .as_i64()
                .ok_or_else(|| "emotion_change_equip equip_info must contain numbers".to_string())
                .and_then(|id| {
                    i32::try_from(id)
                        .map_err(|_| "emotion_change_equip emotion ID is out of range".to_string())
                })
        })
        .collect::<Result<Vec<_>, String>>()?;
    unlocked_catalog::user_equip_not_json(hero_id, &emotion_ids)
        .map_err(|error| format!("emotion_change_equip {error}"))
}

fn add_tutorial_progress(
    responses: Vec<String>,
    progress: Option<&rooms::TutorialProgress>,
) -> Result<Vec<String>, String> {
    let skip = SKIP_TUTORIAL.load(Ordering::Relaxed);
    let cleared_stage = match progress {
        Some(progress) if skip => progress.cleared_stage.max(TUTORIAL_STATE_ALL_COMPLETE),
        Some(progress) if progress.cleared_stage > 0 => progress.cleared_stage,
        Some(progress) if !progress.checkpoints.is_empty() => 0,
        None if skip => TUTORIAL_STATE_ALL_COMPLETE,
        _ => return Ok(responses),
    };
    let checkpoint_values = progress
        .map(|progress| progress.checkpoints.clone())
        .unwrap_or_default();
    let mut checkpoint_values = checkpoint_values;
    if skip {
        checkpoint_values
            .entry(1)
            .and_modify(|step| *step = (*step).max(3))
            .or_insert(3);
    }
    let checkpoints = (!checkpoint_values.is_empty()).then_some(&checkpoint_values);
    responses
        .into_iter()
        .map(|response| {
            let mut value = json::parse(&response)?;
            if value.get("Protocol").and_then(|value| value.as_str()) == Some("lobby_response") {
                let json::JsonValue::Object(root) = &mut value else {
                    return Err("lobby_response template is not an object".into());
                };
                let options = root
                    .entry("user_options".into())
                    .or_insert_with(|| json::JsonValue::Object(BTreeMap::new()));
                let json::JsonValue::Object(options) = options else {
                    return Err("lobby_response user_options is not an object".into());
                };
                options.insert(
                    "tutorial_state".into(),
                    json::JsonValue::Number(cleared_stage.to_string()),
                );
                if let Some(checkpoints) = checkpoints {
                    let checkpoints = checkpoints
                        .iter()
                        .map(|(group, step)| {
                            (group.to_string(), json::JsonValue::Number(step.to_string()))
                        })
                        .collect();
                    root.insert(
                        "user_checkpoint".into(),
                        json::JsonValue::Object(checkpoints),
                    );
                }
            }
            Ok(value.to_string())
        })
        .collect()
}

fn load_template_responses(
    directory: &Path,
    protocol: &str,
    request: &json::JsonValue,
    advertise: SocketAddr,
    game_endpoint: SocketAddr,
    selected_loadout: rooms::HeroLoadout,
) -> Result<Option<Vec<String>>, String> {
    if protocol.is_empty()
        || !protocol.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '_' || character == '-'
        })
    {
        return Ok(None);
    }
    let path = directory.join(format!("{protocol}.json"));
    if !path.is_file() {
        return Ok(None);
    }

    let template = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let pid = request
        .get("pid")
        .and_then(|value| value.as_i64())
        .unwrap_or(0);
    let request_hero_id = request
        .get("hero_id")
        .and_then(|value| value.as_i64())
        .unwrap_or(0);
    let hero_id = if protocol == "hero_mastery_detail_info" && request_hero_id == 0 {
        selected_loadout.hero_id
    } else {
        request_hero_id
    };
    if protocol == "hero_mastery_detail_info" && rooms::owned_hero_base_skin_id(hero_id).is_none() {
        return Err("hero_mastery_detail_info hero_id is not an owned hero".into());
    }
    let equip_info = if protocol == "lobby_inven_change_equip" {
        request
            .get("pid")
            .and_then(|value| value.as_i64())
            .ok_or_else(|| "lobby_inven_change_equip has no numeric pid".to_string())?;
        let loadout = requested_hero_loadout(request)?;
        format!("[{}]", loadout.skin_id)
    } else {
        String::new()
    };
    let selected_equip_info = format!("[{}]", selected_loadout.skin_id);
    let rendered = template
        .replace("{pid}", &pid.to_string())
        .replace("{hero_id}", &hero_id.to_string())
        .replace("{equip_info}", &equip_info)
        .replace("{selected_hero_id}", &selected_loadout.hero_id.to_string())
        .replace("{selected_equip_info}", &selected_equip_info)
        .replace("{ip}", &advertise.ip().to_string())
        .replace("{port}", &advertise.port().to_string())
        .replace("{game_ip}", &game_endpoint.ip().to_string())
        .replace("{game_port}", &game_endpoint.port().to_string())
        .replace("{token}", "local-token");
    let rendered = if protocol == "lobby_inven_info" {
        rendered
            .replace("{hero_info}", &unlocked_catalog::hero_info_json())
            .replace("{skin_info}", &unlocked_catalog::skin_info_json())
            .replace("{emotion_info}", &unlocked_catalog::emotion_info_json())
    } else {
        rendered
    };
    let value = json::parse(&rendered)
        .map_err(|error| format!("invalid response template {}: {error}", path.display()))?;
    let responses = match value {
        object @ json::JsonValue::Object(_) => vec![object.to_string()],
        json::JsonValue::Array(values) => values
            .into_iter()
            .map(|value| match value {
                object @ json::JsonValue::Object(_) => Ok(object.to_string()),
                _ => Err(format!(
                    "response template {} array must contain only objects",
                    path.display()
                )),
            })
            .collect::<Result<Vec<_>, String>>()?,
        _ => {
            return Err(format!(
                "response template {} must contain an object or an array of objects",
                path.display()
            ));
        }
    };
    Ok(Some(responses))
}

fn write_frame(stream: &mut TcpStream, capture: &mut File, frame: &[u8]) -> Result<(), String> {
    stream.write_all(frame).map_err(|error| error.to_string())?;
    stream.flush().map_err(|error| error.to_string())?;
    capture
        .write_all(frame)
        .map_err(|error| error.to_string())?;
    capture.flush().map_err(|error| error.to_string())
}

fn xor_initial(mut data: Vec<u8>) -> Vec<u8> {
    let remainder = (data.len() % 40) as u8;
    let mut mask = remainder;
    for byte in &mut data {
        mask = mask.wrapping_add(remainder);
        *byte ^= mask;
    }
    data
}
