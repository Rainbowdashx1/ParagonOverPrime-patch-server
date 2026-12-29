use crate::gameplay_rpc::{PcGameplayRpc, SkillGameplayRpc};
use crate::json;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::net::SocketAddr;
use std::path::Path;

pub fn append_pc_gameplay_event(
    path: &Path,
    peer: SocketAddr,
    server_seconds: f64,
    rpc: &PcGameplayRpc,
) -> io::Result<()> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(
        file,
        "{{\"server_seconds\":{server_seconds},\"peer\":{},\"handle\":{},\"rpc\":{}}}",
        json::quote(&peer.to_string()),
        rpc.handle(),
        json::quote(&format!("{rpc:?}"))
    )
}

pub fn append_skill_gameplay_event(
    path: &Path,
    peer: SocketAddr,
    server_seconds: f64,
    component_net_guid: u32,
    rpc: &SkillGameplayRpc,
) -> io::Result<()> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(
        file,
        "{{\"server_seconds\":{server_seconds},\"peer\":{},\"component\":{},\"handle\":{},\"rpc\":{}}}",
        json::quote(&peer.to_string()),
        component_net_guid,
        rpc.handle(),
        json::quote(&format!("{rpc:?}"))
    )
}
