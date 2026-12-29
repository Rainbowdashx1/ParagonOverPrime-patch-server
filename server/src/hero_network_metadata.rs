#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeroNetworkMetadata {
    pub own_net_properties: u32,
    pub own_net_functions: u32,
    pub serialize_int_max: u32,
    pub rep_layout_command_count: u32,
    pub replicated_movement_wire_handle: u32,
    pub owner_wire_handle: u32,
    pub pawn_player_state_wire_handle: u32,
    pub pawn_controller_wire_handle: u32,
}

pub const SHARED_HERO_NETWORK_METADATA: HeroNetworkMetadata = HeroNetworkMetadata {
    own_net_properties: 0,
    own_net_functions: 0,
    serialize_int_max: 50,
    rep_layout_command_count: 53,
    replicated_movement_wire_handle: 6,
    owner_wire_handle: 15,
    pawn_player_state_wire_handle: 19,
    pawn_controller_wire_handle: 20,
};

pub const HERO_NETWORK_METADATA_IDS: [u32; 41] = [
    1001, 1002, 1003, 1004, 1005, 1006, 1007, 1009, 1010, 1011, 1012, 1013, 1014, 1015, 1016, 1017,
    1018, 1019, 1020, 1021, 1022, 1023, 1024, 1025, 1026, 1027, 1028, 1029, 1030, 1031, 1032, 1033,
    1034, 1035, 1036, 1037, 1038, 1040, 1041, 1042, 1043,
];

pub fn hero_network_metadata(hero_id: u32) -> Option<&'static HeroNetworkMetadata> {
    HERO_NETWORK_METADATA_IDS
        .contains(&hero_id)
        .then_some(&SHARED_HERO_NETWORK_METADATA)
}
