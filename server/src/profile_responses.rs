use crate::json::quote;

pub const PROFILE_USERRECORD_PROTOCOL: &str = "profile_userrecord";
pub const PROFILE_RECENTMATCH_PROTOCOL: &str = "profile_recentmatch";

pub fn profile_userrecord_empty_response(pid: i32, target_id: &str, mode: u8) -> String {
    let target_id = quote(target_id);
    format!(
        "{{\"Protocol\":\"{PROFILE_USERRECORD_PROTOCOL}\",\"ack\":{pid},\"s_result\":true,\"target_id\":{target_id},\"mode\":{mode},\"profile_game_info\":[],\"profile_heroes_record\":[]}}"
    )
}

pub fn profile_recentmatch_empty_response(pid: i32, target_id: &str, mode: u8) -> String {
    let target_id = quote(target_id);
    format!(
        "{{\"Protocol\":\"{PROFILE_RECENTMATCH_PROTOCOL}\",\"ack\":{pid},\"target_id\":{target_id},\"mode\":{mode},\"profile_recent_match\":[]}}"
    )
}
