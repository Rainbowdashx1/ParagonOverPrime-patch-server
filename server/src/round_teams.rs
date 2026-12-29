use crate::accounts::InstallGuid;
use crate::bot_replication::{BotLane, BotTeam};
use crate::json::{self, JsonValue};
use crate::unlocked_catalog;
use std::collections::{BTreeMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::Path;

pub const ROUND_TEAMS_FORMAT_VERSION: i64 = 1;
pub const MAX_ROUND_TEAMS_FILE_BYTES: u64 = 1024 * 1024;
pub const MAX_ROUND_TEAM_ENTRIES: usize = 65_536;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoundBotDefinition {
    pub team: u8,
    pub client_login_id: String,
    pub player_bot_name: String,
    pub hero_id: u32,
    pub hero_skin_id: u32,
    pub lane: u8,
}

#[derive(Clone, Debug, Default)]
pub struct RoundTeams {
    entries: BTreeMap<String, u8>,
    bots: Vec<RoundBotDefinition>,
}

impl RoundTeams {
    pub fn team(&self, install_id: InstallGuid) -> Option<u8> {
        self.entries.get(&install_id.canonical()).copied()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn bots(&self) -> &[RoundBotDefinition] {
        &self.bots
    }
}

pub fn load_round_teams(path: &Path) -> Result<RoundTeams, String> {
    let file = File::open(path)
        .map_err(|error| format!("cannot open round teams file {}: {error}", path.display()))?;
    let mut input = String::new();
    file.take(MAX_ROUND_TEAMS_FILE_BYTES + 1)
        .read_to_string(&mut input)
        .map_err(|error| format!("cannot read round teams file {}: {error}", path.display()))?;
    if input.len() as u64 > MAX_ROUND_TEAMS_FILE_BYTES {
        return Err(format!("round teams file {} is too large", path.display()));
    }
    let value = json::parse(&input)
        .map_err(|error| format!("invalid round teams JSON in {}: {error}", path.display()))?;
    parse_round_teams(value)
        .map_err(|error| format!("invalid round teams file {}: {error}", path.display()))
}

fn parse_round_teams(value: JsonValue) -> Result<RoundTeams, String> {
    let JsonValue::Object(root) = value else {
        return Err("root must be an object".into());
    };
    if root.get("version").and_then(JsonValue::as_i64) != Some(ROUND_TEAMS_FORMAT_VERSION)
        || !matches!(root.len(), 2 | 3)
        || (root.len() == 3 && !root.contains_key("bots"))
    {
        return Err("root must contain version 1, teams and an optional bots array".into());
    }
    let JsonValue::Array(entries) = root
        .get("teams")
        .ok_or_else(|| "root has no teams array".to_string())?
    else {
        return Err("teams must be an array".into());
    };
    if entries.len() > MAX_ROUND_TEAM_ENTRIES {
        return Err("teams exceeds the entry limit".into());
    }
    let mut result = BTreeMap::new();
    for (index, entry) in entries.iter().enumerate() {
        let JsonValue::Object(fields) = entry else {
            return Err(format!("team entry {index} must be an object"));
        };
        if fields.len() != 2 {
            return Err(format!(
                "team entry {index} requires exactly machine_id and team"
            ));
        }
        let machine_id = fields
            .get("machine_id")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| format!("team entry {index} has no machine_id string"))?;
        let install_id = InstallGuid::parse(machine_id)
            .map_err(|error| format!("team entry {index} machine_id: {error}"))?;
        let team = fields
            .get("team")
            .and_then(JsonValue::as_i64)
            .ok_or_else(|| format!("team entry {index} has no integer team"))?;
        if !matches!(team, 1 | 2) {
            return Err(format!("team entry {index} must use team 1 or 2"));
        }
        let canonical = install_id.canonical();
        if result.insert(canonical, team as u8).is_some() {
            return Err(format!("team entry {index} duplicates its machine_id"));
        }
    }
    let bots = root
        .get("bots")
        .cloned()
        .map(parse_round_bots)
        .transpose()?
        .unwrap_or_default();
    Ok(RoundTeams {
        entries: result,
        bots,
    })
}

fn parse_round_bots(value: JsonValue) -> Result<Vec<RoundBotDefinition>, String> {
    let JsonValue::Array(entries) = value else {
        return Err("bots must be an array".into());
    };
    if entries.len() > MAX_ROUND_TEAM_ENTRIES {
        return Err("bots exceeds the entry limit".into());
    }
    let mut result = Vec::with_capacity(entries.len());
    let mut logins = HashSet::new();
    let mut team_heroes = HashSet::new();
    for (index, entry) in entries.iter().enumerate() {
        let JsonValue::Object(fields) = entry else {
            return Err(format!("bot entry {index} must be an object"));
        };
        if fields.len() != 6 {
            return Err(format!(
                "bot entry {index} requires exactly team, client_login_id, player_bot_name, hero_id, hero_skin_id and lane"
            ));
        }
        let team = integer_field(fields, "team", index)?;
        let team = u8::try_from(team)
            .ok()
            .and_then(|value| BotTeam::try_from(value).ok())
            .map(|team| team.code())
            .ok_or_else(|| format!("bot entry {index} team must be 1 or 2"))?;
        let lane = integer_field(fields, "lane", index)?;
        let lane = u8::try_from(lane)
            .ok()
            .and_then(|value| BotLane::try_from(value).ok())
            .map(|lane| lane.code())
            .ok_or_else(|| format!("bot entry {index} lane is outside EPositionType"))?;
        let client_login_id = string_field(fields, "client_login_id", index)?;
        let player_bot_name = string_field(fields, "player_bot_name", index)?;
        if !logins.insert(client_login_id.clone()) {
            return Err(format!("bot entry {index} duplicates client_login_id"));
        }
        let hero_id = integer_field(fields, "hero_id", index)?;
        let hero_skin_id = integer_field(fields, "hero_skin_id", index)?;
        let hero_id_i32 = i32::try_from(hero_id)
            .map_err(|_| format!("bot entry {index} hero_id exceeds the catalog range"))?;
        let hero_skin_id_i32 = i32::try_from(hero_skin_id)
            .map_err(|_| format!("bot entry {index} hero_skin_id exceeds the catalog range"))?;
        unlocked_catalog::validate_skin(hero_id_i32, hero_skin_id_i32)
            .map_err(|error| format!("bot entry {index} catalog: {error}"))?;
        if !team_heroes.insert((team, hero_id)) {
            return Err(format!(
                "bot entry {index} duplicates hero {hero_id} within team {team}"
            ));
        }
        result.push(RoundBotDefinition {
            team: team as u8,
            client_login_id,
            player_bot_name,
            hero_id: hero_id as u32,
            hero_skin_id: hero_skin_id as u32,
            lane: lane as u8,
        });
    }
    Ok(result)
}

fn integer_field(
    fields: &BTreeMap<String, JsonValue>,
    name: &str,
    index: usize,
) -> Result<i64, String> {
    fields
        .get(name)
        .and_then(JsonValue::as_i64)
        .filter(|value| *value >= 0 && *value <= u32::MAX as i64)
        .ok_or_else(|| format!("bot entry {index} has no nonnegative integer {name}"))
}

fn string_field(
    fields: &BTreeMap<String, JsonValue>,
    name: &str,
    index: usize,
) -> Result<String, String> {
    fields
        .get(name)
        .and_then(JsonValue::as_str)
        .filter(|value| !value.is_empty() && !value.contains('\0'))
        .map(str::to_string)
        .ok_or_else(|| format!("bot entry {index} requires nonempty {name} without NUL"))
}
