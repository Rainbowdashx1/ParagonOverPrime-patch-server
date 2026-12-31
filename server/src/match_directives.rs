use crate::accounts::InstallGuid;
use crate::json::{self, JsonValue};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read;
use std::path::Path;

pub const MATCH_DIRECTIVE_FORMAT_VERSION: i64 = 1;
pub const MATCH_DIRECTIVE_MAP: &str = "LV_Agolith_P";
pub const MAX_MATCH_DIRECTIVE_FILE_BYTES: u64 = 16 * 1024 * 1024;
pub const MAX_MATCH_DIRECTIVES: usize = 65_536;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchType {
    Custom,
    VsAi,
    FakeAi2,
}

impl MatchType {
    pub const fn code(self) -> i64 {
        match self {
            Self::Custom => 0,
            Self::VsAi => 3,
            Self::FakeAi2 => 9,
        }
    }

    pub const fn is_vs_ai(self) -> bool {
        matches!(self, Self::VsAi | Self::FakeAi2)
    }
}

impl TryFrom<i64> for MatchType {
    type Error = String;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Custom),
            3 => Ok(Self::VsAi),
            9 => Ok(Self::FakeAi2),
            _ => Err(format!(
                "unknown match_type {value}; expected 0 (custom), 3 (VS_AI) or 9 (Fake_AI_2)"
            )),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchDirective {
    machine_id: InstallGuid,
    match_type: MatchType,
    map: String,
}

impl MatchDirective {
    pub fn new(machine_id: InstallGuid, match_type: MatchType) -> Self {
        Self {
            machine_id,
            match_type,
            map: MATCH_DIRECTIVE_MAP.to_string(),
        }
    }

    pub fn machine_id(&self) -> InstallGuid {
        self.machine_id
    }

    pub fn match_type(&self) -> MatchType {
        self.match_type
    }

    pub fn map(&self) -> &str {
        &self.map
    }
}

pub fn match_directive_from_file(
    path: &Path,
    install_id: InstallGuid,
) -> Result<Option<MatchDirective>, String> {
    let directives = load_match_directives(path)?;
    Ok(directives.get(&install_id.canonical()).cloned())
}

pub(crate) fn load_match_directives(
    path: &Path,
) -> Result<BTreeMap<String, MatchDirective>, String> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(BTreeMap::new());
        }
        Err(error) => {
            return Err(format!(
                "cannot open match directive file {}: {error}",
                path.display()
            ));
        }
    };
    let mut input = String::new();
    file.take(MAX_MATCH_DIRECTIVE_FILE_BYTES + 1)
        .read_to_string(&mut input)
        .map_err(|error| {
            format!(
                "cannot read match directive file {}: {error}",
                path.display()
            )
        })?;
    if input.len() as u64 > MAX_MATCH_DIRECTIVE_FILE_BYTES {
        return Err(format!(
            "match directive file {} exceeds {MAX_MATCH_DIRECTIVE_FILE_BYTES} bytes",
            path.display()
        ));
    }
    let value = json::parse(&input).map_err(|error| {
        format!(
            "invalid match directive JSON in {}: {error}",
            path.display()
        )
    })?;
    parse_match_directives(value)
        .map_err(|error| format!("invalid match directive file {}: {error}", path.display()))
}

fn parse_match_directives(value: JsonValue) -> Result<BTreeMap<String, MatchDirective>, String> {
    let JsonValue::Object(root) = value else {
        return Err("root must be an object".to_string());
    };
    if root.len() != 2 {
        return Err("root must contain exactly version and directives".to_string());
    }
    let version = root
        .get("version")
        .and_then(JsonValue::as_i64)
        .ok_or_else(|| "version must be a signed 64-bit integer".to_string())?;
    if version != MATCH_DIRECTIVE_FORMAT_VERSION {
        return Err(format!(
            "unsupported format version {version}; expected {MATCH_DIRECTIVE_FORMAT_VERSION}"
        ));
    }
    let JsonValue::Array(entries) = root
        .get("directives")
        .ok_or_else(|| "root has no directives array".to_string())?
    else {
        return Err("directives must be an array".to_string());
    };
    if entries.len() > MAX_MATCH_DIRECTIVES {
        return Err(format!("directives exceeds {MAX_MATCH_DIRECTIVES} entries"));
    }

    let mut directives = BTreeMap::new();
    for (index, entry) in entries.iter().enumerate() {
        let context = format!("directive {index}");
        let JsonValue::Object(fields) = entry else {
            return Err(format!("{context} must be an object"));
        };
        if fields.len() != 3 {
            return Err(format!(
                "{context} must contain exactly machine_id, match_type and map"
            ));
        }
        let machine_id = fields
            .get("machine_id")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| format!("{context} machine_id must be a string"))?;
        let machine_id = InstallGuid::parse(machine_id)
            .map_err(|error| format!("{context} machine_id: {error}"))?;
        let match_type = fields
            .get("match_type")
            .and_then(JsonValue::as_i64)
            .ok_or_else(|| format!("{context} match_type must be a signed 64-bit integer"))?;
        let match_type = MatchType::try_from(match_type)
            .map_err(|error| format!("{context} match_type: {error}"))?;
        let map = fields
            .get("map")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| format!("{context} map must be a string"))?;
        if map != MATCH_DIRECTIVE_MAP {
            return Err(format!(
                "{context} map {map:?} is unsupported; expected {MATCH_DIRECTIVE_MAP:?}"
            ));
        }
        let canonical = machine_id.canonical();
        if directives
            .insert(
                canonical.clone(),
                MatchDirective {
                    machine_id,
                    match_type,
                    map: map.to_string(),
                },
            )
            .is_some()
        {
            return Err(format!("duplicate canonical machine_id {canonical:?}"));
        }
    }
    Ok(directives)
}

pub(crate) fn save_match_directives(
    path: &Path,
    directives: &BTreeMap<String, MatchDirective>,
) -> Result<(), String> {
    let contents = serialize_match_directives(directives)?;
    crate::rooms::save_durable_file(
        path,
        &contents,
        MAX_MATCH_DIRECTIVE_FILE_BYTES,
        "match directive",
    )
}

fn serialize_match_directives(
    directives: &BTreeMap<String, MatchDirective>,
) -> Result<String, String> {
    if directives.len() > MAX_MATCH_DIRECTIVES {
        return Err(format!(
            "match directives exceed {MAX_MATCH_DIRECTIVES} entries"
        ));
    }
    let mut entries = Vec::with_capacity(directives.len());
    for (canonical, directive) in directives {
        if directive.machine_id.canonical() != *canonical {
            return Err(format!(
                "match directive map key {canonical:?} does not match its canonical machine_id"
            ));
        }
        if directive.map != MATCH_DIRECTIVE_MAP {
            return Err(format!(
                "match directive for machine_id {canonical:?} has unsupported map {:?}",
                directive.map
            ));
        }
        entries.push(JsonValue::Object(BTreeMap::from([
            (
                "machine_id".to_string(),
                JsonValue::String(canonical.clone()),
            ),
            (
                "match_type".to_string(),
                JsonValue::Number(directive.match_type.code().to_string()),
            ),
            ("map".to_string(), JsonValue::String(directive.map.clone())),
        ])));
    }
    let document = JsonValue::Object(BTreeMap::from([
        (
            "version".to_string(),
            JsonValue::Number(MATCH_DIRECTIVE_FORMAT_VERSION.to_string()),
        ),
        ("directives".to_string(), JsonValue::Array(entries)),
    ]));
    Ok(format!("{document}\n"))
}
