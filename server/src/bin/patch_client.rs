use overprime_local_server::crypto::sha256;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

const EXPECTED_SHA256: &str = "6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4";
const PRIMARY_CDN: &str = "https://op-cdn.nmfun.net/sync/config/Overprime/";
const SECONDARY_CDN: &str = "http://overprime.gcdn.netmarble.com/overprime/";
const COLLECTION_AUTO_SELECT_BASE_SHA256: &str =
    "64f97625534afccb79e562823eb8404f6951f43128dd5b8c38589123ede1d641";
const COLLECTION_AUTO_SELECT_PATCHED_SHA256: &str =
    "005b3bac6b147a4ef1088e32ff4d9354e3631900c768164369f92bf0f84ac104";
const COLLECTION_AUTO_SELECT_HOOK_OFFSET: usize = 0x1934525;
const COLLECTION_AUTO_SELECT_OLD_HOOK_OFFSET: usize = 0x193454f;
const COLLECTION_AUTO_SELECT_STUB_OFFSET: usize = 0x575331;
const COLLECTION_AUTO_SELECT_HOOK_ORIGINAL: &[u8; 5] = &[0xe8, 0x26, 0x8d, 0xba, 0xff];
const COLLECTION_AUTO_SELECT_HOOK_REPLACEMENT: &[u8; 5] = &[0xe8, 0x07, 0x0e, 0xc4, 0xfe];
const COLLECTION_AUTO_SELECT_OLD_HOOK_ORIGINAL: &[u8; 5] = &[0xe8, 0xac, 0xce, 0xbc, 0xff];
const COLLECTION_AUTO_SELECT_OLD_HOOK_REPLACEMENT: &[u8; 5] = &[0xe8, 0xdd, 0x0d, 0xc4, 0xfe];
const COLLECTION_AUTO_SELECT_OLD_STUB: &[u8; 85] = &[
    0x48, 0x83, 0xec, 0x28, 0xe8, 0xc6, 0xc0, 0xf8, 0x00, 0x48, 0x83, 0x7b, 0x30, 0x00, 0x0f, 0x85,
    0x3c, 0x00, 0x00, 0x00, 0x48, 0x83, 0xbf, 0x84, 0x02, 0x00, 0x00, 0x00, 0x0f, 0x85, 0x2e, 0x00,
    0x00, 0x00, 0x48, 0x8b, 0x8f, 0xd8, 0x02, 0x00, 0x00, 0x48, 0x85, 0xc9, 0x0f, 0x84, 0x1e, 0x00,
    0x00, 0x00, 0x48, 0x8d, 0x54, 0x24, 0x20, 0xe8, 0x93, 0x91, 0x3d, 0x01, 0x48, 0x83, 0x7c, 0x24,
    0x20, 0x00, 0x0f, 0x84, 0x08, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xcf, 0xe8, 0xff, 0x31, 0x3c, 0x01,
    0x48, 0x83, 0xc4, 0x28, 0xc3,
];
const COLLECTION_AUTO_SELECT_STUB: &[u8; 218] = &[
    0x48, 0x83, 0xec, 0x28, 0xe8, 0x16, 0x7f, 0xf6, 0x00, 0x48, 0x8b, 0xd8, 0x48, 0x85, 0xdb, 0x0f,
    0x84, 0xbd, 0x00, 0x00, 0x00, 0x48, 0x83, 0xbf, 0x84, 0x02, 0x00, 0x00, 0x00, 0x0f, 0x85, 0xaf,
    0x00, 0x00, 0x00, 0x48, 0x8b, 0x87, 0xd8, 0x02, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x0f, 0x84, 0x9f,
    0x00, 0x00, 0x00, 0x48, 0x8b, 0x43, 0x28, 0x48, 0x85, 0xc0, 0x0f, 0x84, 0x0a, 0x00, 0x00, 0x00,
    0x48, 0x89, 0x44, 0x24, 0x20, 0xe9, 0x49, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x87, 0xd8, 0x02, 0x00,
    0x00, 0x48, 0x8b, 0x80, 0x78, 0x02, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x0f, 0x84, 0x0a, 0x00, 0x00,
    0x00, 0x48, 0x89, 0x44, 0x24, 0x20, 0xe9, 0x28, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x43, 0x30, 0x48,
    0x85, 0xc0, 0x0f, 0x84, 0x0a, 0x00, 0x00, 0x00, 0x48, 0x89, 0x44, 0x24, 0x20, 0xe9, 0x11, 0x00,
    0x00, 0x00, 0x48, 0x8b, 0x8f, 0xd8, 0x02, 0x00, 0x00, 0x48, 0x8d, 0x54, 0x24, 0x20, 0xe8, 0x3c,
    0x91, 0x3d, 0x01, 0x48, 0x83, 0x7c, 0x24, 0x20, 0x00, 0x0f, 0x84, 0x33, 0x00, 0x00, 0x00, 0x48,
    0x8b, 0xcb, 0x48, 0x8b, 0x54, 0x24, 0x20, 0xe8, 0x23, 0xc0, 0xf8, 0x00, 0x48, 0x8b, 0xcf, 0xe8,
    0x6b, 0xb2, 0xf6, 0x00, 0x48, 0x8b, 0x54, 0x24, 0x20, 0x48, 0x8d, 0x88, 0x78, 0x03, 0x00, 0x00,
    0xe8, 0x9a, 0xdd, 0xf5, 0x00, 0x48, 0x8b, 0xcb, 0x48, 0x8b, 0x54, 0x24, 0x20, 0xe8, 0x1d, 0xae,
    0xf8, 0x00, 0x48, 0x8b, 0xc3, 0x48, 0x83, 0xc4, 0x28, 0xc3,
];
const COLLECTION_LIFECYCLE_TRIPLE_SHA256: &str =
    "1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7";
const COLLECTION_LIFECYCLE_TRIPLE_CHANGED_POSITIONS: usize = 487;
const COLLECTION_LIFECYCLE_HOOK_OFFSET: usize = 0x197f890;
const COLLECTION_LIFECYCLE_STUB_OFFSET: usize = 0x556608;
const COLLECTION_LIFECYCLE_CAVE_LENGTH: usize = 248;
const COLLECTION_LIFECYCLE_CONTINUATION_VA: u64 = 0x141980295;
const COLLECTION_LIFECYCLE_HOOK_ORIGINAL: &[u8; 5] = &[0xe8, 0x6b, 0x18, 0xa7, 0x02];
const COLLECTION_LIFECYCLE_HOOK_REPLACEMENT: &[u8; 5] = &[0xe8, 0x73, 0x6d, 0xbd, 0xfe];
const COLLECTION_LIFECYCLE_STUB: &[u8; 188] = &[
    0x48, 0x83, 0xec, 0x38, 0xe8, 0xef, 0xaa, 0xe9, 0x03, 0x4d, 0x85, 0xed, 0x0f, 0x84, 0xa5, 0x00,
    0x00, 0x00, 0x4c, 0x89, 0xe9, 0xe8, 0x7e, 0x82, 0xf8, 0x00, 0x80, 0x78, 0x50, 0x00, 0x0f, 0x85,
    0x93, 0x00, 0x00, 0x00, 0x49, 0x83, 0xbd, 0x78, 0x02, 0x00, 0x00, 0x00, 0x0f, 0x85, 0x85, 0x00,
    0x00, 0x00, 0x4c, 0x89, 0xe9, 0xe8, 0x0e, 0x6c, 0xf8, 0x00, 0x48, 0x85, 0xc0, 0x0f, 0x84, 0x74,
    0x00, 0x00, 0x00, 0x48, 0x89, 0x44, 0x24, 0x28, 0x48, 0x83, 0x78, 0x28, 0x00, 0x0f, 0x85, 0x64,
    0x00, 0x00, 0x00, 0x48, 0x83, 0x78, 0x30, 0x00, 0x0f, 0x85, 0x59, 0x00, 0x00, 0x00, 0x4c, 0x89,
    0xe9, 0x48, 0x8d, 0x54, 0x24, 0x20, 0xe8, 0x8d, 0x7e, 0x3f, 0x01, 0x48, 0x83, 0x7c, 0x24, 0x20,
    0x00, 0x0f, 0x84, 0x40, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4c, 0x24, 0x28, 0x48, 0x8b, 0x54, 0x24,
    0x20, 0xe8, 0x92, 0x9b, 0xfa, 0x00, 0x48, 0x8b, 0x4c, 0x24, 0x28, 0x48, 0x8b, 0x54, 0x24, 0x20,
    0xe8, 0x63, 0xad, 0xfa, 0x00, 0x4c, 0x89, 0xe9, 0xe8, 0xab, 0x9f, 0xf8, 0x00, 0x48, 0x85, 0xc0,
    0x0f, 0x84, 0x11, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x54, 0x24, 0x20, 0x48, 0x8d, 0x88, 0x78, 0x03,
    0x00, 0x00, 0xe8, 0xd1, 0xca, 0xf7, 0x00, 0x48, 0x83, 0xc4, 0x38, 0xc3,
];
const ONBOARDING_SKIP_HOOK_OFFSET: usize = 0x1526d30;
const ONBOARDING_SKIP_DEFAULT_STUB_OFFSET: usize = 0x575390;
const ONBOARDING_SKIP_RELOCATED_STUB_OFFSET: usize = 0x575410;
const ONBOARDING_SKIP_HOOK_ORIGINAL: &[u8; 5] = &[0x48, 0x89, 0x5c, 0x24, 0x08];
const ONBOARDING_SKIP_DEFAULT_HOOK_REPLACEMENT: &[u8; 5] = &[0xe9, 0x5b, 0xe6, 0x04, 0xff];
const ONBOARDING_SKIP_STUB: &[u8; 81] = &[
    0x48, 0x83, 0xec, 0x28, 0x48, 0x89, 0x4c, 0x24, 0x20, 0x48, 0x8b, 0x01, 0xff, 0x90, 0x60, 0x01,
    0x00, 0x00, 0x48, 0x85, 0xc0, 0x0f, 0x84, 0x23, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xc8, 0xe8, 0xad,
    0x8e, 0x2c, 0x01, 0x48, 0x85, 0xc0, 0x0f, 0x84, 0x12, 0x00, 0x00, 0x00, 0x83, 0xb8, 0x30, 0x09,
    0x00, 0x00, 0x04, 0x0f, 0x85, 0x05, 0x00, 0x00, 0x00, 0x48, 0x83, 0xc4, 0x28, 0xc3, 0x48, 0x8b,
    0x4c, 0x24, 0x20, 0x48, 0x83, 0xc4, 0x28, 0x48, 0x89, 0x5c, 0x24, 0x08, 0xe9, 0x54, 0x19, 0xfb,
    0x00,
];
const COLLECTION_DIRECT_TABS_BASE_SHA256: &str =
    "1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7";
const COLLECTION_DIRECT_TABS_AG_SHA256: &str =
    "db08aa1f1bbc24ca7d6efbe03a2eb5c809faeb842f0f9c4cf715ebbb6b91af8b";
const COLLECTION_DIRECT_TABS_PATCHED_SHA256: &str =
    "585d9ccb699e772d67b49871a87f4f8ec9bc5820520df7964b6bdf7c434a8cee";
const DIRECT_TABS_AG_CHANGED_POSITIONS: usize = 487;
const DIRECT_TABS_CHANGED_EXISTING_POSITIONS: usize = 515;
const DIRECT_TABS_ORIGINAL_FILE_LENGTH: usize = 107000712;
const DIRECT_TABS_FINAL_FILE_LENGTH: usize = 107011976;
const DIRECT_TABS_SECTION_HEADER_OFFSET: usize = 0x448;
const DIRECT_TABS_SECTION_RAW_OFFSET: usize = 0x660b400;
const DIRECT_TABS_SECTION_RAW_SIZE: usize = 0x200;
const DIRECT_TABS_SECTION_VIRTUAL_SIZE: usize = 0x100;
const DIRECT_TABS_SECTION_RVA: u32 = 0x68d2000;
const DIRECT_TABS_SECTION_VA: u64 = 0x1468d2000;
const DIRECT_TABS_SECTION_CHARACTERISTICS: u32 = 0x60000020;
const DIRECT_TABS_SIZE_OF_IMAGE: u32 = 0x68d3000;
const DIRECT_TABS_CERTIFICATE_SIZE: usize = 10632;
const DIRECT_TABS_CERTIFICATE_COPY_OFFSET: usize = 0x660b600;
const DIRECT_TABS_VISTA_HOOK_OFFSET: usize = 0x19344c8;
const DIRECT_TABS_VISTA_HOOK_ORIGINAL: &[u8; 6] = &[0x0f, 0x84, 0x65, 0x02, 0x00, 0x00];
const DIRECT_TABS_VISTA_HOOK_REPLACEMENT: &[u8; 6] = &[0xe9, 0x33, 0xd1, 0xf9, 0x04, 0x90];
const DIRECT_ASPECTOS_OPEN_HOOK_OFFSET: usize = 0x19345be;
const DIRECT_ASPECTOS_OPEN_STUB_OFFSET: usize = 0x575468;
const DIRECT_ASPECTOS_RECEIVER_HOOK_OFFSET: usize = 0x1934dbd;
const DIRECT_ASPECTOS_RECEIVER_STUB_OFFSET: usize = 0x59ee9a;
const DIRECT_GESTO_OPEN_HOOK_OFFSET: usize = 0x19345d9;
const DIRECT_GESTO_OPEN_STUB_OFFSET: usize = 0x5754f0;
const DIRECT_GESTO_RECEIVER_HOOK_OFFSET: usize = 0x1934db5;
const DIRECT_GESTO_RECEIVER_STUB_OFFSET: usize = 0x575578;

const DIRECT_ASPECTOS_OPEN_STUB: &[u8; 132] = &[
    0x48, 0x83, 0xec, 0x38, 0x48, 0x89, 0x4c, 0x24, 0x20, 0x48, 0x85, 0xdb, 0x74, 0x68, 0x48, 0x83,
    0x7b, 0x28, 0x00, 0x75, 0x61, 0x48, 0x83, 0xbf, 0x84, 0x02, 0x00, 0x00, 0x00, 0x75, 0x57, 0x48,
    0x8b, 0x87, 0xd8, 0x02, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x74, 0x4b, 0x48, 0x83, 0xb8, 0x78, 0x02,
    0x00, 0x00, 0x00, 0x75, 0x28, 0x48, 0x8b, 0x53, 0x30, 0x48, 0x85, 0xd2, 0x74, 0x0a, 0x48, 0x8b,
    0xcb, 0xe8, 0x52, 0xbf, 0xf8, 0x00, 0xeb, 0x2e, 0x48, 0x8b, 0xc8, 0x48, 0x8d, 0x54, 0x24, 0x28,
    0xe8, 0x43, 0x90, 0x3d, 0x01, 0x48, 0x83, 0x7c, 0x24, 0x28, 0x00, 0x74, 0x19, 0x48, 0x8b, 0xcf,
    0xe8, 0xb3, 0x30, 0x3c, 0x01, 0x48, 0x8b, 0xcb, 0x48, 0x8b, 0x53, 0x30, 0x48, 0x85, 0xd2, 0x74,
    0x05, 0xe8, 0x22, 0xbf, 0xf8, 0x00, 0x48, 0x8b, 0x4c, 0x24, 0x20, 0x48, 0x83, 0xc4, 0x38, 0xe9,
    0xf4, 0xab, 0x40, 0x01,
];

const DIRECT_ASPECTOS_RECEIVER_STUB: &[u8; 101] = &[
    0x48, 0x8b, 0x5c, 0x24, 0x50, 0x48, 0x83, 0xec, 0x28, 0x48, 0x8b, 0x8f, 0xb8, 0x02, 0x00, 0x00,
    0xe8, 0xa1, 0x75, 0xbb, 0x02, 0x83, 0xf8, 0x02, 0x75, 0x46, 0x48, 0x8b, 0x87, 0xe8, 0x02, 0x00,
    0x00, 0x48, 0x85, 0xc0, 0x74, 0x3a, 0x48, 0x83, 0xb8, 0x64, 0x02, 0x00, 0x00, 0x00, 0x75, 0x30,
    0x48, 0x89, 0x44, 0x24, 0x20, 0x48, 0x8b, 0xcf, 0xe8, 0x79, 0xe3, 0xf3, 0x00, 0x48, 0x85, 0xc0,
    0x74, 0x1e, 0x48, 0x83, 0x78, 0x28, 0x00, 0x74, 0x17, 0x48, 0x8b, 0x97, 0x84, 0x02, 0x00, 0x00,
    0x48, 0x39, 0x50, 0x28, 0x75, 0x0a, 0x48, 0x8b, 0x4c, 0x24, 0x20, 0xe8, 0xe6, 0x11, 0x3e, 0x01,
    0x48, 0x83, 0xc4, 0x28, 0xc3,
];

const DIRECT_GESTO_OPEN_STUB: &[u8; 134] = &[
    0x48, 0x83, 0xec, 0x38, 0x48, 0x89, 0x4c, 0x24, 0x20, 0x48, 0x85, 0xdb, 0x74, 0x68, 0x48, 0x83,
    0x7b, 0x28, 0x00, 0x75, 0x61, 0x48, 0x83, 0xbf, 0x84, 0x02, 0x00, 0x00, 0x00, 0x75, 0x57, 0x48,
    0x8b, 0x87, 0xd8, 0x02, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x74, 0x4b, 0x48, 0x83, 0xb8, 0x78, 0x02,
    0x00, 0x00, 0x00, 0x75, 0x28, 0x48, 0x8b, 0x53, 0x30, 0x48, 0x85, 0xd2, 0x74, 0x0a, 0x48, 0x8b,
    0xcb, 0xe8, 0xca, 0xbe, 0xf8, 0x00, 0xeb, 0x2e, 0x48, 0x8b, 0xc8, 0x48, 0x8d, 0x54, 0x24, 0x28,
    0xe8, 0xbb, 0x8f, 0x3d, 0x01, 0x48, 0x83, 0x7c, 0x24, 0x28, 0x00, 0x74, 0x19, 0x48, 0x8b, 0xcf,
    0xe8, 0x2b, 0x30, 0x3c, 0x01, 0x48, 0x8b, 0xcb, 0x48, 0x8b, 0x53, 0x30, 0x48, 0x85, 0xd2, 0x74,
    0x05, 0xe8, 0x9a, 0xbe, 0xf8, 0x00, 0x48, 0x8b, 0x4c, 0x24, 0x20, 0x31, 0xd2, 0x48, 0x83, 0xc4,
    0x38, 0xe9, 0xba, 0x7d, 0x40, 0x01,
];

const DIRECT_GESTO_RECEIVER_STUB: &[u8; 103] = &[
    0x48, 0x83, 0xec, 0x28, 0xe8, 0x1f, 0x09, 0x3c, 0x01, 0x48, 0x8b, 0x8f, 0xb8, 0x02, 0x00, 0x00,
    0xe8, 0xc3, 0x0e, 0xbe, 0x02, 0x83, 0xf8, 0x03, 0x75, 0x48, 0x48, 0x8b, 0x87, 0xf0, 0x02, 0x00,
    0x00, 0x48, 0x85, 0xc0, 0x74, 0x3c, 0x48, 0x83, 0xb8, 0x60, 0x02, 0x00, 0x00, 0x00, 0x75, 0x32,
    0x48, 0x89, 0x44, 0x24, 0x20, 0x48, 0x8b, 0xcf, 0xe8, 0x9b, 0x7c, 0xf6, 0x00, 0x48, 0x85, 0xc0,
    0x74, 0x20, 0x48, 0x83, 0x78, 0x28, 0x00, 0x74, 0x19, 0x48, 0x8b, 0x97, 0x84, 0x02, 0x00, 0x00,
    0x48, 0x39, 0x50, 0x28, 0x75, 0x0c, 0x48, 0x8b, 0x4c, 0x24, 0x20, 0x31, 0xd2, 0xe8, 0x56, 0x7d,
    0x40, 0x01, 0x48, 0x83, 0xc4, 0x28, 0xc3,
];

const DIRECT_VISTA_STUB_TEMPLATE: &[u8; 256] = &[
    0x48, 0x83, 0xec, 0x40, 0x89, 0x44, 0x24, 0x20, 0x40, 0x80, 0xfe, 0x01, 0x0f, 0x85, 0xd9, 0x00,
    0x00, 0x00, 0x48, 0x8b, 0xcf, 0xe8, 0xc6, 0x7d, 0xf6, 0x00, 0x48, 0x85, 0xc0, 0x0f, 0x84, 0xc8,
    0x00, 0x00, 0x00, 0x48, 0x89, 0x44, 0x24, 0x30, 0x48, 0x8b, 0x87, 0x84, 0x02, 0x00, 0x00, 0x48,
    0x89, 0x44, 0x24, 0x28, 0x48, 0x85, 0xc0, 0x0f, 0x85, 0x7e, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x44,
    0x24, 0x30, 0x48, 0x8b, 0x40, 0x28, 0x48, 0x89, 0x44, 0x24, 0x28, 0x48, 0x85, 0xc0, 0x0f, 0x85,
    0x67, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x87, 0xd8, 0x02, 0x00, 0x00, 0x48, 0x89, 0x44, 0x24, 0x38,
    0x48, 0x85, 0xc0, 0x0f, 0x84, 0x15, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x80, 0x78, 0x02, 0x00, 0x00,
    0x48, 0x89, 0x44, 0x24, 0x28, 0x48, 0x85, 0xc0, 0x0f, 0x85, 0x3d, 0x00, 0x00, 0x00, 0x48, 0x8b,
    0x44, 0x24, 0x30, 0x48, 0x8b, 0x40, 0x30, 0x48, 0x89, 0x44, 0x24, 0x28, 0x48, 0x85, 0xc0, 0x0f,
    0x85, 0x26, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x4c, 0x24, 0x38, 0x48, 0x85, 0xc9, 0x0f, 0x84, 0x48,
    0x00, 0x00, 0x00, 0x48, 0x8d, 0x54, 0x24, 0x28, 0xe8, 0xe3, 0x8f, 0x3d, 0x01, 0x48, 0x8b, 0x44,
    0x24, 0x28, 0x48, 0x85, 0xc0, 0x0f, 0x84, 0x30, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x44, 0x24, 0x28,
    0x48, 0x89, 0x87, 0x84, 0x02, 0x00, 0x00, 0x48, 0x8b, 0x4c, 0x24, 0x30, 0x48, 0x8b, 0x54, 0x24,
    0x28, 0xe8, 0xba, 0xbe, 0xf8, 0x00, 0x48, 0x8b, 0x8f, 0xe0, 0x02, 0x00, 0x00, 0x48, 0x85, 0xc9,
    0x0f, 0x84, 0x05, 0x00, 0x00, 0x00, 0xe8, 0x85, 0x98, 0x40, 0x01, 0x8b, 0x44, 0x24, 0x20, 0x48,
    0x83, 0xc4, 0x40, 0x3b, 0xc6, 0x0f, 0x84, 0xc8, 0xf1, 0x3b, 0x01, 0xe9, 0x5e, 0xef, 0x3b, 0x01,
];

const RUNTIME_PROBE_BASE_SHA256: &str =
    "585d9ccb699e772d67b49871a87f4f8ec9bc5820520df7964b6bdf7c434a8cee";
const RUNTIME_PROBE_SECTION_HEADER_OFFSET: usize = 0x470;
const RUNTIME_PROBE_SECTION_RAW_OFFSET: usize = 0x660b600;
const RUNTIME_PROBE_SECTION_RAW_SIZE: usize = 0xa00;
const RUNTIME_PROBE_SECTION_VIRTUAL_SIZE: usize = 0x8f0;
const RUNTIME_PROBE_SECTION_RVA: u32 = 0x68d3000;
const RUNTIME_PROBE_SECTION_VA: u64 = 0x1468d3000;
const RUNTIME_PROBE_SECTION_CHARACTERISTICS: u32 = 0xe0000020;
const RUNTIME_PROBE_SIZE_OF_IMAGE: u32 = 0x68d4000;
const RUNTIME_PROBE_CERTIFICATE_COPY_OFFSET: usize = 0x660c000;
const RUNTIME_PROBE_FINAL_FILE_LENGTH: usize = 107014536;
const RUNTIME_PROBE_BLOB_SHA256: &str =
    "d054c3181b99fa77384929a86f7260c0d4ffc8f8feae8cf6598a78aa2bea443d";
const RUNTIME_PROBE_SELECTION_WRAPPER_OFFSET: usize = 0x000;
const RUNTIME_PROBE_LIFECYCLE_WRAPPER_OFFSET: usize = 0x050;
const RUNTIME_PROBE_VISTA_WRAPPER_OFFSET: usize = 0x0a0;
const RUNTIME_PROBE_ASPECTOS_OPEN_WRAPPER_OFFSET: usize = 0x0d0;
const RUNTIME_PROBE_ASPECTOS_RECEIVER_WRAPPER_OFFSET: usize = 0x120;
const RUNTIME_PROBE_GESTO_OPEN_WRAPPER_OFFSET: usize = 0x180;
const RUNTIME_PROBE_GESTO_RECEIVER_WRAPPER_OFFSET: usize = 0x1d0;
const RUNTIME_PROBE_ASPECTOS_GUARD_WRAPPER_OFFSET: usize = 0x230;
const RUNTIME_PROBE_GESTO_GUARD_WRAPPER_OFFSET: usize = 0x290;
const RUNTIME_PROBE_ASPECTOS_GUARD_HOOK_OFFSET: usize = 0x198012e;
const RUNTIME_PROBE_GESTO_GUARD_HOOK_OFFSET: usize = 0x197d47e;

const RUNTIME_PROBE_BLOB_HEX: &str = include_str!(
    "../../../analysis-lobby-data/agent-selection-runtime-probe/direct-tabs/runtime-probe-blob.hex",
);

const POPULATION_PROBE_BASE_SHA256: &str =
    "52adeea141cee11a099ac10994e647dd34b0bd397fe4b72ec6e83bd6873782c4";
const POPULATION_PROBE_SECTION_HEADER_OFFSET: usize = 0x498;
const POPULATION_PROBE_SECTION_RAW_OFFSET: usize = 0x660c000;
const POPULATION_PROBE_SECTION_RAW_SIZE: usize = 0xa00;
const POPULATION_PROBE_SECTION_VIRTUAL_SIZE: usize = 0x868;
const POPULATION_PROBE_SECTION_RVA: u32 = 0x68d4000;
const POPULATION_PROBE_SECTION_VA: u64 = 0x1468d4000;
const POPULATION_PROBE_SECTION_CHARACTERISTICS: u32 = 0x60000020;
const POPULATION_PROBE_SIZE_OF_IMAGE: u32 = 0x68d5000;
const POPULATION_PROBE_CERTIFICATE_COPY_OFFSET: usize = 0x660ca00;
const POPULATION_PROBE_FINAL_FILE_LENGTH: usize = 107017096;
const POPULATION_PROBE_BLOB_SHA256: &str =
    "ecd3b1128c73e41688659e2d5ac63347efd40766a6bcbf425742c18485ff1af2";
const POPULATION_PROBE_BLOB_HEX: &str = include_str!(
    "../../../analysis-lobby-data/agent-selection-runtime-probe/population/population-probe-blob.hex",
);

const COLLECTION_UNLOCK_BASE_SHA256: &str =
    "52adeea141cee11a099ac10994e647dd34b0bd397fe4b72ec6e83bd6873782c4";
const COLLECTION_UNLOCK_DISABLED_BRANCH_OFFSET: usize = 0x197f19b;
const COLLECTION_UNLOCK_DISABLED_BRANCH_VA: u64 = 0x14197fb9b;
const COLLECTION_UNLOCK_CONTINUATION_VA: u64 = 0x14197fba1;
const COLLECTION_UNLOCK_DISABLED_BRANCH_ORIGINAL: &[u8; 6] = &[0x0f, 0x85, 0x8a, 0x01, 0x00, 0x00];
const COLLECTION_UNLOCK_DISABLED_BRANCH_NOPS: &[u8; 6] = &[0x90; 6];

const HERO_OWNERSHIP_BASE_SHA256: &str =
    "8c82db7bbe592ef4010619da9683b377eddd4bf4dd1c42ab2768ff6853d8c154";
const HERO_OWNERSHIP_PATCHED_SHA256: &str =
    "0d278cba298d35bcf15aa8bb1443ce4111de995516d7296bff719a57b79cf18e";
const HERO_OWNERSHIP_FILE_LENGTH: usize = 107014536;
const HERO_OWNERSHIP_ORIGINAL_CONTEXT: &[u8; 22] = &[
    0x74, 0x0f, 0x32, 0xc0, 0x48, 0x8b, 0x5c, 0x24, 0x50, 0x48, 0x83, 0xc4, 0x30, 0x5f, 0x5e, 0x5d,
    0xc3, 0x48, 0x8d, 0x54, 0x24, 0x20,
];
const SKIN_OWNERSHIP_BASE_SHA256: &str =
    "0d278cba298d35bcf15aa8bb1443ce4111de995516d7296bff719a57b79cf18e";
const SKIN_OWNERSHIP_DISABLED_BRANCH_OFFSET: usize = 0x14ec2ee;
const SKIN_OWNERSHIP_DISABLED_BRANCH_VA: u64 = 0x1414eccee;
const SKIN_OWNERSHIP_CONTINUATION_VA: u64 = 0x1414eccf0;
const SKIN_OWNERSHIP_DISABLED_BRANCH_ORIGINAL: &[u8; 2] = &[0x75, 0x60];
const SKIN_OWNERSHIP_DISABLED_BRANCH_NOPS: &[u8; 2] = &[0x90; 2];
const HERO_OWNERSHIP_PRECONDITION_OFFSET: usize = 0x14ebda4;
const HERO_OWNERSHIP_PRECONDITION_VA: u64 = 0x1414ec7a4;
const HERO_OWNERSHIP_PRECONDITION: &[u8; 2] = &[0xeb, 0x0f];

const KARMA_BASE_SHA256: &str = "27429f3eb672a090e05af23dc8647d6f65561cc97bae83f07ca67a0621c70d52";
const KARMA_PC_LEVEL_OFFSET: usize = 0x17718c0;
const KARMA_PC_LEVEL_VA: u64 = 0x1417722c0;
const KARMA_PC_LEVEL_ORIGINAL: &[u8; 2] = &[0x7f, 0x12];
const KARMA_PC_LEVEL_PATCHED: &[u8; 2] = &[0x90, 0x90];
const KARMA_DRAFT_LEVEL_OFFSET: usize = 0x18774da;
const KARMA_DRAFT_LEVEL_VA: u64 = 0x141877eda;
const KARMA_DRAFT_LEVEL_ORIGINAL: &[u8; 2] = &[0x7e, 0x08];
const KARMA_DRAFT_LEVEL_PATCHED: &[u8; 2] = &[0xeb, 0x08];
const KARMA_COLLECTION_LEVEL_OFFSET: usize = 0x1995efc;
const KARMA_COLLECTION_LEVEL_VA: u64 = 0x1419968fc;
const KARMA_COLLECTION_LEVEL_ORIGINAL: &[u8; 2] = &[0x7d, 0x08];
const KARMA_COLLECTION_LEVEL_PATCHED: &[u8; 2] = &[0xeb, 0x08];

const CONTENT_UNLOCK_BASE_SHA256: &str =
    "cad11569b9b0c910e9cfab9bb7dfb8352e6ea7d5629ac60960b07e8ba38434d4";
const ASPECTOS_VISIBILITY_OFFSET: usize = 0x19802e8;
const ASPECTOS_VISIBILITY_VA: u64 = 0x141980ce8;
const ASPECTOS_VISIBILITY_CONTINUATION_VA: u64 = 0x141980cee;
const ASPECTOS_VISIBILITY_CONTEXT_OFFSET: usize = 0x19802e1;
const ASPECTOS_VISIBILITY_CONTEXT: &[u8; 16] = &[
    0xe8, 0x3a, 0xf1, 0xbb, 0xff, 0x84, 0xc0, 0x0f, 0x85, 0x9f, 0x01, 0x00, 0x00, 0x48, 0x8b, 0xcf,
];
const ASPECTOS_VISIBILITY_ORIGINAL: &[u8; 6] = &[0x0f, 0x85, 0x9f, 0x01, 0x00, 0x00];
const GESTO_VISIBILITY_OFFSET: usize = 0x197e185;
const GESTO_VISIBILITY_VA: u64 = 0x14197eb85;
const GESTO_VISIBILITY_CONTINUATION_VA: u64 = 0x14197eb8b;
const GESTO_VISIBILITY_CONTEXT_OFFSET: usize = 0x197e17e;
const GESTO_VISIBILITY_CONTEXT: &[u8; 16] = &[
    0xe8, 0x8d, 0x04, 0xbc, 0xff, 0x84, 0xc0, 0x0f, 0x85, 0x98, 0x02, 0x00, 0x00, 0x48, 0xc7, 0x45,
];
const GESTO_VISIBILITY_ORIGINAL: &[u8; 6] = &[0x0f, 0x85, 0x98, 0x02, 0x00, 0x00];
const CONTENT_VISIBILITY_NOPS: &[u8; 6] = &[0x90; 6];

const CUSTOM_BOT_AVAILABILITY_BASE_SHA256: &str =
    "4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27";
const CUSTOM_BOT_AVAILABILITY_FILE_LENGTH: usize = 107014536;
const CUSTOM_BOT_AVAILABILITY_WINDOW_OFFSET: usize = 0x145bfe1;
const CUSTOM_BOT_AVAILABILITY_WINDOW_VA: u64 = 0x14145c9e1;
const CUSTOM_BOT_AVAILABILITY_BRANCH_OFFSET: usize = 0x145c001;
const CUSTOM_BOT_AVAILABILITY_BRANCH_VA: u64 = 0x14145ca01;
const CUSTOM_BOT_AVAILABILITY_BRANCH_RVA: u32 = 0x145ca01;
const CUSTOM_BOT_AVAILABILITY_WINDOW_ORIGINAL: &[u8; 38] = &[
    0xe8, 0xca, 0x14, 0x09, 0x00, 0x84, 0xc0, 0x0f, 0x94, 0xc3, 0x41, 0x83, 0xe6, 0xfe, 0x48, 0x8b,
    0x4c, 0x24, 0x28, 0x48, 0x85, 0xc9, 0x74, 0x06, 0xe8, 0x22, 0x7d, 0x84, 0x00, 0x90, 0x84, 0xdb,
    0x74, 0x40, 0x48, 0x63, 0x5f, 0x08,
];
const CUSTOM_BOT_AVAILABILITY_BRANCH_NOPS: &[u8; 2] = &[0x90, 0x90];

const CUSTOM_BOT_DEFAULTS_BASE_SHA256: &str =
    "2340c242af49d6b0acd148c940ef8bef49ed96787efafdb78c89c2f89b5e7f11";
const CUSTOM_BOT_DEFAULTS_ONCLICK_HOOK_OFFSET: usize = 0x199f202;
const CUSTOM_BOT_DEFAULTS_ONCLICK_HOOK_VA: u64 = 0x14199fc02;
const CUSTOM_BOT_DEFAULTS_ONCLICK_ORIGINAL: &[u8; 6] = &[0x48, 0x8b, 0x03, 0x48, 0x8b, 0xcb];
const CUSTOM_BOT_DEFAULTS_RANDOM_HOOK_OFFSET: usize = 0x19acdcc;
const CUSTOM_BOT_DEFAULTS_RANDOM_HOOK_VA: u64 = 0x1419ad7cc;
const CUSTOM_BOT_DEFAULTS_RANDOM_ORIGINAL: &[u8; 5] = &[0x8d, 0x73, 0xff, 0x85, 0xdb];
const CUSTOM_BOT_DEFAULTS_CHANGED_HOOK_OFFSET: usize = 0x19ace12;
const CUSTOM_BOT_DEFAULTS_CHANGED_HOOK_VA: u64 = 0x1419ad812;
const CUSTOM_BOT_DEFAULTS_CHANGED_ORIGINAL: &[u8; 7] = &[0xc6, 0x85, 0x18, 0x03, 0x00, 0x00, 0x01];
const CUSTOM_BOT_DEFAULTS_CAVE_OFFSET: usize = 0x660bef0;
const CUSTOM_BOT_DEFAULTS_CAVE_VA: u64 = 0x1468d38f0;
const CUSTOM_BOT_DEFAULTS_CAVE_LENGTH: usize = 0x110;
const CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_OFFSET: usize = CUSTOM_BOT_DEFAULTS_CAVE_OFFSET;
const CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_VA: u64 = CUSTOM_BOT_DEFAULTS_CAVE_VA;
const CUSTOM_BOT_DEFAULTS_RANDOM_STUB_OFFSET: usize = CUSTOM_BOT_DEFAULTS_CAVE_OFFSET + 0x60;
const CUSTOM_BOT_DEFAULTS_RANDOM_STUB_VA: u64 = CUSTOM_BOT_DEFAULTS_CAVE_VA + 0x60;
const CUSTOM_BOT_DEFAULTS_CHANGED_STUB_OFFSET: usize = CUSTOM_BOT_DEFAULTS_CAVE_OFFSET + 0xc0;
const CUSTOM_BOT_DEFAULTS_CHANGED_STUB_VA: u64 = CUSTOM_BOT_DEFAULTS_CAVE_VA + 0xc0;
const CUSTOM_BOT_DEFAULTS_OPLOG_VIRTUAL_SIZE: usize = 0xa00;
const CUSTOM_BOT_DEFAULTS_OPLOG_VIRTUAL_SIZE_FIELD: usize = RUNTIME_PROBE_SECTION_HEADER_OFFSET + 8;

const CUSTOM_DRAFT_ACCESS_BASE_SHA256: &str =
    "87f4b44d58381713a27f6f6ddaaaa634ed463cdb4ca4667a39bf4548a46e42d3";
const CUSTOM_DRAFT_ACCESS_GRID_WINDOW_OFFSET: usize = 0x189c2c4;
const CUSTOM_DRAFT_ACCESS_GRID_WINDOW_VA: u64 = 0x14189ccc4;
const CUSTOM_DRAFT_ACCESS_GRID_WINDOW_ORIGINAL: &[u8; 64] = &[
    0x48, 0x8b, 0xcb, 0xe8, 0x64, 0xfa, 0xc3, 0xff, 0x48, 0x8b, 0xc8, 0x48, 0x8b, 0x54, 0x24, 0x40,
    0xe8, 0x87, 0x11, 0xc5, 0xff, 0x84, 0xc0, 0x0f, 0x85, 0x96, 0x00, 0x00, 0x00, 0x49, 0x63, 0xde,
    0x44, 0x8d, 0x73, 0x01, 0x44, 0x89, 0x74, 0x24, 0x78, 0x45, 0x3b, 0xf4, 0x7e, 0x20, 0x8b, 0xd3,
    0x48, 0x8d, 0x4c, 0x24, 0x70, 0xe8, 0xf2, 0x66, 0xf7, 0xfe, 0x44, 0x8b, 0x64, 0x24, 0x7c, 0x44,
];
const CUSTOM_DRAFT_ACCESS_GRID_BRANCH_OFFSET: usize = 0x189c2db;
const CUSTOM_DRAFT_ACCESS_GRID_BRANCH_VA: u64 = 0x14189ccdb;
const CUSTOM_DRAFT_ACCESS_GRID_BRANCH_RVA: u32 = 0x189ccdb;
const CUSTOM_DRAFT_ACCESS_GRID_BRANCH_ORIGINAL: &[u8; 6] = &[0x0f, 0x85, 0x96, 0x00, 0x00, 0x00];
const CUSTOM_DRAFT_ACCESS_GRID_BRANCH_NOPS: &[u8; 6] = &[0x90; 6];

const CUSTOM_DRAFT_ACCESS_BOT_WINDOW_OFFSET: usize = 0x1615ef8;
const CUSTOM_DRAFT_ACCESS_BOT_WINDOW_VA: u64 = 0x1416168f8;
const CUSTOM_DRAFT_ACCESS_BOT_WINDOW_ORIGINAL: &[u8; 16] = &[
    0xe8, 0x93, 0x74, 0xed, 0xff, 0x84, 0xc0, 0x75, 0x0b, 0x48, 0x89, 0x5d, 0xc8, 0x48, 0x8b, 0xc3,
];
const CUSTOM_DRAFT_ACCESS_BOT_BRANCH_OFFSET: usize = 0x1615eff;
const CUSTOM_DRAFT_ACCESS_BOT_BRANCH_VA: u64 = 0x1416168ff;
const CUSTOM_DRAFT_ACCESS_BOT_BRANCH_RVA: u32 = 0x16168ff;
const CUSTOM_DRAFT_ACCESS_BOT_BRANCH_ORIGINAL: &[u8; 2] = &[0x75, 0x0b];
const CUSTOM_DRAFT_ACCESS_BOT_BRANCH_PATCHED: &[u8; 2] = &[0xeb, 0x0b];
const CUSTOM_DRAFT_ACCESS_BOT_CONTINUATION_OFFSET: usize = 0x1615f0c;
const CUSTOM_DRAFT_ACCESS_BOT_CONTINUATION_VA: u64 = 0x14161690c;
const CUSTOM_DRAFT_ACCESS_BOT_CONTINUATION: &[u8; 4] = &[0x48, 0x8d, 0x45, 0xd8];
const CUSTOM_DRAFT_ACCESS_CHANGED_POSITIONS: usize = 7;

const CUSTOM_DRAFT_SKINS_BASE_SHA256: &str =
    "980f29f04224becb24c7903e7b3e179d97e8db75a5e48313bb6a6d018dac2caf";
const CUSTOM_DRAFT_SKINS_FILE_LENGTH: usize = 107014536;
const CUSTOM_DRAFT_SKINS_PREFILTER_WINDOW_OFFSET: usize = 0x189a2d0;
const CUSTOM_DRAFT_SKINS_PREFILTER_WINDOW_VA: u64 = 0x14189acd0;
const CUSTOM_DRAFT_SKINS_PREFILTER_WINDOW_ORIGINAL: &[u8; 36] = &[
    0x48, 0x8b, 0xcd, 0xe8, 0xf8, 0x0f, 0xca, 0xff, 0x48, 0x8b, 0xc8, 0x48, 0x8b, 0x13, 0xe8, 0x3d,
    0x51, 0xca, 0xff, 0x84, 0xc0, 0x75, 0x2b, 0x48, 0x63, 0x6e, 0x08, 0x8d, 0x45, 0x01, 0x89, 0x46,
    0x08, 0x3b, 0x46, 0x0c,
];
const CUSTOM_DRAFT_SKINS_PREFILTER_CALL_OFFSET: usize = 0x189a2de;
const CUSTOM_DRAFT_SKINS_PREFILTER_CALL_VA: u64 = 0x14189acde;
const CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_OFFSET: usize = 0x189a2e5;
const CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_VA: u64 = 0x14189ace5;
const CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_RVA: u32 = 0x189ace5;
const CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_ORIGINAL: &[u8; 2] = &[0x75, 0x2b];
const CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_NOPS: &[u8; 2] = &[0x90; 2];
const CUSTOM_DRAFT_SKINS_PREFILTER_CONTINUATION_OFFSET: usize = 0x189a2e7;
const CUSTOM_DRAFT_SKINS_PREFILTER_CONTINUATION_VA: u64 = 0x14189ace7;
const CUSTOM_DRAFT_SKINS_PREFILTER_CONTINUATION: &[u8; 4] = &[0x48, 0x63, 0x6e, 0x08];

const CUSTOM_DRAFT_SKINS_CARD_WINDOW_OFFSET: usize = 0x1873d00;
const CUSTOM_DRAFT_SKINS_CARD_WINDOW_VA: u64 = 0x141874700;
const CUSTOM_DRAFT_SKINS_CARD_WINDOW_ORIGINAL: &[u8; 28] = &[
    0x48, 0x8b, 0xcf, 0xe8, 0xc8, 0x75, 0xcc, 0xff, 0x48, 0x8b, 0xc8, 0x48, 0x8b, 0x14, 0xeb, 0xe8,
    0x0c, 0xb7, 0xcc, 0xff, 0x84, 0xc0, 0x0f, 0x85, 0x9c, 0x03, 0x00, 0x00,
];
const CUSTOM_DRAFT_SKINS_CARD_CALL_OFFSET: usize = 0x1873d0f;
const CUSTOM_DRAFT_SKINS_CARD_CALL_VA: u64 = 0x14187470f;
const CUSTOM_DRAFT_SKINS_CARD_BRANCH_OFFSET: usize = 0x1873d16;
const CUSTOM_DRAFT_SKINS_CARD_BRANCH_VA: u64 = 0x141874716;
const CUSTOM_DRAFT_SKINS_CARD_BRANCH_RVA: u32 = 0x1874716;
const CUSTOM_DRAFT_SKINS_CARD_BRANCH_ORIGINAL: &[u8; 6] = &[0x0f, 0x85, 0x9c, 0x03, 0x00, 0x00];
const CUSTOM_DRAFT_SKINS_CARD_BRANCH_NOPS: &[u8; 6] = &[0x90; 6];
const CUSTOM_DRAFT_SKINS_CARD_CONTINUATION_OFFSET: usize = 0x1873d1c;
const CUSTOM_DRAFT_SKINS_CARD_CONTINUATION_VA: u64 = 0x14187471c;
const CUSTOM_DRAFT_SKINS_CARD_CONTINUATION: &[u8; 2] = &[0xff, 0xc6];
const CUSTOM_DRAFT_SKINS_BANNED_CLICK_GUARD_OFFSET: usize = 0x1890a2a;
const CUSTOM_DRAFT_SKINS_BANNED_CLICK_GUARD_VA: u64 = 0x14189142a;
const CUSTOM_DRAFT_SKINS_BANNED_CLICK_GUARD: &[u8; 19] = &[
    0x80, 0xba, 0xa6, 0x02, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xda, 0x48, 0x8b, 0xf9, 0x0f, 0x85, 0x4d,
    0x01, 0x00, 0x00,
];
const CUSTOM_DRAFT_SKINS_CHANGED_POSITIONS: usize = 8;
const IS_SKIN_DISABLED_VA: u64 = 0x14153fe20;

const LOBBY_SKIN_EQUIP_BASE_SHA256: &str =
    "d88b86a9d6b7a4da9b668ab054b7bf2fa1fdebed2900d0cb2e854f1478721a10";
const LOBBY_SKIN_EQUIP_FILE_LENGTH: usize = 107014536;
const LOBBY_SKIN_EQUIP_HOOK_OFFSET: usize = 0x19169cb;
const LOBBY_SKIN_EQUIP_HOOK_VA: u64 = 0x1419173cb;
const LOBBY_SKIN_EQUIP_HOOK_RVA: u32 = 0x19173cb;
const LOBBY_SKIN_EQUIP_HOOK_ORIGINAL: &[u8; 5] = &[0x4c, 0x8b, 0x44, 0x24, 0x68];
const LOBBY_SKIN_EQUIP_CONTINUATION_OFFSET: usize = 0x19169d0;
const LOBBY_SKIN_EQUIP_CONTINUATION_VA: u64 = 0x1419173d0;
const LOBBY_SKIN_EQUIP_CONTINUATION_ORIGINAL: &[u8; 5] = &[0x48, 0x8d, 0x4c, 0x24, 0x60];
const LOBBY_SKIN_EQUIP_GETTER_CALL_OFFSET: usize = 0x19169c6;
const LOBBY_SKIN_EQUIP_GETTER_CALL_VA: u64 = 0x1419173c6;
const LOBBY_SKIN_EQUIP_PENDING_HERO_GETTER_VA: u64 = 0x140e934f0;
const LOBBY_SKIN_EQUIP_REQUEST_CALL_OFFSET: usize = 0x1916ab7;
const LOBBY_SKIN_EQUIP_REQUEST_CALL_VA: u64 = 0x1419174b7;
const LOBBY_SKIN_EQUIP_REQUEST_CONSTRUCTOR_VA: u64 = 0x1414f9260;
const LOBBY_SKIN_EQUIP_STUB_OFFSET: usize = 0x5755e1;
const LOBBY_SKIN_EQUIP_STUB_VA: u64 = 0x140575fe1;
const LOBBY_SKIN_EQUIP_STUB_LENGTH: usize = 27;
const LOBBY_SKIN_EQUIP_CAVE_LENGTH: usize = 31;
const LOBBY_SKIN_EQUIP_STUB_RETURN_INDEX: usize = 22;
const LOBBY_SKIN_EQUIP_STUB_PREFIX: &[u8; LOBBY_SKIN_EQUIP_STUB_RETURN_INDEX] = &[
    0x4c, 0x8b, 0x00, 0x4d, 0x85, 0xc0, 0x75, 0x0e, 0x4c, 0x8b, 0x87, 0x84, 0x02, 0x00, 0x00, 0x4c,
    0x89, 0x00, 0x4c, 0x89, 0x43, 0x28,
];
const LOBBY_SKIN_EQUIP_CHANGED_POSITIONS: usize = 32;

const LOBBY_EQUIP_PROBE_BASE_SHA256: &str =
    "131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e";
const LOBBY_EQUIP_PROBE_FILE_LENGTH: usize = 107014536;
const LOBBY_EQUIP_PROBE_RECORD_SIZE: usize = 256;
const LOBBY_EQUIP_PROBE_WRITER_VA: u64 = 0x1468d3730;
const LOBBY_EQUIP_PROBE_SEQUENCE_VA: u64 = 0x1468d38e8;
const LOBBY_EQUIP_PROBE_LOG_PATH_VA: u64 = 0x1468d37a8;
const LOBBY_EQUIP_PROBE_UNIVERSAL_OFFSET: usize = 0x660b500;
const LOBBY_EQUIP_PROBE_UNIVERSAL_VA: u64 = 0x1468d2100;
const LOBBY_EQUIP_PROBE_UNIVERSAL_CAPACITY: usize = 0x100;
const LOBBY_EQUIP_PROBE_FINISH_OFFSET: usize = 0x5566c4;
const LOBBY_EQUIP_PROBE_FINISH_VA: u64 = 0x1405570c4;
const LOBBY_EQUIP_PROBE_FINISH_CAPACITY: usize = 60;
const LOBBY_EQUIP_PROBE_TAB2_STUB_OFFSET: usize = 0x5485be;
const LOBBY_EQUIP_PROBE_TAB2_STUB_VA: u64 = 0x140548fbe;
const LOBBY_EQUIP_PROBE_TAB2_STUB_CAPACITY: usize = 66;
const LOBBY_EQUIP_PROBE_BINDING_STUB_OFFSET: usize = 0x59f400;
const LOBBY_EQUIP_PROBE_BINDING_STUB_VA: u64 = 0x14059fe00;
const LOBBY_EQUIP_PROBE_BINDING_STUB_CAPACITY: usize = 64;
const LOBBY_EQUIP_PROBE_THUNK_STUB_OFFSET: usize = 0x537250;
const LOBBY_EQUIP_PROBE_THUNK_STUB_VA: u64 = 0x140537c50;
const LOBBY_EQUIP_PROBE_THUNK_STUB_CAPACITY: usize = 48;
const LOBBY_EQUIP_PROBE_PREDICATE_STUB_OFFSET: usize = 0x53a349;
const LOBBY_EQUIP_PROBE_PREDICATE_STUB_VA: u64 = 0x14053ad49;
const LOBBY_EQUIP_PROBE_PREDICATE_STUB_CAPACITY: usize = 55;
const LOBBY_EQUIP_PROBE_SECOND_STUB_OFFSET: usize = 0x53f105;
const LOBBY_EQUIP_PROBE_SECOND_STUB_VA: u64 = 0x14053fb05;
const LOBBY_EQUIP_PROBE_SECOND_STUB_CAPACITY: usize = 59;
const LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_STUB_OFFSET: usize = 0x53fa8d;
const LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_STUB_VA: u64 = 0x14054048d;
const LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_STUB_CAPACITY: usize = 51;
const LOBBY_EQUIP_PROBE_TAB2_HOOK_OFFSET: usize = 0x1936840;
const LOBBY_EQUIP_PROBE_TAB2_HOOK_VA: u64 = 0x141937240;
const LOBBY_EQUIP_PROBE_TAB2_HOOK_ORIGINAL: &[u8; 5] = &[0x48, 0x89, 0x5c, 0x24, 0x10];
const LOBBY_EQUIP_PROBE_BINDING_HOOK_OFFSET: usize = 0x193716c;
const LOBBY_EQUIP_PROBE_BINDING_HOOK_VA: u64 = 0x141937b6c;
const LOBBY_EQUIP_PROBE_BINDING_HOOK_ORIGINAL: &[u8; 7] =
    &[0x48, 0x8d, 0x0d, 0xad, 0x14, 0xfe, 0xff];
const LOBBY_EQUIP_PROBE_THUNK_HOOK_OFFSET: usize = 0x1918620;
const LOBBY_EQUIP_PROBE_THUNK_HOOK_VA: u64 = 0x141919020;
const LOBBY_EQUIP_PROBE_THUNK_HOOK_ORIGINAL: &[u8; 5] = &[0xe9, 0x7b, 0xe3, 0xff, 0xff];
const LOBBY_EQUIP_PROBE_PREDICATE_HOOK_OFFSET: usize = 0x1916a5b;
const LOBBY_EQUIP_PROBE_PREDICATE_HOOK_VA: u64 = 0x14191745b;
const LOBBY_EQUIP_PROBE_PREDICATE_HOOK_ORIGINAL: &[u8; 6] = &[0x0f, 0x84, 0x85, 0x00, 0x00, 0x00];
const LOBBY_EQUIP_PROBE_SECOND_HOOK_OFFSET: usize = 0x1916a9c;
const LOBBY_EQUIP_PROBE_SECOND_HOOK_VA: u64 = 0x14191749c;
const LOBBY_EQUIP_PROBE_SECOND_HOOK_ORIGINAL: &[u8; 6] = &[0x48, 0x83, 0x7c, 0x24, 0x58, 0x00];
const LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_HOOK_OFFSET: usize = 0x1916ab7;
const LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_HOOK_VA: u64 = 0x1419174b7;
const LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_HOOK_ORIGINAL: &[u8; 5] = &[0xe8, 0xa4, 0x1d, 0xbe, 0xff];
const LOBBY_EQUIP_PROBE_CHANGED_POSITIONS: usize = 575;

const MM_ACCEPT_POPUP_HOOK_OFFSET: usize = 0x19e6065;
const MM_ACCEPT_POPUP_HOOK_VA: u64 = 0x1419e6a65;
const MM_ACCEPT_POPUP_CONTINUATION_VA: u64 = 0x1419e6a6a;
const MM_ACCEPT_POPUP_OPEN_POPUP_OFFSET: usize = 0x19e93f0;
const MM_ACCEPT_POPUP_OPEN_POPUP_VA: u64 = 0x1419e9df0;
const MM_ACCEPT_POPUP_STUB_OFFSET: usize = 0x56c7cd;
const MM_ACCEPT_POPUP_STUB_VA: u64 = 0x14056d1cd;
const MM_ACCEPT_POPUP_STUB_CAPACITY: usize = 0x33;
const MM_ACCEPT_POPUP_STUB_LENGTH: usize = 45;
const MM_ACCEPT_POPUP_CALL_INDEX: usize = 20;
const MM_ACCEPT_POPUP_REPLAY_INDEX: usize = 35;
const MM_ACCEPT_POPUP_CONTINUATION_INDEX: usize = 40;
const MM_ACCEPT_POPUP_ENTRY_ORIGINAL: &[u8; 15] = &[
    0x48, 0x89, 0x5c, 0x24, 0x08, 0x48, 0x89, 0x74, 0x24, 0x10, 0x57, 0x48, 0x83, 0xec, 0x20,
];
const MM_ACCEPT_POPUP_OPEN_POPUP_ORIGINAL: &[u8; 5] = &[0x48, 0x89, 0x5c, 0x24, 0x08];

const RAW_TO_VA_DELTA: u64 = 0x140000a00;

#[cfg(windows)]
#[link(name = "bcrypt")]
unsafe extern "system" {
    fn BCryptGenRandom(
        algorithm: *mut std::ffi::c_void,
        buffer: *mut u8,
        length: u32,
        flags: u32,
    ) -> i32;
}

struct Config {
    input: PathBuf,
    output: PathBuf,
    cdn_url: Option<String>,
    overwrite: bool,
    guest: bool,
    direct_login: bool,
    local_token: bool,
    multi_instance: bool,
    auto_start: bool,
    install_id: bool,
    install_id_hex: Option<String>,
    collection_auto_select: bool,
    legacy_collection_auto_select: bool,
    update_collection_auto_select: bool,
    update_collection_direct_tabs: bool,
    update_collection_runtime_probe: bool,
    update_collection_population_probe: bool,
    unlock_collection_heroes: bool,
    unlock_hero_ownership: bool,
    unlock_skin_ownership: bool,
    unlock_karma: bool,
    unlock_skin_emotion_visibility: bool,
    unlock_custom_bot_availability: bool,
    init_custom_bot_defaults: bool,
    unlock_custom_draft_heroes: bool,
    unlock_custom_draft_skins: bool,
    unlock_lobby_skin_equip: bool,
    probe_lobby_skin_equip: bool,
    collection_lifecycle_select: bool,
    skip_onboarding: bool,
    enable_mm_accept_popup: bool,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let config = parse_args()?;
    if config.input == config.output {
        return Err("input and output must be different files".into());
    }
    if config.output.exists() && !config.overwrite {
        return Err("output already exists; pass --overwrite to replace it".into());
    }
    validate_legacy_collection_auto_select(&config)?;
    validate_mm_accept_popup_mode(&config)?;
    if config.unlock_hero_ownership {
        validate_selective_hero_ownership(&config)?;
        return run_selective_hero_ownership(&config);
    }
    if config.probe_lobby_skin_equip {
        validate_selective_lobby_equip_probe(&config)?;
        return run_selective_lobby_equip_probe(&config);
    }
    if config.unlock_lobby_skin_equip {
        validate_selective_lobby_skin_equip(&config)?;
        return run_selective_lobby_skin_equip(&config);
    }
    if config.unlock_custom_draft_skins {
        validate_selective_custom_draft_skins(&config)?;
        return run_selective_custom_draft_skins(&config);
    }
    if config.unlock_custom_draft_heroes {
        validate_selective_custom_draft_access(&config)?;
        return run_selective_custom_draft_access(&config);
    }
    if config.init_custom_bot_defaults {
        validate_selective_custom_bot_defaults(&config)?;
        return run_selective_custom_bot_defaults(&config);
    }
    if config.unlock_custom_bot_availability {
        validate_selective_custom_bot_availability(&config)?;
        return run_selective_custom_bot_availability(&config);
    }
    if config.unlock_skin_emotion_visibility {
        validate_selective_skin_emotion_visibility(&config)?;
        return run_selective_skin_emotion_visibility(&config);
    }
    if config.unlock_karma {
        validate_selective_karma(&config)?;
        return run_selective_karma(&config);
    }
    if config.unlock_skin_ownership {
        validate_selective_skin_ownership(&config)?;
        return run_selective_skin_ownership(&config);
    }
    if config.unlock_collection_heroes {
        validate_selective_collection_unlock(&config)?;
        return run_selective_collection_unlock(&config);
    }
    if config.update_collection_population_probe {
        validate_selective_population_probe(&config)?;
        return run_selective_population_probe(&config);
    }
    if config.update_collection_runtime_probe {
        validate_selective_runtime_probe(&config)?;
        return run_selective_runtime_probe(&config);
    }
    if config.update_collection_direct_tabs {
        validate_selective_direct_tabs(&config)?;
        return run_selective_direct_tabs(&config);
    }
    if config.update_collection_auto_select {
        validate_selective_collection_update(&config)?;
        return run_selective_collection_update(&config);
    }
    if config.collection_lifecycle_select && !config.collection_auto_select {
        return Err(
            "--collection-lifecycle-select requires --collection-auto-select in original mode or --update-collection-auto-select in selective mode"
                .into(),
        );
    }
    if config.local_token && !config.direct_login {
        return Err("--local-token requires --direct-login".into());
    }
    let cdn_url = config
        .cdn_url
        .as_deref()
        .ok_or_else(|| "missing required --cdn-url".to_string())?;
    validate_url(cdn_url)?;
    if config.install_id_hex.is_some() && !config.install_id {
        return Err("--install-id-hex requires --install-id".into());
    }
    let deterministic_install_id = config
        .install_id_hex
        .as_deref()
        .map(parse_install_id_hex)
        .transpose()?;

    let mut executable = fs::read(&config.input)
        .map_err(|error| format!("cannot read {}: {error}", config.input.display()))?;
    let original_hash = hex(&sha256(&executable));
    if original_hash != EXPECTED_SHA256 {
        return Err(format!(
            "unexpected input SHA-256: {original_hash}; expected {EXPECTED_SHA256}"
        ));
    }

    let primary = utf16_z(PRIMARY_CDN);
    let secondary = utf16_z(SECONDARY_CDN);
    let replacement = utf16_z(cdn_url);
    let primary_offset = find_unique(&executable, &primary, "primary CDN")?;
    let secondary_offset = find_unique(&executable, &secondary, "secondary CDN")?;
    replace_region(
        &mut executable,
        primary_offset,
        primary.len(),
        &replacement,
        "primary CDN",
    )?;
    replace_region(
        &mut executable,
        secondary_offset,
        secondary.len(),
        &replacement,
        "secondary CDN",
    )?;

    let guest_offset = if config.guest {
        Some(apply_guest_patch(&mut executable)?)
    } else {
        None
    };
    let direct_login_offset = if config.direct_login {
        Some(apply_direct_login_patch(&mut executable)?)
    } else {
        None
    };
    let local_token_offsets = if config.local_token {
        Some(apply_local_token_patch(&mut executable)?)
    } else {
        None
    };
    let multi_instance_offsets = if config.multi_instance {
        Some(apply_multi_instance_patch(&mut executable)?)
    } else {
        None
    };
    let auto_start_offset = if config.auto_start {
        Some(apply_auto_start_patch(&mut executable)?)
    } else {
        None
    };
    let install_id = if config.install_id {
        let mut id = match deterministic_install_id {
            Some(id) => id,
            None => random_install_id()?,
        };
        normalize_uuid_v4(&mut id);
        let offsets = apply_install_id_patch(&mut executable, id)?;
        Some((id, offsets))
    } else {
        None
    };
    let collection_auto_select_offsets = if config.collection_auto_select {
        if config.legacy_collection_auto_select {
            Some(apply_legacy_collection_auto_select_patch(&mut executable)?)
        } else {
            Some(apply_collection_auto_select_patch(&mut executable)?)
        }
    } else {
        None
    };
    let collection_lifecycle_offsets = if config.collection_lifecycle_select {
        Some(apply_collection_lifecycle_select_patch(&mut executable)?)
    } else {
        None
    };
    let onboarding_skip_offsets = if config.skip_onboarding {
        if collection_auto_select_offsets.is_some() {
            Some(apply_relocated_onboarding_skip_patch(&mut executable)?)
        } else {
            Some(apply_onboarding_skip_patch(&mut executable)?)
        }
    } else {
        None
    };
    let mm_accept_popup_offsets = if config.enable_mm_accept_popup {
        Some(apply_mm_accept_popup_patch(&mut executable)?)
    } else {
        None
    };

    if find_occurrences(&executable, &primary).next().is_some()
        || find_occurrences(&executable, &secondary).next().is_some()
    {
        return Err("original CDN bytes remain after patching".into());
    }
    if find_occurrences(&executable, &replacement).count() != 2 {
        return Err("replacement URL verification failed".into());
    }

    if let Some(parent) = config.output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(&config.output, &executable)
        .map_err(|error| format!("cannot write {}: {error}", config.output.display()))?;
    let patched_hash = hex(&sha256(&executable));

    println!("original_sha256={original_hash}");
    println!("patched_sha256={patched_hash}");
    println!("primary_offset=0x{primary_offset:x}");
    println!("secondary_offset=0x{secondary_offset:x}");
    if let Some(offset) = guest_offset {
        println!("guest_branch_offset=0x{offset:x}");
    }
    if let Some(offset) = direct_login_offset {
        println!("direct_login_offset=0x{offset:x}");
    }
    if let Some((provider_offset, callback_offset)) = local_token_offsets {
        println!("local_token_provider_offset=0x{provider_offset:x}");
        println!("local_token_callback_offset=0x{callback_offset:x}");
    }
    if let Some((null_offset, existing_offset)) = multi_instance_offsets {
        println!("multi_instance_null_branch_offset=0x{null_offset:x}");
        println!("multi_instance_existing_branch_offset=0x{existing_offset:x}");
    }
    if let Some(offset) = auto_start_offset {
        println!("auto_start_call_offset=0x{offset:x}");
    }
    if let Some((id, (getter_offset, stable_branch_offset))) = install_id {
        println!("install_id_getter_offset=0x{getter_offset:x}");
        println!("stable_null_id_branch_offset=0x{stable_branch_offset:x}");
        println!("install_id={}", hex(&id).to_uppercase());
    }
    if let Some((hook_offset, stub_offset)) = collection_auto_select_offsets {
        println!("collection_auto_select_hook_offset=0x{hook_offset:x}");
        println!("collection_auto_select_stub_offset=0x{stub_offset:x}");
    }
    if let Some((hook_offset, stub_offset)) = collection_lifecycle_offsets {
        println!("collection_lifecycle_hook_offset=0x{hook_offset:x}");
        println!("collection_lifecycle_stub_offset=0x{stub_offset:x}");
    }
    if let Some((hook_offset, stub_offset)) = onboarding_skip_offsets {
        println!("onboarding_skip_hook_offset=0x{hook_offset:x}");
        println!("onboarding_skip_stub_offset=0x{stub_offset:x}");
    }
    if let Some((hook_offset, stub_offset)) = mm_accept_popup_offsets {
        println!("mm_accept_popup_hook_offset=0x{hook_offset:x}");
        println!("mm_accept_popup_stub_offset=0x{stub_offset:x}");
        println!("mm_accept_popup_condition=DL==EMMSE_JustMatched(1)");
        println!("mm_accept_popup_open_popup_va=0x{MM_ACCEPT_POPUP_OPEN_POPUP_VA:x}");
        println!("mm_accept_popup_acceptance=manual");
    }
    println!("cdn_url={cdn_url}");
    println!("output={}", config.output.display());
    Ok(())
}

fn parse_args() -> Result<Config, String> {
    let mut input = None;
    let mut output = None;
    let mut cdn_url = None;
    let mut overwrite = false;
    let mut guest = false;
    let mut direct_login = false;
    let mut local_token = false;
    let mut multi_instance = false;
    let mut auto_start = false;
    let mut install_id = false;
    let mut install_id_hex = None;
    let mut collection_auto_select = false;
    let mut legacy_collection_auto_select = false;
    let mut update_collection_auto_select = false;
    let mut update_collection_direct_tabs = false;
    let mut update_collection_runtime_probe = false;
    let mut update_collection_population_probe = false;
    let mut unlock_collection_heroes = false;
    let mut unlock_hero_ownership = false;
    let mut unlock_skin_ownership = false;
    let mut unlock_karma = false;
    let mut unlock_skin_emotion_visibility = false;
    let mut unlock_custom_bot_availability = false;
    let mut init_custom_bot_defaults = false;
    let mut unlock_custom_draft_heroes = false;
    let mut unlock_custom_draft_skins = false;
    let mut unlock_lobby_skin_equip = false;
    let mut probe_lobby_skin_equip = false;
    let mut collection_lifecycle_select = false;
    let mut skip_onboarding = false;
    let mut enable_mm_accept_popup = false;
    let mut arguments = env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "-h" | "--help" => {
                print_help();
                std::process::exit(0);
            }
            "--input" => input = Some(PathBuf::from(next_value(&mut arguments, "--input")?)),
            "--output" => output = Some(PathBuf::from(next_value(&mut arguments, "--output")?)),
            "--cdn-url" => cdn_url = Some(next_value(&mut arguments, "--cdn-url")?),
            "--overwrite" => overwrite = true,
            "--guest" => guest = true,
            "--direct-login" => direct_login = true,
            "--local-token" => local_token = true,
            "--multi-instance" => multi_instance = true,
            "--auto-start" => auto_start = true,
            "--install-id" => install_id = true,
            "--collection-auto-select" => collection_auto_select = true,
            "--legacy-collection-auto-select" => legacy_collection_auto_select = true,
            "--update-collection-auto-select" => update_collection_auto_select = true,
            "--update-collection-direct-tabs" => update_collection_direct_tabs = true,
            "--update-collection-runtime-probe" => update_collection_runtime_probe = true,
            "--update-collection-population-probe" => update_collection_population_probe = true,
            "--unlock-collection-heroes" => unlock_collection_heroes = true,
            "--unlock-hero-ownership" => unlock_hero_ownership = true,
            "--unlock-skin-ownership" => unlock_skin_ownership = true,
            "--unlock-karma" => unlock_karma = true,
            "--unlock-skin-emotion-visibility" => unlock_skin_emotion_visibility = true,
            "--unlock-custom-bot-availability" => unlock_custom_bot_availability = true,
            "--init-custom-bot-defaults" => init_custom_bot_defaults = true,
            "--unlock-custom-draft-heroes" => unlock_custom_draft_heroes = true,
            "--unlock-custom-draft-skins" => unlock_custom_draft_skins = true,
            "--unlock-lobby-skin-equip" => unlock_lobby_skin_equip = true,
            "--probe-lobby-skin-equip" => probe_lobby_skin_equip = true,
            "--collection-lifecycle-select" => collection_lifecycle_select = true,
            "--skip-onboarding" => skip_onboarding = true,
            "--enable-mm-accept-popup" => enable_mm_accept_popup = true,
            "--install-id-hex" => {
                install_id_hex = Some(next_value(&mut arguments, "--install-id-hex")?)
            }
            _ => return Err(format!("unknown argument: {argument}")),
        }
    }
    Ok(Config {
        input: input.ok_or_else(|| "missing required --input".to_string())?,
        output: output.ok_or_else(|| "missing required --output".to_string())?,
        cdn_url,
        overwrite,
        guest,
        direct_login,
        local_token,
        multi_instance,
        auto_start,
        install_id,
        install_id_hex,
        collection_auto_select,
        legacy_collection_auto_select,
        update_collection_auto_select,
        update_collection_direct_tabs,
        update_collection_runtime_probe,
        update_collection_population_probe,
        unlock_collection_heroes,
        unlock_hero_ownership,
        unlock_skin_ownership,
        unlock_karma,
        unlock_skin_emotion_visibility,
        unlock_custom_bot_availability,
        init_custom_bot_defaults,
        unlock_custom_draft_heroes,
        unlock_custom_draft_skins,
        unlock_lobby_skin_equip,
        probe_lobby_skin_equip,
        collection_lifecycle_select,
        skip_onboarding,
        enable_mm_accept_popup,
    })
}

fn next_value(
    arguments: &mut impl Iterator<Item = String>,
    option: &str,
) -> Result<String, String> {
    arguments
        .next()
        .ok_or_else(|| format!("missing value after {option}"))
}

fn print_help() {
    println!(
        "patch_client --input ORIGINAL.exe --output PATCHED.exe --cdn-url http://HOST:PORT/ [--guest] [--direct-login] [--local-token] [--multi-instance] [--auto-start] [--install-id [--install-id-hex HEX32]] [--collection-auto-select [--collection-lifecycle-select]] [--skip-onboarding] [--enable-mm-accept-popup]\n\
         patch_client --input CURRENT.exe --output PATCHED.exe --update-collection-auto-select [--collection-lifecycle-select] [--skip-onboarding] [--overwrite]\n\
         patch_client --input TRIPLE.exe --output PATCHED.exe --update-collection-direct-tabs [--overwrite]\n\
         patch_client --input DIRECT_TABS.exe --output PROBE.exe --update-collection-runtime-probe [--overwrite]\n\
         patch_client --input RUNTIME_PROBE.exe --output POPULATION_PROBE.exe --update-collection-population-probe [--overwrite]\n\
         patch_client --input RUNTIME_PROBE.exe --output COLLECTION_UNLOCKED.exe --unlock-collection-heroes [--overwrite]\n\
         patch_client --input COLLECTION_UNLOCKED.exe --output HERO_OWNERSHIP.exe --unlock-hero-ownership [--overwrite]\n\
         patch_client --input HERO_OWNERSHIP.exe --output SKIN_OWNERSHIP.exe --unlock-skin-ownership [--overwrite]\n\
         patch_client --input SKIN_OWNERSHIP.exe --output KARMA_UNLOCKED.exe --unlock-karma [--overwrite]\n\
         patch_client --input KARMA_UNLOCKED.exe --output CONTENT_UNLOCKED.exe --unlock-skin-emotion-visibility [--overwrite]\n\
         patch_client --input CONTENT_UNLOCKED.exe --output CUSTOM_BOT_AVAILABILITY.exe --unlock-custom-bot-availability [--overwrite]\n\
         patch_client --input BOT_AVAILABILITY.exe --output BOT_DEFAULTS.exe --init-custom-bot-defaults [--overwrite]\n\
         patch_client --input BOT_DEFAULTS.exe --output CUSTOM_DRAFT_ACCESS.exe --unlock-custom-draft-heroes [--overwrite]\n\
         patch_client --input CUSTOM_DRAFT_ACCESS.exe --output CUSTOM_DRAFT_SKINS.exe --unlock-custom-draft-skins [--overwrite]\n\
         patch_client --input CUSTOM_DRAFT_SKINS.exe --output LOBBY_SKIN_EQUIP.exe --unlock-lobby-skin-equip [--overwrite]\n\
         patch_client --input LOBBY_SKIN_EQUIP.exe --output LOBBY_SKIN_EQUIP_PROBE.exe --probe-lobby-skin-equip [--overwrite]\n\
         \n\
         The default mode requires the analyzed original Overprime SHA-256. The output is a separate file.\n\
         --guest selects the client's existing Guest SDK channel.\n\
         --direct-login jumps to the direct Steam/Epic token login path.\n\
         --local-token replaces platform authentication with a local credential; requires --direct-login.\n\
         --multi-instance follows the existing success branches when the application mutex is unavailable or already exists.\n\
         --auto-start calls the existing TryLogin callback while constructing LoginUI, replacing ShowSDKWebViewNotice.\n\
         --install-id replaces the machine ID with a random UUIDv4 and keeps Unreal NULL identity on the same ID.\n\
         --install-id-hex supplies a deterministic 32-digit hexadecimal ID for testing; requires --install-id.\n\
         --collection-auto-select establishes the common local hero selection before collection tab refresh.\n\
         --legacy-collection-auto-select uses the historical 85-byte hook with --collection-auto-select so the following selective update can reproduce the exact deployed chain; it excludes lifecycle, onboarding, auto-start and all selective modes.\n\
         --collection-lifecycle-select deduplicates selection from the populated-list lifecycle; requires the corresponding original or selective collection option.\n\
         --update-collection-auto-select updates only the previous collection hook on SHA-256 64f97625534afccb79e562823eb8404f6951f43128dd5b8c38589123ede1d641; --collection-lifecycle-select and --skip-onboarding are the only compatible patch options.\n\
         --skip-onboarding skips automatic login checkpoints only when tutorial_state is 4; manual tutorial replay remains available.\n\
         --update-collection-direct-tabs updates only SHA-256 1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7 with direct Vista, Aspectos and Gesto fixes; it adds one .oprev executable section and accepts no other patch option.\n\
         --update-collection-runtime-probe adds observation-only logging to SHA-256 585d9ccb699e772d67b49871a87f4f8ec9bc5820520df7964b6bdf7c434a8cee using a separate .oplog section; it accepts no other patch option.\n\
         --update-collection-population-probe adds read-only catalog/filter/panel observation to SHA-256 52adeea141cee11a099ac10994e647dd34b0bd397fe4b72ec6e83bd6873782c4 using .oplist; it accepts no other patch option.\n\
         --unlock-collection-heroes applies local collection policy to SHA-256 52adeea141cee11a099ac10994e647dd34b0bd397fe4b72ec6e83bd6873782c4 by replacing only the disabled-rejection JNZ at raw 0x197f19b with six NOPs; it accepts no other patch option.\n\
         --unlock-hero-ownership updates only SHA-256 8c82db7bbe592ef4010619da9683b377eddd4bf4dd1c42ab2768ff6853d8c154, requires the exact HasHero context and replaces only JZ 74 0F with JMP EB 0F at raw 0x14ebda4; it accepts no other patch option.\n\
         --unlock-skin-ownership updates only SHA-256 0d278cba298d35bcf15aa8bb1443ce4111de995516d7296bff719a57b79cf18e, requires the HasHero EB byte and replaces only the HasSkin JNZ 75 60 at raw 0x14ec2ee with two NOPs; it accepts no other patch option.\n\
         --unlock-karma updates only SHA-256 27429f3eb672a090e05af23dc8647d6f65561cc97bae83f07ca67a0621c70d52, requires hero/skin/collection preconditions and changes four positions at the PC159, draft and collection level gates; it accepts no other patch option.\n\
         --unlock-skin-emotion-visibility updates only SHA-256 cad11569b9b0c910e9cfab9bb7dfb8352e6ea7d5629ac60960b07e8ba38434d4, requires Karma/hero/skin preconditions and both exact 16-byte contexts, and replaces the Aspectos/Gesto disabled-rejection branches with six NOPs each; it accepts no other patch option.\n\
         --unlock-custom-bot-availability updates only SHA-256 4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27, requires the exact 38-byte filter window at VA 0x14145c9e1 and replaces only 74 40 at raw 0x145c001 (VA 0x14145ca01/RVA 0x145ca01) with two NOPs; it accepts no other patch option.\n\
         --init-custom-bot-defaults updates only SHA-256 2340c242af49d6b0acd148c940ef8bef49ed96787efafdb78c89c2f89b5e7f11, requires both availability NOPs and routes empty-slot clicks through native SetBot with valid-list random selection; it uses verified .oplog tail space and accepts no other patch option.\n\
         --unlock-custom-draft-heroes updates only SHA-256 87f4b44d58381713a27f6f6ddaaaa634ed463cdb4ca4667a39bf4548a46e42d3, preserves AddBot availability/defaults/cave and Karma, replaces the draft-grid disabled JNZ with six NOPs and changes only the Custom bot wrapper activation JNZ 75 0b to EB 0b; it accepts no other patch option.\n\
         --unlock-custom-draft-skins updates only SHA-256 980f29f04224becb24c7903e7b3e179d97e8db75a5e48313bb6a6d018dac2caf, requires the complete draft-access state and replaces only the two draft skin-population disabled branches with NOPs; HeroGroupID, HeroSkinData, catalog IDs, HasSkin/inventory, card state, skin bans, selection RPC/PlayerState and Karma stay intact; it accepts no other patch option.\n\
         --unlock-lobby-skin-equip updates only SHA-256 d88b86a9d6b7a4da9b668ab054b7bf2fa1fdebed2900d0cb2e854f1478721a10, preserves the complete custom-draft-skins chain and adds only a conditional fallback from zero pending HeroID to the real Collection_Hero HeroID before the existing equip request; nonzero pending, preview SkinID, HasSkin/inventory, zero-ID rejection, request construction and server validation stay intact; it accepts no other patch option.\n\
         --probe-lobby-skin-equip updates only SHA-256 131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e with read-only OPRP0006 records for tab2, Equipment binding/click and handler markers; it reuses the existing .oplog sequence/writer/path, preserves AddBot defaults and every prior patch, and accepts no other patch option.\n\
         --enable-mm-accept-popup works in original/default mode and invokes MainLobbyComponent.OpenPopup(2) from OnMatchClientDataEvent only for DL=EMMSE_JustMatched(1), before the native Blueprint callback; acceptance remains manual, no logging/probe section is added and selective modes are incompatible.\n\
         UUID version and variant bits are normalized. Use --overwrite to replace an existing output file."
    );
}

fn validate_legacy_collection_auto_select(config: &Config) -> Result<(), String> {
    if !config.legacy_collection_auto_select {
        return Ok(());
    }
    let selective = config.update_collection_auto_select
        || config.update_collection_direct_tabs
        || config.update_collection_runtime_probe
        || config.update_collection_population_probe
        || config.unlock_collection_heroes
        || config.unlock_hero_ownership
        || config.unlock_skin_ownership
        || config.unlock_karma
        || config.unlock_skin_emotion_visibility
        || config.unlock_custom_bot_availability
        || config.init_custom_bot_defaults
        || config.unlock_custom_draft_heroes
        || config.unlock_custom_draft_skins
        || config.unlock_lobby_skin_equip
        || config.probe_lobby_skin_equip;
    if !config.collection_auto_select
        || config.collection_lifecycle_select
        || config.skip_onboarding
        || config.auto_start
        || selective
    {
        return Err(
            "--legacy-collection-auto-select requires --collection-auto-select and excludes lifecycle, onboarding, auto-start and all selective modes"
                .into(),
        );
    }
    Ok(())
}

fn validate_mm_accept_popup_mode(config: &Config) -> Result<(), String> {
    if !config.enable_mm_accept_popup {
        return Ok(());
    }
    let selective = config.update_collection_auto_select
        || config.update_collection_direct_tabs
        || config.update_collection_runtime_probe
        || config.update_collection_population_probe
        || config.unlock_collection_heroes
        || config.unlock_hero_ownership
        || config.unlock_skin_ownership
        || config.unlock_karma
        || config.unlock_skin_emotion_visibility
        || config.unlock_custom_bot_availability
        || config.init_custom_bot_defaults
        || config.unlock_custom_draft_heroes
        || config.unlock_custom_draft_skins
        || config.unlock_lobby_skin_equip
        || config.probe_lobby_skin_equip;
    if selective {
        return Err(
            "--enable-mm-accept-popup is available only in original/default mode and cannot be combined with selective update, unlock or probe options"
                .into(),
        );
    }
    Ok(())
}

fn validate_url(url: &str) -> Result<(), String> {
    if !url.starts_with("http://") {
        return Err("--cdn-url must start with http://".into());
    }
    if !url.ends_with('/') {
        return Err("--cdn-url must end with /".into());
    }
    if !url.is_ascii()
        || url
            .chars()
            .any(|character| character.is_whitespace() || character.is_control())
    {
        return Err("--cdn-url must contain printable ASCII without whitespace".into());
    }
    if utf16_z(url).len() > utf16_z(PRIMARY_CDN).len()
        || utf16_z(url).len() > utf16_z(SECONDARY_CDN).len()
    {
        return Err(format!(
            "--cdn-url is too long; maximum {} UTF-16 code units including the terminator",
            (utf16_z(PRIMARY_CDN).len().min(utf16_z(SECONDARY_CDN).len()) / 2) - 1
        ));
    }
    Ok(())
}

fn utf16_z(value: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity((value.len() + 1) * 2);
    for unit in value.encode_utf16().chain(std::iter::once(0)) {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    bytes
}

fn find_occurrences<'a>(haystack: &'a [u8], needle: &'a [u8]) -> impl Iterator<Item = usize> + 'a {
    haystack
        .windows(needle.len())
        .enumerate()
        .filter_map(move |(index, window)| (window == needle).then_some(index))
}

fn find_unique(haystack: &[u8], needle: &[u8], label: &str) -> Result<usize, String> {
    let mut occurrences = find_occurrences(haystack, needle);
    let first = occurrences
        .next()
        .ok_or_else(|| format!("{label} string not found"))?;
    if let Some(second) = occurrences.next() {
        return Err(format!(
            "{label} string is not unique; second occurrence at 0x{second:x}"
        ));
    }
    Ok(first)
}

fn parse_install_id_hex(value: &str) -> Result<[u8; 16], String> {
    if value.len() != 32 || !value.is_ascii() {
        return Err(
            "--install-id-hex must contain exactly 32 hexadecimal digits without hyphens".into(),
        );
    }
    let mut id = [0u8; 16];
    for (index, byte) in id.iter_mut().enumerate() {
        *byte = (hex_nibble(value.as_bytes()[index * 2])? << 4)
            | hex_nibble(value.as_bytes()[index * 2 + 1])?;
    }
    Ok(id)
}

fn hex_nibble(value: u8) -> Result<u8, String> {
    match value {
        b'0'..=b'9' => Ok(value - b'0'),
        b'a'..=b'f' => Ok(value - b'a' + 10),
        b'A'..=b'F' => Ok(value - b'A' + 10),
        _ => Err("--install-id-hex must contain only hexadecimal digits".into()),
    }
}

fn random_install_id() -> Result<[u8; 16], String> {
    let mut id = [0u8; 16];
    fill_os_random(&mut id)?;
    Ok(id)
}

#[cfg(windows)]
fn fill_os_random(bytes: &mut [u8]) -> Result<(), String> {
    const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x00000002;
    let length =
        u32::try_from(bytes.len()).map_err(|_| "random buffer is too large".to_string())?;
    let status = unsafe {
        BCryptGenRandom(
            std::ptr::null_mut(),
            bytes.as_mut_ptr(),
            length,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    if status != 0 {
        return Err(format!(
            "BCryptGenRandom failed: NTSTATUS 0x{:08x}",
            status as u32
        ));
    }
    Ok(())
}

#[cfg(not(windows))]
fn fill_os_random(bytes: &mut [u8]) -> Result<(), String> {
    use std::io::Read;
    let mut source = fs::File::open("/dev/urandom")
        .map_err(|error| format!("cannot open /dev/urandom: {error}"))?;
    source
        .read_exact(bytes)
        .map_err(|error| format!("cannot read /dev/urandom: {error}"))
}

fn normalize_uuid_v4(id: &mut [u8; 16]) {
    id[6] = (id[6] & 0x0f) | 0x40;
    id[8] = (id[8] & 0x3f) | 0x80;
}

fn install_id_getter_code(id: [u8; 16]) -> Vec<u8> {
    let mut raw = [0u8; 16];
    for word in 0..4 {
        for byte in 0..4 {
            raw[word * 4 + byte] = id[word * 4 + 3 - byte];
        }
    }
    let mut code = Vec::with_capacity(31);
    code.extend_from_slice(&[0x48, 0xb8]);
    code.extend_from_slice(&raw[..8]);
    code.extend_from_slice(&[0x48, 0x89, 0x01, 0x48, 0xb8]);
    code.extend_from_slice(&raw[8..]);
    code.extend_from_slice(&[0x48, 0x89, 0x41, 0x08, 0x48, 0x8b, 0xc1, 0xc3]);
    code
}

fn apply_install_id_patch(executable: &mut [u8], id: [u8; 16]) -> Result<(usize, usize), String> {
    const GETTER_ORIGINAL: &[u8] = &[
        0x48, 0x89, 0x5c, 0x24, 0x10, 0x48, 0x89, 0x74, 0x24, 0x18, 0x55, 0x57, 0x41, 0x56, 0x48,
        0x8b, 0xec, 0x48, 0x83, 0xec, 0x60, 0x8b, 0x05, 0x59, 0x7a, 0x49, 0x04, 0x45, 0x33, 0xf6,
    ];
    const STABLE_NULL_ID_CONTEXT: &[u8] = &[
        0x80, 0x3d, 0x11, 0xc1, 0xa3, 0x04, 0x00, 0x4c, 0x8b, 0x7c, 0x24, 0x50, 0x75, 0x4d, 0x84,
        0xc0, 0x75, 0x49,
    ];
    if id[6] >> 4 != 4 || id[8] & 0xc0 != 0x80 {
        return Err("install ID is not UUIDv4 with the RFC variant".into());
    }

    let getter_offset = find_unique(executable, GETTER_ORIGINAL, "machine ID getter")?;
    if getter_offset != 0x1c68820 {
        return Err(format!(
            "machine ID getter is at an unexpected file offset: 0x{getter_offset:x}"
        ));
    }
    let replacement = install_id_getter_code(id);
    executable[getter_offset..getter_offset + replacement.len()].copy_from_slice(&replacement);

    let stable_context = find_unique(executable, STABLE_NULL_ID_CONTEXT, "stable NULL ID branch")?;
    let stable_branch = stable_context + 12;
    if stable_branch != 0x13b0c04 {
        return Err(format!(
            "stable NULL ID branch is at an unexpected file offset: 0x{stable_branch:x}"
        ));
    }
    executable[stable_branch..stable_branch + 2].copy_from_slice(&[0xeb, 0x4d]);

    if &executable[getter_offset..getter_offset + replacement.len()] != replacement
        || &executable[stable_branch..stable_branch + 2] != [0xeb, 0x4d]
    {
        return Err("install ID verification failed".into());
    }
    Ok((getter_offset, stable_branch))
}

fn validate_selective_collection_update(config: &Config) -> Result<(), String> {
    if config.collection_auto_select {
        return Err(
            "--update-collection-auto-select cannot be combined with --collection-auto-select"
                .into(),
        );
    }
    if config.cdn_url.is_some()
        || config.guest
        || config.direct_login
        || config.local_token
        || config.multi_instance
        || config.auto_start
        || config.install_id
        || config.install_id_hex.is_some()
    {
        return Err(
            "--update-collection-auto-select accepts only --collection-lifecycle-select and --skip-onboarding as additional patch options; --cdn-url, Guest, login, multi-instance, auto-start and install-ID options are incompatible"
                .into(),
        );
    }
    Ok(())
}

fn run_selective_collection_update(config: &Config) -> Result<(), String> {
    let mut executable = fs::read(&config.input)
        .map_err(|error| format!("cannot read {}: {error}", config.input.display()))?;
    if collection_auto_select_has_new_patch(&executable) {
        return Err(
            "collection auto-select fix is already applied; refusing a silent idempotent update"
                .into(),
        );
    }
    let original_hash = hex(&sha256(&executable));
    if original_hash != COLLECTION_AUTO_SELECT_BASE_SHA256 {
        return Err(format!(
            "unexpected selective input SHA-256: {original_hash}; expected {COLLECTION_AUTO_SELECT_BASE_SHA256}"
        ));
    }

    let before = executable.clone();
    upgrade_collection_auto_select_patch(&mut executable)?;
    let collection_lifecycle_offsets = if config.collection_lifecycle_select {
        Some(apply_collection_lifecycle_select_patch(&mut executable)?)
    } else {
        None
    };
    let onboarding_skip_offsets = if config.skip_onboarding {
        Some(apply_relocated_onboarding_skip_patch(&mut executable)?)
    } else {
        None
    };
    let mut allowed_changes = vec![
        (
            COLLECTION_AUTO_SELECT_HOOK_OFFSET,
            COLLECTION_AUTO_SELECT_HOOK_REPLACEMENT.len(),
        ),
        (
            COLLECTION_AUTO_SELECT_OLD_HOOK_OFFSET,
            COLLECTION_AUTO_SELECT_OLD_HOOK_ORIGINAL.len(),
        ),
        (
            COLLECTION_AUTO_SELECT_STUB_OFFSET,
            COLLECTION_AUTO_SELECT_STUB.len(),
        ),
    ];
    if collection_lifecycle_offsets.is_some() {
        allowed_changes.push((COLLECTION_LIFECYCLE_HOOK_OFFSET, 5));
        allowed_changes.push((
            COLLECTION_LIFECYCLE_STUB_OFFSET,
            COLLECTION_LIFECYCLE_STUB.len(),
        ));
    }
    if onboarding_skip_offsets.is_some() {
        allowed_changes.push((ONBOARDING_SKIP_HOOK_OFFSET, 5));
        allowed_changes.push((
            ONBOARDING_SKIP_RELOCATED_STUB_OFFSET,
            ONBOARDING_SKIP_STUB.len(),
        ));
    }
    verify_changes_within(&before, &executable, &allowed_changes)?;

    let patched_hash = hex(&sha256(&executable));
    if !config.skip_onboarding
        && !config.collection_lifecycle_select
        && patched_hash != COLLECTION_AUTO_SELECT_PATCHED_SHA256
    {
        return Err(format!(
            "unexpected selective output SHA-256: {patched_hash}; expected {COLLECTION_AUTO_SELECT_PATCHED_SHA256}"
        ));
    }
    if config.skip_onboarding && config.collection_lifecycle_select {
        if patched_hash != COLLECTION_LIFECYCLE_TRIPLE_SHA256 {
            return Err(format!(
                "unexpected selective triple output SHA-256: {patched_hash}; expected {COLLECTION_LIFECYCLE_TRIPLE_SHA256}; refusing to write it"
            ));
        }
        let changed_positions = before
            .iter()
            .zip(&executable)
            .filter(|(old, new)| old != new)
            .count();
        if changed_positions != COLLECTION_LIFECYCLE_TRIPLE_CHANGED_POSITIONS {
            return Err(format!(
                "unexpected selective triple change count: {changed_positions}; expected {COLLECTION_LIFECYCLE_TRIPLE_CHANGED_POSITIONS}; refusing to write it"
            ));
        }
    }
    if let Some(parent) = config.output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(&config.output, &executable)
        .map_err(|error| format!("cannot write {}: {error}", config.output.display()))?;

    println!("mode=selective_collection_auto_select");
    println!("original_sha256={original_hash}");
    println!("patched_sha256={patched_hash}");
    println!("collection_auto_select_hook_offset=0x{COLLECTION_AUTO_SELECT_HOOK_OFFSET:x}");
    println!("collection_auto_select_old_hook_offset=0x{COLLECTION_AUTO_SELECT_OLD_HOOK_OFFSET:x}");
    println!("collection_auto_select_stub_offset=0x{COLLECTION_AUTO_SELECT_STUB_OFFSET:x}");
    if let Some((hook_offset, stub_offset)) = collection_lifecycle_offsets {
        println!("collection_lifecycle_hook_offset=0x{hook_offset:x}");
        println!("collection_lifecycle_stub_offset=0x{stub_offset:x}");
    }
    if let Some((hook_offset, stub_offset)) = onboarding_skip_offsets {
        println!("onboarding_skip_hook_offset=0x{hook_offset:x}");
        println!("onboarding_skip_stub_offset=0x{stub_offset:x}");
    }
    println!("output={}", config.output.display());
    Ok(())
}

fn validate_selective_direct_tabs(config: &Config) -> Result<(), String> {
    if config.update_collection_auto_select
        || config.collection_auto_select
        || config.collection_lifecycle_select
        || config.skip_onboarding
        || config.cdn_url.is_some()
        || config.guest
        || config.direct_login
        || config.local_token
        || config.multi_instance
        || config.auto_start
        || config.install_id
        || config.install_id_hex.is_some()
    {
        return Err(
            "--update-collection-direct-tabs accepts no other patch option; start from the exact deployed triple and use only --input/--output/--overwrite"
                .into(),
        );
    }
    Ok(())
}

fn run_selective_direct_tabs(config: &Config) -> Result<(), String> {
    let mut executable = fs::read(&config.input)
        .map_err(|error| format!("cannot read {}: {error}", config.input.display()))?;
    let original_hash = hex(&sha256(&executable));
    if original_hash == COLLECTION_DIRECT_TABS_PATCHED_SHA256 {
        return Err("collection direct tabs fix is already applied".into());
    }
    if original_hash != COLLECTION_DIRECT_TABS_BASE_SHA256 {
        return Err(format!(
            "unexpected direct-tabs input SHA-256: {original_hash}; expected {COLLECTION_DIRECT_TABS_BASE_SHA256}"
        ));
    }
    let before = executable.clone();
    let layout = inspect_direct_tabs_pe(&before)?;
    apply_aspectos_gesto_direct_patches(&mut executable)?;
    let ag_hash = hex(&sha256(&executable));
    if ag_hash != COLLECTION_DIRECT_TABS_AG_SHA256 {
        return Err(format!(
            "unexpected Aspectos+Gesto control SHA-256: {ag_hash}; expected {COLLECTION_DIRECT_TABS_AG_SHA256}"
        ));
    }
    let ag_changed = before
        .iter()
        .zip(&executable)
        .filter(|(old, new)| old != new)
        .count();
    if ag_changed != DIRECT_TABS_AG_CHANGED_POSITIONS {
        return Err(format!(
            "unexpected Aspectos+Gesto change count: {ag_changed}; expected {DIRECT_TABS_AG_CHANGED_POSITIONS}"
        ));
    }

    let vista_stub = relocated_vista_direct_stub()?;
    require_region(
        &executable,
        DIRECT_TABS_VISTA_HOOK_OFFSET,
        DIRECT_TABS_VISTA_HOOK_ORIGINAL,
        "direct Vista hook",
    )?;
    executable[DIRECT_TABS_VISTA_HOOK_OFFSET..DIRECT_TABS_VISTA_HOOK_OFFSET + 6]
        .copy_from_slice(DIRECT_TABS_VISTA_HOOK_REPLACEMENT);
    verify_branch(
        &executable,
        DIRECT_TABS_VISTA_HOOK_OFFSET,
        0xe9,
        DIRECT_TABS_SECTION_VA,
        "direct Vista relocated hook",
    )?;

    let output = build_oprev_image(&before, &executable, &vista_stub, &layout)?;
    verify_direct_tabs_output(&before, &output, &vista_stub, &layout)?;
    let patched_hash = hex(&sha256(&output));
    if patched_hash != COLLECTION_DIRECT_TABS_PATCHED_SHA256 {
        return Err(format!(
            "unexpected direct-tabs output SHA-256: {patched_hash}; expected {COLLECTION_DIRECT_TABS_PATCHED_SHA256}; refusing to write it"
        ));
    }
    if let Some(parent) = config.output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(&config.output, &output)
        .map_err(|error| format!("cannot write {}: {error}", config.output.display()))?;

    println!("mode=selective_collection_direct_tabs");
    println!("original_sha256={original_hash}");
    println!("aspectos_gesto_sha256={ag_hash}");
    println!("patched_sha256={patched_hash}");
    println!("oprev_raw_offset=0x{DIRECT_TABS_SECTION_RAW_OFFSET:x}");
    println!("oprev_rva=0x{DIRECT_TABS_SECTION_RVA:x}");
    println!("oprev_stub_va=0x{DIRECT_TABS_SECTION_VA:x}");
    println!("oprev_certificate_copy_offset=0x{DIRECT_TABS_CERTIFICATE_COPY_OFFSET:x}");
    println!("output={}", config.output.display());
    Ok(())
}

fn apply_direct_tabs_patch(
    executable: &mut [u8],
    offset: usize,
    original: Option<&[u8]>,
    replacement: &[u8],
    label: &str,
) -> Result<(), String> {
    if let Some(original) = original {
        require_region(executable, offset, original, label)?;
    } else {
        let cave = executable
            .get(offset..offset.saturating_add(replacement.len()))
            .ok_or_else(|| format!("{label} cave is outside the file"))?;
        if cave.iter().any(|byte| *byte != 0xcc) {
            return Err(format!("{label} cave is not INT3 padding"));
        }
    }
    let target = executable
        .get_mut(offset..offset.saturating_add(replacement.len()))
        .ok_or_else(|| format!("{label} replacement is outside the file"))?;
    target.copy_from_slice(replacement);
    require_region(
        executable,
        offset,
        replacement,
        "written direct-tabs region",
    )
}

fn apply_aspectos_gesto_direct_patches(executable: &mut [u8]) -> Result<(), String> {
    apply_direct_tabs_patch(
        executable,
        DIRECT_ASPECTOS_OPEN_HOOK_OFFSET,
        Some(&[0xe8, 0x1d, 0xbb, 0x04, 0x00]),
        &[0xe8, 0xa5, 0x0e, 0xc4, 0xfe],
        "Aspectos open hook",
    )?;
    apply_direct_tabs_patch(
        executable,
        DIRECT_ASPECTOS_OPEN_STUB_OFFSET,
        None,
        DIRECT_ASPECTOS_OPEN_STUB,
        "Aspectos open stub",
    )?;
    apply_direct_tabs_patch(
        executable,
        DIRECT_ASPECTOS_RECEIVER_HOOK_OFFSET,
        Some(&[0x48, 0x8b, 0x5c, 0x24, 0x48]),
        &[0xe8, 0xd8, 0xa0, 0xc6, 0xfe],
        "Aspectos receiver hook",
    )?;
    apply_direct_tabs_patch(
        executable,
        DIRECT_ASPECTOS_RECEIVER_STUB_OFFSET,
        None,
        DIRECT_ASPECTOS_RECEIVER_STUB,
        "Aspectos receiver stub",
    )?;
    apply_direct_tabs_patch(
        executable,
        DIRECT_GESTO_OPEN_HOOK_OFFSET,
        Some(&[0xe8, 0x52, 0x8d, 0x04, 0x00]),
        &[0xe8, 0x12, 0x0f, 0xc4, 0xfe],
        "Gesto open hook",
    )?;
    apply_direct_tabs_patch(
        executable,
        DIRECT_GESTO_OPEN_STUB_OFFSET,
        None,
        DIRECT_GESTO_OPEN_STUB,
        "Gesto open stub",
    )?;
    apply_direct_tabs_patch(
        executable,
        DIRECT_GESTO_RECEIVER_HOOK_OFFSET,
        Some(&[0xe8, 0xe6, 0x10, 0x00, 0x00]),
        &[0xe8, 0xbe, 0x07, 0xc4, 0xfe],
        "Gesto receiver hook",
    )?;
    apply_direct_tabs_patch(
        executable,
        DIRECT_GESTO_RECEIVER_STUB_OFFSET,
        None,
        DIRECT_GESTO_RECEIVER_STUB,
        "Gesto receiver stub",
    )?;
    verify_aspectos_gesto_direct_branches(executable)
}

fn verify_aspectos_gesto_direct_branches(executable: &[u8]) -> Result<(), String> {
    for (offset, target) in [
        (
            DIRECT_ASPECTOS_OPEN_HOOK_OFFSET,
            raw_to_va(DIRECT_ASPECTOS_OPEN_STUB_OFFSET),
        ),
        (
            DIRECT_ASPECTOS_RECEIVER_HOOK_OFFSET,
            raw_to_va(DIRECT_ASPECTOS_RECEIVER_STUB_OFFSET),
        ),
        (
            DIRECT_GESTO_OPEN_HOOK_OFFSET,
            raw_to_va(DIRECT_GESTO_OPEN_STUB_OFFSET),
        ),
        (
            DIRECT_GESTO_RECEIVER_HOOK_OFFSET,
            raw_to_va(DIRECT_GESTO_RECEIVER_STUB_OFFSET),
        ),
    ] {
        verify_branch(executable, offset, 0xe8, target, "direct A+G hook")?;
    }
    for (stub, offset, target) in [
        (DIRECT_ASPECTOS_OPEN_STUB_OFFSET, 0x41, 0x141501e00),
        (DIRECT_ASPECTOS_OPEN_STUB_OFFSET, 0x50, 0x14194ef00),
        (DIRECT_ASPECTOS_OPEN_STUB_OFFSET, 0x60, 0x141938f80),
        (DIRECT_ASPECTOS_OPEN_STUB_OFFSET, 0x71, 0x141501e00),
        (DIRECT_ASPECTOS_RECEIVER_STUB_OFFSET, 0x10, 0x143156e50),
        (DIRECT_ASPECTOS_RECEIVER_STUB_OFFSET, 0x38, 0x1414ddc50),
        (DIRECT_ASPECTOS_RECEIVER_STUB_OFFSET, 0x5b, 0x141980ae0),
        (DIRECT_GESTO_OPEN_STUB_OFFSET, 0x41, 0x141501e00),
        (DIRECT_GESTO_OPEN_STUB_OFFSET, 0x50, 0x14194ef00),
        (DIRECT_GESTO_OPEN_STUB_OFFSET, 0x60, 0x141938f80),
        (DIRECT_GESTO_OPEN_STUB_OFFSET, 0x71, 0x141501e00),
        (DIRECT_GESTO_RECEIVER_STUB_OFFSET, 0x04, 0x1419368a0),
        (DIRECT_GESTO_RECEIVER_STUB_OFFSET, 0x10, 0x143156e50),
        (DIRECT_GESTO_RECEIVER_STUB_OFFSET, 0x38, 0x1414ddc50),
        (DIRECT_GESTO_RECEIVER_STUB_OFFSET, 0x5d, 0x14197dd30),
    ] {
        verify_branch(executable, stub + offset, 0xe8, target, "direct A+G call")?;
    }
    verify_branch(
        executable,
        DIRECT_ASPECTOS_OPEN_STUB_OFFSET + 0x7f,
        0xe9,
        0x141980ae0,
        "Aspectos open continuation",
    )?;
    verify_branch(
        executable,
        DIRECT_GESTO_OPEN_STUB_OFFSET + 0x81,
        0xe9,
        0x14197dd30,
        "Gesto open continuation",
    )
}

fn relocated_vista_direct_stub() -> Result<Vec<u8>, String> {
    let mut stub = DIRECT_VISTA_STUB_TEMPLATE.to_vec();
    for (offset, target) in [
        (0x15, 0x1414ddc50),
        (0xa8, 0x14194ef00),
        (0xd1, 0x141501e00),
        (0xe6, 0x14197f7e0),
    ] {
        write_branch(
            &mut stub,
            offset,
            DIRECT_TABS_SECTION_VA + offset as u64,
            0xe8,
            target,
            "relocated Vista call",
        )?;
    }
    write_conditional_branch_at(
        &mut stub,
        0xf5,
        DIRECT_TABS_SECTION_VA + 0xf5,
        0x84,
        0x141935133,
        "relocated Vista same-tab branch",
    )?;
    write_branch(
        &mut stub,
        0xfb,
        DIRECT_TABS_SECTION_VA + 0xfb,
        0xe9,
        0x141934ece,
        "relocated Vista continuation",
    )?;
    verify_vista_direct_stub_at(&stub, 0, DIRECT_TABS_SECTION_VA)?;
    Ok(stub)
}

fn write_conditional_branch_at(
    bytes: &mut [u8],
    offset: usize,
    instruction_va: u64,
    condition: u8,
    target: u64,
    label: &str,
) -> Result<(), String> {
    let relative = target as i64 - (instruction_va + 6) as i64;
    let displacement =
        i32::try_from(relative).map_err(|_| format!("{label} target is outside rel32 range"))?;
    let instruction = bytes
        .get_mut(offset..offset.saturating_add(6))
        .ok_or_else(|| format!("{label} is outside the buffer"))?;
    instruction[0] = 0x0f;
    instruction[1] = condition;
    instruction[2..6].copy_from_slice(&displacement.to_le_bytes());
    Ok(())
}

fn conditional_branch_target_at(
    bytes: &[u8],
    offset: usize,
    instruction_va: u64,
    condition: u8,
    label: &str,
) -> Result<u64, String> {
    let instruction = bytes
        .get(offset..offset.saturating_add(6))
        .ok_or_else(|| format!("{label} is outside the file"))?;
    if instruction[0] != 0x0f || instruction[1] != condition {
        return Err(format!("{label} has an unexpected opcode"));
    }
    let displacement = i32::from_le_bytes(instruction[2..6].try_into().unwrap()) as i64;
    let target = (instruction_va + 6) as i64 + displacement;
    if target <= 0 {
        return Err(format!("{label} has an invalid target"));
    }
    Ok(target as u64)
}

fn verify_vista_direct_stub_at(
    bytes: &[u8],
    raw_offset: usize,
    stub_va: u64,
) -> Result<(), String> {
    for (offset, target) in [
        (0x15, 0x1414ddc50),
        (0xa8, 0x14194ef00),
        (0xd1, 0x141501e00),
        (0xe6, 0x14197f7e0),
    ] {
        let actual = branch_target(
            bytes,
            raw_offset + offset,
            stub_va + offset as u64,
            0xe8,
            "Vista direct call",
        )?;
        if actual != target {
            return Err(format!(
                "Vista direct call target mismatch: 0x{actual:x}; expected 0x{target:x}"
            ));
        }
    }
    for (offset, condition, target_offset) in [
        (0x0c, 0x85, 0xeb),
        (0x1d, 0x84, 0xeb),
        (0x37, 0x85, 0xbb),
        (0x4e, 0x85, 0xbb),
        (0x63, 0x84, 0x7e),
        (0x78, 0x85, 0xbb),
        (0x8f, 0x85, 0xbb),
        (0x9d, 0x84, 0xeb),
        (0xb5, 0x84, 0xeb),
        (0xe0, 0x84, 0xeb),
    ] {
        let actual = conditional_branch_target_at(
            bytes,
            raw_offset + offset,
            stub_va + offset as u64,
            condition,
            "Vista internal branch",
        )?;
        if actual != stub_va + target_offset {
            return Err("Vista internal branch target mismatch".into());
        }
    }
    if conditional_branch_target_at(
        bytes,
        raw_offset + 0xf5,
        stub_va + 0xf5,
        0x84,
        "Vista same-tab branch",
    )? != 0x141935133
    {
        return Err("Vista same-tab target mismatch".into());
    }
    if branch_target(
        bytes,
        raw_offset + 0xfb,
        stub_va + 0xfb,
        0xe9,
        "Vista different-tab continuation",
    )? != 0x141934ece
    {
        return Err("Vista different-tab target mismatch".into());
    }
    require_region(
        bytes,
        raw_offset + 0xeb,
        &[0x8b, 0x44, 0x24, 0x20, 0x48, 0x83, 0xc4, 0x40, 0x3b, 0xc6],
        "Vista EAX restoration and epilogue",
    )
}

fn verify_changes_within(
    before: &[u8],
    after: &[u8],
    allowed_changes: &[(usize, usize)],
) -> Result<(), String> {
    if before.len() != after.len() {
        return Err("selective patching changed the executable length".into());
    }
    for (offset, (&old, &new)) in before.iter().zip(after).enumerate() {
        if old != new
            && !allowed_changes
                .iter()
                .any(|&(start, length)| offset >= start && offset < start.saturating_add(length))
        {
            return Err(format!(
                "selective patching produced an unexpected difference at 0x{offset:x}"
            ));
        }
    }
    Ok(())
}

#[derive(Clone)]
struct DirectTabsSection {
    header_offset: usize,
    virtual_address: u32,
    virtual_size: u32,
    raw_offset: u32,
    raw_size: u32,
}

struct DirectTabsPeLayout {
    pe_offset: usize,
    optional_offset: usize,
    section_table_end: usize,
    checksum_offset: usize,
    security_offset_field: usize,
    security_size_field: usize,
    certificate_offset: usize,
    certificate_size: usize,
    section_alignment: usize,
    file_alignment: usize,
    sections: Vec<DirectTabsSection>,
}

fn read_u16_at(bytes: &[u8], offset: usize) -> Result<u16, String> {
    let value = bytes
        .get(offset..offset.saturating_add(2))
        .ok_or_else(|| "unexpected end of PE header".to_string())?;
    Ok(u16::from_le_bytes(value.try_into().unwrap()))
}

fn read_u32_at(bytes: &[u8], offset: usize) -> Result<u32, String> {
    let value = bytes
        .get(offset..offset.saturating_add(4))
        .ok_or_else(|| "unexpected end of PE header".to_string())?;
    Ok(u32::from_le_bytes(value.try_into().unwrap()))
}

fn write_u16_at(bytes: &mut [u8], offset: usize, value: u16) -> Result<(), String> {
    let target = bytes
        .get_mut(offset..offset.saturating_add(2))
        .ok_or_else(|| "unexpected end of PE output header".to_string())?;
    target.copy_from_slice(&value.to_le_bytes());
    Ok(())
}

fn write_u32_at(bytes: &mut [u8], offset: usize, value: u32) -> Result<(), String> {
    let target = bytes
        .get_mut(offset..offset.saturating_add(4))
        .ok_or_else(|| "unexpected end of PE output header".to_string())?;
    target.copy_from_slice(&value.to_le_bytes());
    Ok(())
}

fn align_up_usize(value: usize, alignment: usize) -> Result<usize, String> {
    if alignment == 0 || !alignment.is_power_of_two() {
        return Err("invalid PE alignment".into());
    }
    value
        .checked_add(alignment - 1)
        .map(|value| value & !(alignment - 1))
        .ok_or_else(|| "PE alignment overflow".to_string())
}

fn inspect_direct_tabs_pe(bytes: &[u8]) -> Result<DirectTabsPeLayout, String> {
    if bytes.len() != DIRECT_TABS_ORIGINAL_FILE_LENGTH {
        return Err("unexpected direct-tabs input file length".into());
    }
    let pe_offset = read_u32_at(bytes, 0x3c)? as usize;
    if read_u32_at(bytes, pe_offset)? != 0x4550 {
        return Err("invalid PE signature".into());
    }
    let optional_offset = pe_offset + 24;
    let optional_size = read_u16_at(bytes, pe_offset + 20)? as usize;
    if read_u16_at(bytes, optional_offset)? != 0x20b || optional_size != 240 {
        return Err("direct-tabs input is not the expected PE32+ image".into());
    }
    let section_count = read_u16_at(bytes, pe_offset + 6)? as usize;
    if section_count != 8 {
        return Err(format!(
            "unexpected section count {section_count}; expected 8 before adding .oprev"
        ));
    }
    let section_table = optional_offset + optional_size;
    let section_table_end = section_table + section_count * 40;
    if section_table_end != DIRECT_TABS_SECTION_HEADER_OFFSET {
        return Err("unexpected section table layout".into());
    }
    let size_of_headers = read_u32_at(bytes, optional_offset + 60)? as usize;
    let section_alignment = read_u32_at(bytes, optional_offset + 32)? as usize;
    let file_alignment = read_u32_at(bytes, optional_offset + 36)? as usize;
    if section_alignment != 0x1000 || file_alignment != 0x200 {
        return Err("unexpected PE section/file alignment".into());
    }
    let checksum_offset = optional_offset + 64;
    let security_offset_field = optional_offset + 144;
    let security_size_field = optional_offset + 148;
    let certificate_offset = read_u32_at(bytes, security_offset_field)? as usize;
    let certificate_size = read_u32_at(bytes, security_size_field)? as usize;
    if certificate_size != DIRECT_TABS_CERTIFICATE_SIZE
        || certificate_offset + certificate_size != bytes.len()
        || read_u32_at(bytes, certificate_offset)? as usize != certificate_size
    {
        return Err("unexpected Authenticode certificate/overlay layout".into());
    }

    let mut sections = Vec::new();
    let mut first_raw = usize::MAX;
    let mut last_raw_end = 0usize;
    let mut max_virtual_end = 0usize;
    for index in 0..section_count {
        let header_offset = section_table + index * 40;
        let name = bytes
            .get(header_offset..header_offset + 8)
            .ok_or_else(|| "section name outside file".to_string())?;
        if name.starts_with(b".oprev") {
            return Err(".oprev section already exists; refusing to add another".into());
        }
        let virtual_size = read_u32_at(bytes, header_offset + 8)?;
        let virtual_address = read_u32_at(bytes, header_offset + 12)?;
        let raw_size = read_u32_at(bytes, header_offset + 16)?;
        let raw_offset = read_u32_at(bytes, header_offset + 20)?;
        first_raw = first_raw.min(raw_offset as usize);
        last_raw_end = last_raw_end.max(raw_offset as usize + raw_size as usize);
        max_virtual_end =
            max_virtual_end.max(virtual_address as usize + virtual_size.max(raw_size) as usize);
        sections.push(DirectTabsSection {
            header_offset,
            virtual_address,
            virtual_size,
            raw_offset,
            raw_size,
        });
    }
    if section_table_end + 40 > first_raw
        || section_table_end + 40 > size_of_headers
        || bytes[section_table_end..section_table_end + 40]
            .iter()
            .any(|byte| *byte != 0)
        || first_raw - (section_table_end + 40) != 400
    {
        return Err("insufficient or non-empty section-table space for .oprev".into());
    }
    if last_raw_end != certificate_offset {
        return Err("unexpected data overlay in addition to the certificate".into());
    }

    let new_raw = align_up_usize(bytes.len(), file_alignment)?;
    let new_rva = align_up_usize(max_virtual_end, section_alignment)?;
    let new_size_of_image = align_up_usize(
        new_rva + DIRECT_TABS_SECTION_VIRTUAL_SIZE,
        section_alignment,
    )?;
    let new_certificate_offset = new_raw + DIRECT_TABS_SECTION_RAW_SIZE;
    if new_raw != DIRECT_TABS_SECTION_RAW_OFFSET
        || new_rva != DIRECT_TABS_SECTION_RVA as usize
        || new_size_of_image != DIRECT_TABS_SIZE_OF_IMAGE as usize
        || new_certificate_offset != DIRECT_TABS_CERTIFICATE_COPY_OFFSET
        || new_certificate_offset + certificate_size != DIRECT_TABS_FINAL_FILE_LENGTH
        || read_u32_at(bytes, optional_offset + 56)? as usize != new_rva
    {
        return Err("computed .oprev layout differs from the validated composition".into());
    }
    Ok(DirectTabsPeLayout {
        pe_offset,
        optional_offset,
        section_table_end,
        checksum_offset,
        security_offset_field,
        security_size_field,
        certificate_offset,
        certificate_size,
        section_alignment,
        file_alignment,
        sections,
    })
}

fn build_oprev_image(
    before: &[u8],
    patched: &[u8],
    vista_stub: &[u8],
    layout: &DirectTabsPeLayout,
) -> Result<Vec<u8>, String> {
    if before.len() != patched.len() || vista_stub.len() != DIRECT_TABS_SECTION_VIRTUAL_SIZE {
        return Err("invalid .oprev construction input".into());
    }
    let mut output = vec![0u8; DIRECT_TABS_SECTION_RAW_OFFSET];
    output[..patched.len()].copy_from_slice(patched);
    output.extend_from_slice(vista_stub);
    output.resize(DIRECT_TABS_CERTIFICATE_COPY_OFFSET, 0);
    output.extend_from_slice(
        &before[layout.certificate_offset..layout.certificate_offset + layout.certificate_size],
    );
    if output.len() != DIRECT_TABS_FINAL_FILE_LENGTH {
        return Err("unexpected .oprev output length".into());
    }

    write_u16_at(&mut output, layout.pe_offset + 6, 9)?;
    let size_of_code = read_u32_at(before, layout.optional_offset + 4)?;
    write_u32_at(
        &mut output,
        layout.optional_offset + 4,
        size_of_code + DIRECT_TABS_SECTION_RAW_SIZE as u32,
    )?;
    write_u32_at(
        &mut output,
        layout.optional_offset + 56,
        DIRECT_TABS_SIZE_OF_IMAGE,
    )?;
    write_u32_at(
        &mut output,
        layout.security_offset_field,
        DIRECT_TABS_CERTIFICATE_COPY_OFFSET as u32,
    )?;
    write_u32_at(
        &mut output,
        layout.security_size_field,
        layout.certificate_size as u32,
    )?;

    let header = layout.section_table_end;
    output[header..header + 40].fill(0);
    output[header..header + 6].copy_from_slice(b".oprev");
    write_u32_at(
        &mut output,
        header + 8,
        DIRECT_TABS_SECTION_VIRTUAL_SIZE as u32,
    )?;
    write_u32_at(&mut output, header + 12, DIRECT_TABS_SECTION_RVA)?;
    write_u32_at(
        &mut output,
        header + 16,
        DIRECT_TABS_SECTION_RAW_SIZE as u32,
    )?;
    write_u32_at(
        &mut output,
        header + 20,
        DIRECT_TABS_SECTION_RAW_OFFSET as u32,
    )?;
    write_u32_at(
        &mut output,
        header + 36,
        DIRECT_TABS_SECTION_CHARACTERISTICS,
    )?;
    write_u32_at(&mut output, layout.checksum_offset, 0)?;
    let checksum = pe_checksum(&output, layout.checksum_offset);
    write_u32_at(&mut output, layout.checksum_offset, checksum)?;
    Ok(output)
}

fn pe_checksum(bytes: &[u8], checksum_offset: usize) -> u32 {
    let mut sum = 0u64;
    let full_words = bytes.len() / 4;
    for index in 0..full_words {
        let offset = index * 4;
        if offset == checksum_offset {
            continue;
        }
        let word = u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
        sum = (sum & 0xffff_ffff) + word as u64 + (sum >> 32);
        if sum > 0xffff_ffff {
            sum = (sum & 0xffff_ffff) + (sum >> 32);
        }
    }
    let remainder = bytes.len() % 4;
    if remainder != 0 {
        let mut word = 0u32;
        for (index, byte) in bytes[full_words * 4..].iter().enumerate() {
            word |= (*byte as u32) << (index * 8);
        }
        sum = (sum & 0xffff_ffff) + word as u64 + (sum >> 32);
    }
    sum = (sum & 0xffff) + (sum >> 16);
    sum = (sum + (sum >> 16)) & 0xffff;
    (sum as usize + bytes.len()) as u32
}

fn verify_direct_tabs_output(
    before: &[u8],
    output: &[u8],
    vista_stub: &[u8],
    layout: &DirectTabsPeLayout,
) -> Result<(), String> {
    if output.len() != DIRECT_TABS_FINAL_FILE_LENGTH
        || read_u16_at(output, layout.pe_offset + 6)? != 9
        || read_u32_at(output, layout.optional_offset + 56)? != DIRECT_TABS_SIZE_OF_IMAGE
        || read_u32_at(output, layout.security_offset_field)? as usize
            != DIRECT_TABS_CERTIFICATE_COPY_OFFSET
        || read_u32_at(output, layout.security_size_field)? as usize != layout.certificate_size
        || read_u32_at(output, layout.checksum_offset)?
            != pe_checksum(output, layout.checksum_offset)
    {
        return Err("final PE header/checksum verification failed".into());
    }
    for section in &layout.sections {
        if read_u32_at(output, section.header_offset + 8)? != section.virtual_size
            || read_u32_at(output, section.header_offset + 12)? != section.virtual_address
            || read_u32_at(output, section.header_offset + 16)? != section.raw_size
            || read_u32_at(output, section.header_offset + 20)? != section.raw_offset
        {
            return Err("an existing PE section was moved or resized".into());
        }
    }
    let header = layout.section_table_end;
    if &output[header..header + 8] != b".oprev\0\0"
        || read_u32_at(output, header + 8)? as usize != DIRECT_TABS_SECTION_VIRTUAL_SIZE
        || read_u32_at(output, header + 12)? != DIRECT_TABS_SECTION_RVA
        || read_u32_at(output, header + 16)? as usize != DIRECT_TABS_SECTION_RAW_SIZE
        || read_u32_at(output, header + 20)? as usize != DIRECT_TABS_SECTION_RAW_OFFSET
        || read_u32_at(output, header + 36)? != DIRECT_TABS_SECTION_CHARACTERISTICS
    {
        return Err(".oprev section header mismatch".into());
    }
    if DIRECT_TABS_SECTION_RAW_OFFSET % layout.file_alignment != 0
        || DIRECT_TABS_SECTION_RVA as usize % layout.section_alignment != 0
        || DIRECT_TABS_SIZE_OF_IMAGE as usize
            != align_up_usize(
                DIRECT_TABS_SECTION_RVA as usize + DIRECT_TABS_SECTION_VIRTUAL_SIZE,
                layout.section_alignment,
            )?
    {
        return Err(".oprev alignment or SizeOfImage mismatch".into());
    }
    if output[before.len()..DIRECT_TABS_SECTION_RAW_OFFSET]
        .iter()
        .any(|byte| *byte != 0)
        || output
            [DIRECT_TABS_SECTION_RAW_OFFSET + vista_stub.len()..DIRECT_TABS_CERTIFICATE_COPY_OFFSET]
            .iter()
            .any(|byte| *byte != 0)
        || output[DIRECT_TABS_CERTIFICATE_COPY_OFFSET..]
            != before
                [layout.certificate_offset..layout.certificate_offset + layout.certificate_size]
        || DIRECT_TABS_CERTIFICATE_COPY_OFFSET + layout.certificate_size != output.len()
        || output[layout.certificate_offset..layout.certificate_offset + layout.certificate_size]
            != before
                [layout.certificate_offset..layout.certificate_offset + layout.certificate_size]
    {
        return Err("overlay/certificate preservation verification failed".into());
    }
    require_region(
        output,
        DIRECT_TABS_SECTION_RAW_OFFSET,
        vista_stub,
        "written .oprev Vista stub",
    )?;
    verify_vista_direct_stub_at(
        output,
        DIRECT_TABS_SECTION_RAW_OFFSET,
        DIRECT_TABS_SECTION_VA,
    )?;
    require_region(
        output,
        DIRECT_TABS_VISTA_HOOK_OFFSET,
        DIRECT_TABS_VISTA_HOOK_REPLACEMENT,
        "written direct Vista hook",
    )?;
    verify_branch(
        output,
        DIRECT_TABS_VISTA_HOOK_OFFSET,
        0xe9,
        DIRECT_TABS_SECTION_VA,
        "written direct Vista hook",
    )?;
    verify_aspectos_gesto_direct_branches(output)?;

    let mut allowed = vec![
        (DIRECT_ASPECTOS_OPEN_HOOK_OFFSET, 5),
        (
            DIRECT_ASPECTOS_OPEN_STUB_OFFSET,
            DIRECT_ASPECTOS_OPEN_STUB.len(),
        ),
        (DIRECT_ASPECTOS_RECEIVER_HOOK_OFFSET, 5),
        (
            DIRECT_ASPECTOS_RECEIVER_STUB_OFFSET,
            DIRECT_ASPECTOS_RECEIVER_STUB.len(),
        ),
        (DIRECT_GESTO_OPEN_HOOK_OFFSET, 5),
        (DIRECT_GESTO_OPEN_STUB_OFFSET, DIRECT_GESTO_OPEN_STUB.len()),
        (DIRECT_GESTO_RECEIVER_HOOK_OFFSET, 5),
        (
            DIRECT_GESTO_RECEIVER_STUB_OFFSET,
            DIRECT_GESTO_RECEIVER_STUB.len(),
        ),
        (DIRECT_TABS_VISTA_HOOK_OFFSET, 6),
        (layout.pe_offset + 6, 2),
        (layout.optional_offset + 4, 4),
        (layout.optional_offset + 56, 4),
        (layout.checksum_offset, 4),
        (layout.security_offset_field, 4),
        (layout.section_table_end, 40),
    ];
    allowed.sort_unstable();
    let mut changed = 0usize;
    for (offset, (&old, &new)) in before.iter().zip(output).enumerate() {
        if old == new {
            continue;
        }
        changed += 1;
        if !allowed
            .iter()
            .any(|&(start, length)| offset >= start && offset < start.saturating_add(length))
        {
            return Err(format!(
                "direct-tabs patching produced an unexplained existing-file difference at 0x{offset:x}"
            ));
        }
    }
    if changed != DIRECT_TABS_CHANGED_EXISTING_POSITIONS {
        return Err(format!(
            "unexpected direct-tabs existing-file change count: {changed}; expected {DIRECT_TABS_CHANGED_EXISTING_POSITIONS}"
        ));
    }
    Ok(())
}

fn validate_selective_runtime_probe(config: &Config) -> Result<(), String> {
    if config.update_collection_direct_tabs
        || config.update_collection_auto_select
        || config.collection_auto_select
        || config.collection_lifecycle_select
        || config.skip_onboarding
        || config.cdn_url.is_some()
        || config.guest
        || config.direct_login
        || config.local_token
        || config.multi_instance
        || config.auto_start
        || config.install_id
        || config.install_id_hex.is_some()
    {
        return Err(
            "--update-collection-runtime-probe accepts no other patch option; use only --input/--output/--overwrite with the exact direct-tabs base"
                .into(),
        );
    }
    Ok(())
}

fn decode_runtime_probe_blob() -> Result<Vec<u8>, String> {
    let text = RUNTIME_PROBE_BLOB_HEX.trim();
    if text.len() % 2 != 0 || !text.is_ascii() {
        return Err("runtime probe blob is not even-length ASCII hex".into());
    }
    let mut bytes = Vec::with_capacity(text.len() / 2);
    for index in 0..text.len() / 2 {
        let digit = |value: u8| -> Result<u8, String> {
            match value {
                b'0'..=b'9' => Ok(value - b'0'),
                b'a'..=b'f' => Ok(value - b'a' + 10),
                b'A'..=b'F' => Ok(value - b'A' + 10),
                _ => Err("runtime probe blob contains non-hex digits".into()),
            }
        };
        bytes.push(
            (digit(text.as_bytes()[index * 2])? << 4) | digit(text.as_bytes()[index * 2 + 1])?,
        );
    }
    if bytes.len() != RUNTIME_PROBE_SECTION_VIRTUAL_SIZE
        || hex(&sha256(&bytes)) != RUNTIME_PROBE_BLOB_SHA256
    {
        return Err("runtime probe blob length/hash mismatch".into());
    }
    Ok(bytes)
}

fn has_runtime_probe_section(bytes: &[u8]) -> bool {
    let Ok(pe) = read_u32_at(bytes, 0x3c) else {
        return false;
    };
    let pe = pe as usize;
    let Ok(count) = read_u16_at(bytes, pe + 6) else {
        return false;
    };
    let Ok(optional_size) = read_u16_at(bytes, pe + 20) else {
        return false;
    };
    let table = pe + 24 + optional_size as usize;
    for index in 0..count as usize {
        let header = table + index * 40;
        if bytes.get(header..header + 8) == Some(b".oplog\0\0") {
            return true;
        }
    }
    false
}

fn inspect_runtime_probe_pe(bytes: &[u8]) -> Result<DirectTabsPeLayout, String> {
    if bytes.len() != DIRECT_TABS_FINAL_FILE_LENGTH {
        return Err("unexpected runtime-probe input file length".into());
    }
    let pe_offset = read_u32_at(bytes, 0x3c)? as usize;
    if read_u32_at(bytes, pe_offset)? != 0x4550 {
        return Err("invalid runtime-probe PE signature".into());
    }
    let optional_offset = pe_offset + 24;
    let optional_size = read_u16_at(bytes, pe_offset + 20)? as usize;
    if read_u16_at(bytes, optional_offset)? != 0x20b || optional_size != 240 {
        return Err("runtime-probe input is not the expected PE32+ image".into());
    }
    let section_count = read_u16_at(bytes, pe_offset + 6)? as usize;
    if section_count != 9 {
        return Err(format!(
            "unexpected runtime-probe section count {section_count}; expected 9"
        ));
    }
    let section_table = optional_offset + optional_size;
    let section_table_end = section_table + section_count * 40;
    if section_table_end != RUNTIME_PROBE_SECTION_HEADER_OFFSET {
        return Err("unexpected runtime-probe section table layout".into());
    }
    let section_alignment = read_u32_at(bytes, optional_offset + 32)? as usize;
    let file_alignment = read_u32_at(bytes, optional_offset + 36)? as usize;
    let size_of_headers = read_u32_at(bytes, optional_offset + 60)? as usize;
    if section_alignment != 0x1000 || file_alignment != 0x200 || size_of_headers != 0x600 {
        return Err("unexpected runtime-probe PE alignment/headers".into());
    }
    let checksum_offset = optional_offset + 64;
    let security_offset_field = optional_offset + 144;
    let security_size_field = optional_offset + 148;
    let certificate_offset = read_u32_at(bytes, security_offset_field)? as usize;
    let certificate_size = read_u32_at(bytes, security_size_field)? as usize;
    if certificate_offset != DIRECT_TABS_CERTIFICATE_COPY_OFFSET
        || certificate_size != DIRECT_TABS_CERTIFICATE_SIZE
        || certificate_offset + certificate_size != bytes.len()
        || read_u32_at(bytes, certificate_offset)? as usize != certificate_size
    {
        return Err("unexpected direct-tabs certificate layout".into());
    }
    let mut sections = Vec::new();
    let mut first_raw = usize::MAX;
    let mut last_raw_end = 0usize;
    let mut oprev_count = 0usize;
    for index in 0..section_count {
        let header_offset = section_table + index * 40;
        let name = bytes
            .get(header_offset..header_offset + 8)
            .ok_or_else(|| "runtime-probe section name outside file".to_string())?;
        if name == b".oplog\0\0" {
            return Err("runtime probe .oplog section is already present".into());
        }
        if name == b".oprev\0\0" {
            oprev_count += 1;
            if header_offset != DIRECT_TABS_SECTION_HEADER_OFFSET
                || read_u32_at(bytes, header_offset + 8)? as usize
                    != DIRECT_TABS_SECTION_VIRTUAL_SIZE
                || read_u32_at(bytes, header_offset + 12)? != DIRECT_TABS_SECTION_RVA
                || read_u32_at(bytes, header_offset + 16)? as usize != DIRECT_TABS_SECTION_RAW_SIZE
                || read_u32_at(bytes, header_offset + 20)? as usize
                    != DIRECT_TABS_SECTION_RAW_OFFSET
            {
                return Err(".oprev layout differs from the direct-tabs base".into());
            }
        }
        let section = DirectTabsSection {
            header_offset,
            virtual_address: read_u32_at(bytes, header_offset + 12)?,
            virtual_size: read_u32_at(bytes, header_offset + 8)?,
            raw_offset: read_u32_at(bytes, header_offset + 20)?,
            raw_size: read_u32_at(bytes, header_offset + 16)?,
        };
        first_raw = first_raw.min(section.raw_offset as usize);
        last_raw_end = last_raw_end.max(section.raw_offset as usize + section.raw_size as usize);
        sections.push(section);
    }
    if oprev_count != 1
        || first_raw != 0x600
        || last_raw_end != certificate_offset
        || bytes[section_table_end..section_table_end + 40]
            .iter()
            .any(|byte| *byte != 0)
        || first_raw - (section_table_end + 40) != 360
        || read_u32_at(bytes, optional_offset + 56)? != DIRECT_TABS_SIZE_OF_IMAGE
    {
        return Err("runtime-probe section/certificate preconditions failed".into());
    }
    Ok(DirectTabsPeLayout {
        pe_offset,
        optional_offset,
        section_table_end,
        checksum_offset,
        security_offset_field,
        security_size_field,
        certificate_offset,
        certificate_size,
        section_alignment,
        file_alignment,
        sections,
    })
}

fn replace_runtime_probe_call(
    executable: &mut [u8],
    offset: usize,
    expected: &[u8],
    target: u64,
    label: &str,
) -> Result<(), String> {
    require_region(executable, offset, expected, label)?;
    write_branch(executable, offset, raw_to_va(offset), 0xe8, target, label)?;
    verify_branch(executable, offset, 0xe8, target, label)
}

fn apply_runtime_probe_hooks(executable: &mut [u8]) -> Result<(), String> {
    replace_runtime_probe_call(
        executable,
        COLLECTION_AUTO_SELECT_HOOK_OFFSET,
        COLLECTION_AUTO_SELECT_HOOK_REPLACEMENT,
        RUNTIME_PROBE_SECTION_VA + RUNTIME_PROBE_SELECTION_WRAPPER_OFFSET as u64,
        "runtime probe selection hook",
    )?;
    replace_runtime_probe_call(
        executable,
        COLLECTION_LIFECYCLE_HOOK_OFFSET,
        COLLECTION_LIFECYCLE_HOOK_REPLACEMENT,
        RUNTIME_PROBE_SECTION_VA + RUNTIME_PROBE_LIFECYCLE_WRAPPER_OFFSET as u64,
        "runtime probe lifecycle hook",
    )?;
    require_region(
        executable,
        DIRECT_TABS_VISTA_HOOK_OFFSET,
        DIRECT_TABS_VISTA_HOOK_REPLACEMENT,
        "runtime probe Vista hook",
    )?;
    write_branch(
        executable,
        DIRECT_TABS_VISTA_HOOK_OFFSET,
        raw_to_va(DIRECT_TABS_VISTA_HOOK_OFFSET),
        0xe9,
        RUNTIME_PROBE_SECTION_VA + RUNTIME_PROBE_VISTA_WRAPPER_OFFSET as u64,
        "runtime probe Vista hook",
    )?;
    replace_runtime_probe_call(
        executable,
        DIRECT_ASPECTOS_OPEN_HOOK_OFFSET,
        &[0xe8, 0xa5, 0x0e, 0xc4, 0xfe],
        RUNTIME_PROBE_SECTION_VA + RUNTIME_PROBE_ASPECTOS_OPEN_WRAPPER_OFFSET as u64,
        "runtime probe Aspectos open hook",
    )?;
    replace_runtime_probe_call(
        executable,
        DIRECT_ASPECTOS_RECEIVER_HOOK_OFFSET,
        &[0xe8, 0xd8, 0xa0, 0xc6, 0xfe],
        RUNTIME_PROBE_SECTION_VA + RUNTIME_PROBE_ASPECTOS_RECEIVER_WRAPPER_OFFSET as u64,
        "runtime probe Aspectos receiver hook",
    )?;
    replace_runtime_probe_call(
        executable,
        DIRECT_GESTO_OPEN_HOOK_OFFSET,
        &[0xe8, 0x12, 0x0f, 0xc4, 0xfe],
        RUNTIME_PROBE_SECTION_VA + RUNTIME_PROBE_GESTO_OPEN_WRAPPER_OFFSET as u64,
        "runtime probe Gesto open hook",
    )?;
    replace_runtime_probe_call(
        executable,
        DIRECT_GESTO_RECEIVER_HOOK_OFFSET,
        &[0xe8, 0xbe, 0x07, 0xc4, 0xfe],
        RUNTIME_PROBE_SECTION_VA + RUNTIME_PROBE_GESTO_RECEIVER_WRAPPER_OFFSET as u64,
        "runtime probe Gesto receiver hook",
    )?;
    replace_runtime_probe_call(
        executable,
        RUNTIME_PROBE_ASPECTOS_GUARD_HOOK_OFFSET,
        &[0x48, 0x83, 0x7d, 0x8f, 0x00],
        RUNTIME_PROBE_SECTION_VA + RUNTIME_PROBE_ASPECTOS_GUARD_WRAPPER_OFFSET as u64,
        "runtime probe Aspectos guard hook",
    )?;
    require_region(
        executable,
        RUNTIME_PROBE_GESTO_GUARD_HOOK_OFFSET,
        &[0x48, 0x8b, 0x08, 0x48, 0x89, 0x0e],
        "runtime probe Gesto guard hook",
    )?;
    write_branch(
        executable,
        RUNTIME_PROBE_GESTO_GUARD_HOOK_OFFSET,
        raw_to_va(RUNTIME_PROBE_GESTO_GUARD_HOOK_OFFSET),
        0xe8,
        RUNTIME_PROBE_SECTION_VA + RUNTIME_PROBE_GESTO_GUARD_WRAPPER_OFFSET as u64,
        "runtime probe Gesto guard hook",
    )?;
    executable[RUNTIME_PROBE_GESTO_GUARD_HOOK_OFFSET + 5] = 0x90;
    verify_branch(
        executable,
        RUNTIME_PROBE_GESTO_GUARD_HOOK_OFFSET,
        0xe8,
        RUNTIME_PROBE_SECTION_VA + RUNTIME_PROBE_GESTO_GUARD_WRAPPER_OFFSET as u64,
        "runtime probe Gesto guard hook",
    )
}

fn build_runtime_probe_image(
    before: &[u8],
    patched: &[u8],
    blob: &[u8],
    layout: &DirectTabsPeLayout,
) -> Result<Vec<u8>, String> {
    if before.len() != patched.len() || blob.len() != RUNTIME_PROBE_SECTION_VIRTUAL_SIZE {
        return Err("invalid runtime-probe construction input".into());
    }
    let mut output = Vec::with_capacity(RUNTIME_PROBE_FINAL_FILE_LENGTH);
    output.extend_from_slice(&patched[..RUNTIME_PROBE_SECTION_RAW_OFFSET]);
    output.extend_from_slice(blob);
    output.resize(RUNTIME_PROBE_CERTIFICATE_COPY_OFFSET, 0);
    output.extend_from_slice(
        &before[layout.certificate_offset..layout.certificate_offset + layout.certificate_size],
    );
    if output.len() != RUNTIME_PROBE_FINAL_FILE_LENGTH {
        return Err("unexpected runtime-probe output length".into());
    }
    write_u16_at(&mut output, layout.pe_offset + 6, 10)?;
    let size_of_code = read_u32_at(before, layout.optional_offset + 4)?;
    write_u32_at(
        &mut output,
        layout.optional_offset + 4,
        size_of_code + RUNTIME_PROBE_SECTION_RAW_SIZE as u32,
    )?;
    write_u32_at(
        &mut output,
        layout.optional_offset + 56,
        RUNTIME_PROBE_SIZE_OF_IMAGE,
    )?;
    write_u32_at(
        &mut output,
        layout.security_offset_field,
        RUNTIME_PROBE_CERTIFICATE_COPY_OFFSET as u32,
    )?;
    write_u32_at(
        &mut output,
        layout.security_size_field,
        layout.certificate_size as u32,
    )?;
    let header = layout.section_table_end;
    output[header..header + 40].fill(0);
    output[header..header + 8].copy_from_slice(b".oplog\0\0");
    write_u32_at(&mut output, header + 8, blob.len() as u32)?;
    write_u32_at(&mut output, header + 12, RUNTIME_PROBE_SECTION_RVA)?;
    write_u32_at(
        &mut output,
        header + 16,
        RUNTIME_PROBE_SECTION_RAW_SIZE as u32,
    )?;
    write_u32_at(
        &mut output,
        header + 20,
        RUNTIME_PROBE_SECTION_RAW_OFFSET as u32,
    )?;
    write_u32_at(
        &mut output,
        header + 36,
        RUNTIME_PROBE_SECTION_CHARACTERISTICS,
    )?;
    write_u32_at(&mut output, layout.checksum_offset, 0)?;
    let checksum = pe_checksum(&output, layout.checksum_offset);
    write_u32_at(&mut output, layout.checksum_offset, checksum)?;
    Ok(output)
}

fn verify_runtime_probe_hooks(executable: &[u8]) -> Result<(), String> {
    for (offset, opcode, wrapper) in [
        (
            COLLECTION_AUTO_SELECT_HOOK_OFFSET,
            0xe8,
            RUNTIME_PROBE_SELECTION_WRAPPER_OFFSET,
        ),
        (
            COLLECTION_LIFECYCLE_HOOK_OFFSET,
            0xe8,
            RUNTIME_PROBE_LIFECYCLE_WRAPPER_OFFSET,
        ),
        (
            DIRECT_TABS_VISTA_HOOK_OFFSET,
            0xe9,
            RUNTIME_PROBE_VISTA_WRAPPER_OFFSET,
        ),
        (
            DIRECT_ASPECTOS_OPEN_HOOK_OFFSET,
            0xe8,
            RUNTIME_PROBE_ASPECTOS_OPEN_WRAPPER_OFFSET,
        ),
        (
            DIRECT_ASPECTOS_RECEIVER_HOOK_OFFSET,
            0xe8,
            RUNTIME_PROBE_ASPECTOS_RECEIVER_WRAPPER_OFFSET,
        ),
        (
            DIRECT_GESTO_OPEN_HOOK_OFFSET,
            0xe8,
            RUNTIME_PROBE_GESTO_OPEN_WRAPPER_OFFSET,
        ),
        (
            DIRECT_GESTO_RECEIVER_HOOK_OFFSET,
            0xe8,
            RUNTIME_PROBE_GESTO_RECEIVER_WRAPPER_OFFSET,
        ),
        (
            RUNTIME_PROBE_ASPECTOS_GUARD_HOOK_OFFSET,
            0xe8,
            RUNTIME_PROBE_ASPECTOS_GUARD_WRAPPER_OFFSET,
        ),
        (
            RUNTIME_PROBE_GESTO_GUARD_HOOK_OFFSET,
            0xe8,
            RUNTIME_PROBE_GESTO_GUARD_WRAPPER_OFFSET,
        ),
    ] {
        verify_branch(
            executable,
            offset,
            opcode,
            RUNTIME_PROBE_SECTION_VA + wrapper as u64,
            "written runtime-probe hook",
        )?;
    }
    if executable[DIRECT_TABS_VISTA_HOOK_OFFSET + 5] != 0x90
        || executable[RUNTIME_PROBE_GESTO_GUARD_HOOK_OFFSET + 5] != 0x90
    {
        return Err("runtime-probe six-byte hook NOP mismatch".into());
    }
    Ok(())
}

fn verify_runtime_probe_output(
    before: &[u8],
    output: &[u8],
    blob: &[u8],
    layout: &DirectTabsPeLayout,
) -> Result<(), String> {
    if output.len() != RUNTIME_PROBE_FINAL_FILE_LENGTH
        || read_u16_at(output, layout.pe_offset + 6)? != 10
        || read_u32_at(output, layout.optional_offset + 4)?
            != read_u32_at(before, layout.optional_offset + 4)?
                + RUNTIME_PROBE_SECTION_RAW_SIZE as u32
        || read_u32_at(output, layout.optional_offset + 56)? != RUNTIME_PROBE_SIZE_OF_IMAGE
        || read_u32_at(output, layout.security_offset_field)? as usize
            != RUNTIME_PROBE_CERTIFICATE_COPY_OFFSET
        || read_u32_at(output, layout.security_size_field)? as usize != layout.certificate_size
        || read_u32_at(output, layout.checksum_offset)?
            != pe_checksum(output, layout.checksum_offset)
    {
        return Err("runtime-probe PE header/checksum verification failed".into());
    }
    for section in &layout.sections {
        if output[section.header_offset..section.header_offset + 40]
            != before[section.header_offset..section.header_offset + 40]
        {
            return Err("runtime probe moved or resized an existing section".into());
        }
    }
    let header = layout.section_table_end;
    if &output[header..header + 8] != b".oplog\0\0"
        || read_u32_at(output, header + 8)? as usize != blob.len()
        || read_u32_at(output, header + 12)? != RUNTIME_PROBE_SECTION_RVA
        || read_u32_at(output, header + 16)? as usize != RUNTIME_PROBE_SECTION_RAW_SIZE
        || read_u32_at(output, header + 20)? as usize != RUNTIME_PROBE_SECTION_RAW_OFFSET
        || read_u32_at(output, header + 36)? != RUNTIME_PROBE_SECTION_CHARACTERISTICS
        || RUNTIME_PROBE_SIZE_OF_IMAGE as usize
            != align_up_usize(
                RUNTIME_PROBE_SECTION_RVA as usize + blob.len(),
                layout.section_alignment,
            )?
    {
        return Err(".oplog header/alignment mismatch".into());
    }
    require_region(
        output,
        RUNTIME_PROBE_SECTION_RAW_OFFSET,
        blob,
        "written .oplog blob",
    )?;
    if output[RUNTIME_PROBE_SECTION_RAW_OFFSET + blob.len()..RUNTIME_PROBE_CERTIFICATE_COPY_OFFSET]
        .iter()
        .any(|byte| *byte != 0)
        || output[RUNTIME_PROBE_CERTIFICATE_COPY_OFFSET..]
            != before
                [layout.certificate_offset..layout.certificate_offset + layout.certificate_size]
        || RUNTIME_PROBE_CERTIFICATE_COPY_OFFSET + layout.certificate_size != output.len()
        || output[DIRECT_TABS_SECTION_RAW_OFFSET..DIRECT_TABS_CERTIFICATE_COPY_OFFSET]
            != before[DIRECT_TABS_SECTION_RAW_OFFSET..DIRECT_TABS_CERTIFICATE_COPY_OFFSET]
    {
        return Err("runtime-probe padding/.oprev/certificate preservation failed".into());
    }
    for (offset, length) in [
        (
            COLLECTION_AUTO_SELECT_STUB_OFFSET,
            COLLECTION_AUTO_SELECT_STUB.len(),
        ),
        (
            COLLECTION_LIFECYCLE_STUB_OFFSET,
            COLLECTION_LIFECYCLE_STUB.len(),
        ),
        (
            ONBOARDING_SKIP_RELOCATED_STUB_OFFSET,
            ONBOARDING_SKIP_STUB.len(),
        ),
        (
            DIRECT_ASPECTOS_OPEN_STUB_OFFSET,
            DIRECT_ASPECTOS_OPEN_STUB.len(),
        ),
        (
            DIRECT_ASPECTOS_RECEIVER_STUB_OFFSET,
            DIRECT_ASPECTOS_RECEIVER_STUB.len(),
        ),
        (DIRECT_GESTO_OPEN_STUB_OFFSET, DIRECT_GESTO_OPEN_STUB.len()),
        (
            DIRECT_GESTO_RECEIVER_STUB_OFFSET,
            DIRECT_GESTO_RECEIVER_STUB.len(),
        ),
    ] {
        if output[offset..offset + length] != before[offset..offset + length] {
            return Err("runtime probe changed an existing selection/direct stub".into());
        }
    }
    verify_vista_direct_stub_at(
        output,
        DIRECT_TABS_SECTION_RAW_OFFSET,
        DIRECT_TABS_SECTION_VA,
    )?;
    verify_runtime_probe_hooks(output)?;
    let mut allowed = vec![
        (layout.pe_offset + 6, 2),
        (layout.optional_offset + 4, 4),
        (layout.optional_offset + 56, 4),
        (layout.checksum_offset, 4),
        (layout.security_offset_field, 4),
        (layout.section_table_end, 40),
        (COLLECTION_AUTO_SELECT_HOOK_OFFSET, 5),
        (COLLECTION_LIFECYCLE_HOOK_OFFSET, 5),
        (DIRECT_TABS_VISTA_HOOK_OFFSET, 6),
        (DIRECT_ASPECTOS_OPEN_HOOK_OFFSET, 5),
        (DIRECT_ASPECTOS_RECEIVER_HOOK_OFFSET, 5),
        (DIRECT_GESTO_OPEN_HOOK_OFFSET, 5),
        (DIRECT_GESTO_RECEIVER_HOOK_OFFSET, 5),
        (RUNTIME_PROBE_ASPECTOS_GUARD_HOOK_OFFSET, 5),
        (RUNTIME_PROBE_GESTO_GUARD_HOOK_OFFSET, 6),
    ];
    allowed.sort_unstable();
    for offset in 0..RUNTIME_PROBE_SECTION_RAW_OFFSET {
        if before[offset] != output[offset]
            && !allowed
                .iter()
                .any(|&(start, length)| offset >= start && offset < start.saturating_add(length))
        {
            return Err(format!(
                "runtime-probe unexplained existing-file difference at 0x{offset:x}"
            ));
        }
    }
    Ok(())
}

fn run_selective_runtime_probe(config: &Config) -> Result<(), String> {
    let mut executable = fs::read(&config.input)
        .map_err(|error| format!("cannot read {}: {error}", config.input.display()))?;
    if has_runtime_probe_section(&executable) {
        return Err(
            "collection runtime probe is already applied; refusing idempotent update".into(),
        );
    }
    let original_hash = hex(&sha256(&executable));
    if original_hash != RUNTIME_PROBE_BASE_SHA256 {
        return Err(format!(
            "unexpected runtime-probe input SHA-256: {original_hash}; expected {RUNTIME_PROBE_BASE_SHA256}"
        ));
    }
    let before = executable.clone();
    let layout = inspect_runtime_probe_pe(&before)?;
    let blob = decode_runtime_probe_blob()?;
    apply_runtime_probe_hooks(&mut executable)?;
    let output = build_runtime_probe_image(&before, &executable, &blob, &layout)?;
    verify_runtime_probe_output(&before, &output, &blob, &layout)?;
    let patched_hash = hex(&sha256(&output));
    if let Some(parent) = config.output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(&config.output, &output)
        .map_err(|error| format!("cannot write {}: {error}", config.output.display()))?;
    println!("mode=selective_collection_runtime_probe");
    println!("original_sha256={original_hash}");
    println!("patched_sha256={patched_hash}");
    println!("oplog_raw_offset=0x{RUNTIME_PROBE_SECTION_RAW_OFFSET:x}");
    println!("oplog_rva=0x{RUNTIME_PROBE_SECTION_RVA:x}");
    println!("oplog_va=0x{RUNTIME_PROBE_SECTION_VA:x}");
    println!("oplog_raw_size=0x{RUNTIME_PROBE_SECTION_RAW_SIZE:x}");
    println!("oplog_certificate_copy_offset=0x{RUNTIME_PROBE_CERTIFICATE_COPY_OFFSET:x}");
    println!("output={}", config.output.display());
    Ok(())
}

struct LobbyEquipProbeBuilt {
    universal: Vec<u8>,
    finish: Vec<u8>,
    tab2: Vec<u8>,
    binding: Vec<u8>,
    thunk: Vec<u8>,
    predicate: Vec<u8>,
    second: Vec<u8>,
    preconstructor: Vec<u8>,
}

fn validate_selective_lobby_equip_probe(config: &Config) -> Result<(), String> {
    if config.unlock_lobby_skin_equip
        || config.unlock_custom_draft_skins
        || config.unlock_custom_draft_heroes
        || config.init_custom_bot_defaults
        || config.unlock_custom_bot_availability
        || config.unlock_skin_emotion_visibility
        || config.unlock_karma
        || config.unlock_skin_ownership
        || config.unlock_collection_heroes
        || config.update_collection_population_probe
        || config.update_collection_runtime_probe
        || config.update_collection_direct_tabs
        || config.update_collection_auto_select
        || config.collection_auto_select
        || config.collection_lifecycle_select
        || config.skip_onboarding
        || config.cdn_url.is_some()
        || config.guest
        || config.direct_login
        || config.local_token
        || config.multi_instance
        || config.auto_start
        || config.install_id
        || config.install_id_hex.is_some()
    {
        return Err(
            "--probe-lobby-skin-equip accepts no other patch option; use only --input/--output/--overwrite with the exact lobby-skin-equip base"
                .into(),
        );
    }
    Ok(())
}

fn lobby_equip_probe_stub_prefix(
    payload: &[u8],
    event: u8,
    hook_va: u64,
    stub_va: u64,
) -> Result<(Vec<u8>, usize), String> {
    let mut stub = vec![0x50];
    stub.extend_from_slice(payload);
    stub.extend_from_slice(&[0x6a, event]);
    stub.extend_from_slice(&[0x48, 0xb8]);
    stub.extend_from_slice(&hook_va.to_le_bytes());
    stub.push(0x50);
    let continuation_push = stub.len();
    stub.extend_from_slice(&[0x48, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0x50]);
    let universal_jump = stub.len();
    stub.resize(stub.len() + 5, 0);
    write_branch(
        &mut stub,
        universal_jump,
        stub_va + universal_jump as u64,
        0xe9,
        LOBBY_EQUIP_PROBE_UNIVERSAL_VA,
        "lobby equip probe universal jump",
    )?;
    let continuation = stub.len();
    let continuation_va = stub_va + continuation as u64;
    stub[continuation_push + 2..continuation_push + 10]
        .copy_from_slice(&continuation_va.to_le_bytes());
    stub.extend_from_slice(&[0x48, 0x8d, 0x64, 0x24, 0x18, 0x58]);
    Ok((stub, continuation))
}

fn lobby_equip_probe_jump_patch(
    original: &[u8],
    hook_va: u64,
    stub_va: u64,
) -> Result<Vec<u8>, String> {
    let mut patch = vec![0x90; original.len()];
    write_branch(
        &mut patch,
        0,
        hook_va,
        0xe9,
        stub_va,
        "lobby equip probe hook",
    )?;
    Ok(patch)
}

fn build_lobby_equip_probe() -> Result<LobbyEquipProbeBuilt, String> {
    let mut universal = vec![
        0x9c, 0x50, 0x51, 0x52, 0x57, 0x41, 0x50, 0x41, 0x51, 0x41, 0x52, 0x41, 0x53, 0x54, 0x41,
        0x5a, 0x48, 0x81, 0xec, 0x40, 0x01, 0x00, 0x00, 0x48, 0x83, 0xe4, 0xf0, 0x4c, 0x89, 0x94,
        0x24, 0x20, 0x01, 0x00, 0x00, 0x48, 0x8d, 0x7c, 0x24, 0x20, 0x31, 0xc0, 0xb9, 0x20, 0x00,
        0x00, 0x00, 0xf3, 0x48, 0xab, 0x4c, 0x8b, 0x94, 0x24, 0x20, 0x01, 0x00, 0x00, 0x4c, 0x8d,
        0x5c, 0x24, 0x20, 0x41, 0xc7, 0x03, 0x4f, 0x50, 0x52, 0x50, 0x41, 0xc7, 0x43, 0x04, 0x30,
        0x30, 0x30, 0x36, 0x41, 0x8b, 0x42, 0x58, 0x41, 0x89, 0x43, 0x08, 0x41, 0xc7, 0x43, 0x0c,
        0x00, 0x01, 0x00, 0x00, 0x49, 0x8b, 0x42, 0x50, 0x49, 0x89, 0x43, 0x18, 0x49, 0x8b, 0x42,
        0x60, 0x49, 0x89, 0x43, 0x58, 0x49, 0x8b, 0x42, 0x28, 0x49, 0x89, 0x43, 0x60, 0x49, 0x8b,
        0x42, 0x18, 0x49, 0x89, 0x43, 0x68, 0x41, 0x80, 0x7a, 0x58, 0x40,
    ];
    let mut relative_branches = Vec::new();
    relative_branches.push(universal.len());
    universal.extend_from_slice(&[0x75, 0]);
    universal.extend_from_slice(&[0x49, 0x8b, 0x42, 0x30, 0x49, 0x89, 0x43, 0x20]);
    universal.extend_from_slice(&[0x48, 0x85, 0xc0]);
    relative_branches.push(universal.len());
    universal.extend_from_slice(&[0x74, 0]);
    universal.extend_from_slice(&[
        0x48, 0x8b, 0x90, 0x84, 0x02, 0x00, 0x00, 0x49, 0x89, 0x53, 0x30, 0x48, 0x8b, 0x90, 0x94,
        0x02, 0x00, 0x00, 0x49, 0x89, 0x53, 0x38, 0x48, 0x8b, 0x90, 0x40, 0x03, 0x00, 0x00, 0x49,
        0x89, 0x53, 0x28, 0x48, 0x85, 0xd2,
    ]);
    relative_branches.push(universal.len());
    universal.extend_from_slice(&[0x74, 0]);
    universal.extend_from_slice(&[
        0x0f, 0xb6, 0x82, 0x60, 0x02, 0x00, 0x00, 0x41, 0x88, 0x43, 0x40, 0x0f, 0xb6, 0x82, 0x61,
        0x02, 0x00, 0x00, 0x41, 0x88, 0x43, 0x41, 0x48, 0x8b, 0x82, 0xa0, 0x02, 0x00, 0x00, 0x49,
        0x89, 0x43, 0x48, 0x48, 0x8b, 0x82, 0xc8, 0x02, 0x00, 0x00, 0x49, 0x89, 0x43, 0x50,
    ]);
    let sample_done = universal.len();
    for branch in relative_branches {
        let displacement = sample_done as isize - (branch + 2) as isize;
        let displacement =
            i8::try_from(displacement).map_err(|_| "lobby equip probe internal branch overflow")?;
        universal[branch + 1] = displacement as u8;
    }
    let finish_jump = universal.len();
    universal.resize(universal.len() + 5, 0);
    write_branch(
        &mut universal,
        finish_jump,
        LOBBY_EQUIP_PROBE_UNIVERSAL_VA + finish_jump as u64,
        0xe9,
        LOBBY_EQUIP_PROBE_FINISH_VA,
        "lobby equip probe finish jump",
    )?;

    let mut finish = vec![
        0xb8, 0x01, 0x00, 0x00, 0x00, 0xf0, 0x48, 0x0f, 0xc1, 0x05, 0, 0, 0, 0, 0xff, 0xc0, 0x49,
        0x89, 0x43, 0x10, 0x48, 0x8d, 0x4c, 0x24, 0x20,
    ];
    let writer_call = finish.len();
    finish.resize(finish.len() + 5, 0);
    write_branch(
        &mut finish,
        writer_call,
        LOBBY_EQUIP_PROBE_FINISH_VA + writer_call as u64,
        0xe8,
        LOBBY_EQUIP_PROBE_WRITER_VA,
        "lobby equip probe existing writer",
    )?;
    let sequence_next = LOBBY_EQUIP_PROBE_FINISH_VA + 14;
    let sequence_displacement = LOBBY_EQUIP_PROBE_SEQUENCE_VA as i64 - sequence_next as i64;
    let sequence_displacement = i32::try_from(sequence_displacement)
        .map_err(|_| "lobby equip probe sequence is outside rel32 range")?;
    finish[10..14].copy_from_slice(&sequence_displacement.to_le_bytes());
    finish.extend_from_slice(&[
        0x48, 0x8b, 0xa4, 0x24, 0x20, 0x01, 0x00, 0x00, 0x41, 0x5b, 0x41, 0x5a, 0x41, 0x59, 0x41,
        0x58, 0x5f, 0x5a, 0x59, 0x58, 0x9d, 0xc3,
    ]);

    let (mut tab2, _) = lobby_equip_probe_stub_prefix(
        &[0x6a, 0x00],
        0x40,
        LOBBY_EQUIP_PROBE_TAB2_HOOK_VA,
        LOBBY_EQUIP_PROBE_TAB2_STUB_VA,
    )?;
    tab2.extend_from_slice(LOBBY_EQUIP_PROBE_TAB2_HOOK_ORIGINAL);
    let tab2_jump = tab2.len();
    tab2.resize(tab2.len() + 5, 0);
    write_branch(
        &mut tab2,
        tab2_jump,
        LOBBY_EQUIP_PROBE_TAB2_STUB_VA + tab2_jump as u64,
        0xe9,
        LOBBY_EQUIP_PROBE_TAB2_HOOK_VA + 5,
        "lobby equip probe tab2 continuation",
    )?;

    let (mut binding, _) = lobby_equip_probe_stub_prefix(
        &[0x6a, 0x00],
        0x41,
        LOBBY_EQUIP_PROBE_BINDING_HOOK_VA,
        LOBBY_EQUIP_PROBE_BINDING_STUB_VA,
    )?;
    binding.extend_from_slice(&[0x48, 0xb9]);
    binding.extend_from_slice(&0x141919020u64.to_le_bytes());
    let binding_jump = binding.len();
    binding.resize(binding.len() + 5, 0);
    write_branch(
        &mut binding,
        binding_jump,
        LOBBY_EQUIP_PROBE_BINDING_STUB_VA + binding_jump as u64,
        0xe9,
        LOBBY_EQUIP_PROBE_BINDING_HOOK_VA + 7,
        "lobby equip probe binding continuation",
    )?;

    let (mut thunk, _) = lobby_equip_probe_stub_prefix(
        &[0x6a, 0x00],
        0x42,
        LOBBY_EQUIP_PROBE_THUNK_HOOK_VA,
        LOBBY_EQUIP_PROBE_THUNK_STUB_VA,
    )?;
    let thunk_jump = thunk.len();
    thunk.resize(thunk.len() + 5, 0);
    write_branch(
        &mut thunk,
        thunk_jump,
        LOBBY_EQUIP_PROBE_THUNK_STUB_VA + thunk_jump as u64,
        0xe9,
        0x1419173a0,
        "lobby equip probe thunk handler continuation",
    )?;

    let (mut predicate, _) = lobby_equip_probe_stub_prefix(
        &[0x50],
        0x43,
        LOBBY_EQUIP_PROBE_PREDICATE_HOOK_VA,
        LOBBY_EQUIP_PROBE_PREDICATE_STUB_VA,
    )?;
    predicate.extend_from_slice(&[0x84, 0xc0]);
    let predicate_jz = predicate.len();
    predicate.resize(predicate.len() + 6, 0);
    write_conditional_branch_at(
        &mut predicate,
        predicate_jz,
        LOBBY_EQUIP_PROBE_PREDICATE_STUB_VA + predicate_jz as u64,
        0x84,
        0x1419174e6,
        "lobby equip probe predicate false continuation",
    )?;
    let predicate_true = predicate.len();
    predicate.resize(predicate.len() + 5, 0);
    write_branch(
        &mut predicate,
        predicate_true,
        LOBBY_EQUIP_PROBE_PREDICATE_STUB_VA + predicate_true as u64,
        0xe9,
        0x141917461,
        "lobby equip probe predicate true continuation",
    )?;

    let (mut second, _) = lobby_equip_probe_stub_prefix(
        &[0xff, 0x74, 0x24, 0x60],
        0x44,
        LOBBY_EQUIP_PROBE_SECOND_HOOK_VA,
        LOBBY_EQUIP_PROBE_SECOND_STUB_VA,
    )?;
    second.extend_from_slice(LOBBY_EQUIP_PROBE_SECOND_HOOK_ORIGINAL);
    let second_jump = second.len();
    second.resize(second.len() + 5, 0);
    write_branch(
        &mut second,
        second_jump,
        LOBBY_EQUIP_PROBE_SECOND_STUB_VA + second_jump as u64,
        0xe9,
        0x1419174a2,
        "lobby equip probe second HeroID continuation",
    )?;

    let (mut preconstructor, _) = lobby_equip_probe_stub_prefix(
        &[0x6a, 0x00],
        0x45,
        LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_HOOK_VA,
        LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_STUB_VA,
    )?;
    let request_call = preconstructor.len();
    preconstructor.resize(preconstructor.len() + 5, 0);
    write_branch(
        &mut preconstructor,
        request_call,
        LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_STUB_VA + request_call as u64,
        0xe8,
        0x1414f9260,
        "lobby equip probe original request constructor",
    )?;
    let request_return = preconstructor.len();
    preconstructor.resize(preconstructor.len() + 5, 0);
    write_branch(
        &mut preconstructor,
        request_return,
        LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_STUB_VA + request_return as u64,
        0xe9,
        0x1419174bc,
        "lobby equip probe request return continuation",
    )?;

    let built = LobbyEquipProbeBuilt {
        universal,
        finish,
        tab2,
        binding,
        thunk,
        predicate,
        second,
        preconstructor,
    };
    for (length, capacity, label) in [
        (
            built.universal.len(),
            LOBBY_EQUIP_PROBE_UNIVERSAL_CAPACITY,
            "universal",
        ),
        (
            built.finish.len(),
            LOBBY_EQUIP_PROBE_FINISH_CAPACITY,
            "finish",
        ),
        (
            built.tab2.len(),
            LOBBY_EQUIP_PROBE_TAB2_STUB_CAPACITY,
            "tab2",
        ),
        (
            built.binding.len(),
            LOBBY_EQUIP_PROBE_BINDING_STUB_CAPACITY,
            "binding",
        ),
        (
            built.thunk.len(),
            LOBBY_EQUIP_PROBE_THUNK_STUB_CAPACITY,
            "thunk",
        ),
        (
            built.predicate.len(),
            LOBBY_EQUIP_PROBE_PREDICATE_STUB_CAPACITY,
            "predicate",
        ),
        (
            built.second.len(),
            LOBBY_EQUIP_PROBE_SECOND_STUB_CAPACITY,
            "second",
        ),
        (
            built.preconstructor.len(),
            LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_STUB_CAPACITY,
            "preconstructor",
        ),
    ] {
        if length > capacity {
            return Err(format!(
                "lobby equip probe {label} length {length} exceeds {capacity}"
            ));
        }
    }
    if built.finish.len() != 52 || writer_call != 25 {
        return Err("lobby equip probe finish layout mismatch".into());
    }
    Ok(built)
}

fn require_lobby_equip_probe_preconditions(bytes: &[u8]) -> Result<(), String> {
    require_custom_draft_skins_preconditions(bytes)?;
    let (prefilter, card) = custom_draft_skins_patched_windows();
    if !custom_draft_skins_has_patch(bytes, &prefilter, &card) {
        return Err("lobby equip probe requires the eight d88 bytes".into());
    }
    let (fallback_hook, fallback_stub) = lobby_skin_equip_patch_bytes()?;
    if !lobby_skin_equip_has_patch(bytes, &fallback_hook, &fallback_stub) {
        return Err("lobby equip probe requires the complete 131b HeroID fallback".into());
    }
    verify_branch(
        bytes,
        LOBBY_SKIN_EQUIP_GETTER_CALL_OFFSET,
        0xe8,
        LOBBY_SKIN_EQUIP_PENDING_HERO_GETTER_VA,
        "lobby equip probe pending HeroID getter",
    )?;
    Ok(())
}

fn run_selective_lobby_equip_probe(config: &Config) -> Result<(), String> {
    let original = fs::read(&config.input)
        .map_err(|error| format!("cannot read {}: {error}", config.input.display()))?;
    let built = build_lobby_equip_probe()?;
    if region_matches(
        &original,
        LOBBY_EQUIP_PROBE_UNIVERSAL_OFFSET,
        &built.universal,
    ) {
        return Err(
            "lobby skin equip probe is already installed; refusing idempotent update".into(),
        );
    }
    let original_hash = hex(&sha256(&original));
    if original_hash != LOBBY_EQUIP_PROBE_BASE_SHA256 {
        return Err(format!(
            "unexpected lobby-equip-probe input SHA-256: {original_hash}; expected {LOBBY_EQUIP_PROBE_BASE_SHA256}"
        ));
    }
    if original.len() != LOBBY_EQUIP_PROBE_FILE_LENGTH {
        return Err("unexpected lobby-equip-probe input length".into());
    }
    require_lobby_equip_probe_preconditions(&original)?;
    verify_branch(
        &original,
        LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_HOOK_OFFSET,
        0xe8,
        0x1414f9260,
        "lobby equip probe original request call",
    )?;

    let caves = [
        (
            LOBBY_EQUIP_PROBE_UNIVERSAL_OFFSET,
            LOBBY_EQUIP_PROBE_UNIVERSAL_VA,
            LOBBY_EQUIP_PROBE_UNIVERSAL_CAPACITY,
            0x00u8,
            built.universal.as_slice(),
        ),
        (
            LOBBY_EQUIP_PROBE_FINISH_OFFSET,
            LOBBY_EQUIP_PROBE_FINISH_VA,
            LOBBY_EQUIP_PROBE_FINISH_CAPACITY,
            0xccu8,
            built.finish.as_slice(),
        ),
        (
            LOBBY_EQUIP_PROBE_TAB2_STUB_OFFSET,
            LOBBY_EQUIP_PROBE_TAB2_STUB_VA,
            LOBBY_EQUIP_PROBE_TAB2_STUB_CAPACITY,
            0xccu8,
            built.tab2.as_slice(),
        ),
        (
            LOBBY_EQUIP_PROBE_BINDING_STUB_OFFSET,
            LOBBY_EQUIP_PROBE_BINDING_STUB_VA,
            LOBBY_EQUIP_PROBE_BINDING_STUB_CAPACITY,
            0x00u8,
            built.binding.as_slice(),
        ),
        (
            LOBBY_EQUIP_PROBE_THUNK_STUB_OFFSET,
            LOBBY_EQUIP_PROBE_THUNK_STUB_VA,
            LOBBY_EQUIP_PROBE_THUNK_STUB_CAPACITY,
            0xccu8,
            built.thunk.as_slice(),
        ),
        (
            LOBBY_EQUIP_PROBE_PREDICATE_STUB_OFFSET,
            LOBBY_EQUIP_PROBE_PREDICATE_STUB_VA,
            LOBBY_EQUIP_PROBE_PREDICATE_STUB_CAPACITY,
            0xccu8,
            built.predicate.as_slice(),
        ),
        (
            LOBBY_EQUIP_PROBE_SECOND_STUB_OFFSET,
            LOBBY_EQUIP_PROBE_SECOND_STUB_VA,
            LOBBY_EQUIP_PROBE_SECOND_STUB_CAPACITY,
            0xccu8,
            built.second.as_slice(),
        ),
        (
            LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_STUB_OFFSET,
            LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_STUB_VA,
            LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_STUB_CAPACITY,
            0xccu8,
            built.preconstructor.as_slice(),
        ),
    ];
    for (offset, va, capacity, fill, _) in caves.iter() {
        let mapped_va = if *offset == LOBBY_EQUIP_PROBE_UNIVERSAL_OFFSET {
            DIRECT_TABS_SECTION_VA + (*offset - DIRECT_TABS_SECTION_RAW_OFFSET) as u64
        } else {
            raw_to_va(*offset)
        };
        if mapped_va != *va {
            return Err("lobby equip probe cave VA/raw mismatch".into());
        }
        let cave = original
            .get(*offset..*offset + *capacity)
            .ok_or("probe cave outside file")?;
        if cave.iter().any(|byte| *byte != *fill) {
            return Err(format!(
                "lobby equip probe cave at 0x{offset:x} is not pristine"
            ));
        }
    }
    let hook_specs = [
        (
            LOBBY_EQUIP_PROBE_TAB2_HOOK_OFFSET,
            LOBBY_EQUIP_PROBE_TAB2_HOOK_VA,
            LOBBY_EQUIP_PROBE_TAB2_HOOK_ORIGINAL.as_slice(),
            LOBBY_EQUIP_PROBE_TAB2_STUB_VA,
        ),
        (
            LOBBY_EQUIP_PROBE_BINDING_HOOK_OFFSET,
            LOBBY_EQUIP_PROBE_BINDING_HOOK_VA,
            LOBBY_EQUIP_PROBE_BINDING_HOOK_ORIGINAL.as_slice(),
            LOBBY_EQUIP_PROBE_BINDING_STUB_VA,
        ),
        (
            LOBBY_EQUIP_PROBE_THUNK_HOOK_OFFSET,
            LOBBY_EQUIP_PROBE_THUNK_HOOK_VA,
            LOBBY_EQUIP_PROBE_THUNK_HOOK_ORIGINAL.as_slice(),
            LOBBY_EQUIP_PROBE_THUNK_STUB_VA,
        ),
        (
            LOBBY_EQUIP_PROBE_PREDICATE_HOOK_OFFSET,
            LOBBY_EQUIP_PROBE_PREDICATE_HOOK_VA,
            LOBBY_EQUIP_PROBE_PREDICATE_HOOK_ORIGINAL.as_slice(),
            LOBBY_EQUIP_PROBE_PREDICATE_STUB_VA,
        ),
        (
            LOBBY_EQUIP_PROBE_SECOND_HOOK_OFFSET,
            LOBBY_EQUIP_PROBE_SECOND_HOOK_VA,
            LOBBY_EQUIP_PROBE_SECOND_HOOK_ORIGINAL.as_slice(),
            LOBBY_EQUIP_PROBE_SECOND_STUB_VA,
        ),
        (
            LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_HOOK_OFFSET,
            LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_HOOK_VA,
            LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_HOOK_ORIGINAL.as_slice(),
            LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_STUB_VA,
        ),
    ];
    let mut hook_patches = Vec::new();
    for (offset, va, expected, stub_va) in hook_specs.iter() {
        if raw_to_va(*offset) != *va {
            return Err("lobby equip probe hook VA/raw mismatch".into());
        }
        require_region(
            &original,
            *offset,
            expected,
            "lobby equip probe original hook",
        )?;
        hook_patches.push(lobby_equip_probe_jump_patch(expected, *va, *stub_va)?);
    }

    let mut patched = original.clone();
    for (index, (offset, _, _, _, _)) in caves.iter().enumerate() {
        let code = [
            built.universal.as_slice(),
            built.finish.as_slice(),
            built.tab2.as_slice(),
            built.binding.as_slice(),
            built.thunk.as_slice(),
            built.predicate.as_slice(),
            built.second.as_slice(),
            built.preconstructor.as_slice(),
        ][index];
        patched[*offset..*offset + code.len()].copy_from_slice(code);
    }
    for (index, (offset, _, _, _)) in hook_specs.iter().enumerate() {
        patched[*offset..*offset + hook_patches[index].len()].copy_from_slice(&hook_patches[index]);
    }

    for (offset, _, capacity, fill, code) in caves.iter() {
        require_region(&patched, *offset, code, "written lobby equip probe cave")?;
        let remaining = patched
            .get(*offset + code.len()..*offset + *capacity)
            .ok_or("remaining probe cave outside file")?;
        if remaining.iter().any(|byte| *byte != *fill) {
            return Err("lobby equip probe stub exceeds its cave".into());
        }
    }
    for (index, (offset, _, _, _)) in hook_specs.iter().enumerate() {
        require_region(
            &patched,
            *offset,
            &hook_patches[index],
            "written lobby equip probe hook",
        )?;
    }
    for (offset, _, _, stub_va) in hook_specs.iter() {
        verify_branch(
            &patched,
            *offset,
            0xe9,
            *stub_va,
            "written lobby equip probe hook target",
        )?;
    }
    for (offset, payload_length) in [
        (LOBBY_EQUIP_PROBE_TAB2_STUB_OFFSET, 2usize),
        (LOBBY_EQUIP_PROBE_BINDING_STUB_OFFSET, 2),
        (LOBBY_EQUIP_PROBE_THUNK_STUB_OFFSET, 2),
        (LOBBY_EQUIP_PROBE_PREDICATE_STUB_OFFSET, 1),
        (LOBBY_EQUIP_PROBE_SECOND_STUB_OFFSET, 4),
        (LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_STUB_OFFSET, 2),
    ] {
        verify_branch(
            &patched,
            offset + payload_length + 25,
            0xe9,
            LOBBY_EQUIP_PROBE_UNIVERSAL_VA,
            "written lobby equip probe universal target",
        )?;
    }
    let actual_finish = branch_target(
        &patched,
        LOBBY_EQUIP_PROBE_UNIVERSAL_OFFSET + built.universal.len() - 5,
        LOBBY_EQUIP_PROBE_UNIVERSAL_VA + built.universal.len() as u64 - 5,
        0xe9,
        "written lobby equip probe finish target",
    )?;
    if actual_finish != LOBBY_EQUIP_PROBE_FINISH_VA {
        return Err("lobby equip probe finish target mismatch".into());
    }
    verify_branch(
        &patched,
        LOBBY_EQUIP_PROBE_FINISH_OFFSET + 25,
        0xe8,
        LOBBY_EQUIP_PROBE_WRITER_VA,
        "written lobby equip probe writer target",
    )?;
    let sequence_displacement = read_u32_at(&patched, LOBBY_EQUIP_PROBE_FINISH_OFFSET + 10)? as i32;
    if (LOBBY_EQUIP_PROBE_FINISH_VA + 14) as i64 + sequence_displacement as i64
        != LOBBY_EQUIP_PROBE_SEQUENCE_VA as i64
    {
        return Err("lobby equip probe sequence RIP target mismatch".into());
    }
    verify_branch(
        &patched,
        LOBBY_EQUIP_PROBE_PRECONSTRUCTOR_STUB_OFFSET + 38,
        0xe8,
        0x1414f9260,
        "written lobby equip probe relocated request call",
    )?;
    require_lobby_equip_probe_preconditions(&patched)?;
    require_region(
        &patched,
        CUSTOM_BOT_DEFAULTS_CAVE_OFFSET,
        &original[CUSTOM_BOT_DEFAULTS_CAVE_OFFSET
            ..CUSTOM_BOT_DEFAULTS_CAVE_OFFSET + CUSTOM_BOT_DEFAULTS_CAVE_LENGTH],
        "preserved lobby equip probe AddBot cave",
    )?;

    let mut allowed = Vec::new();
    for (offset, _, _, _, code) in caves.iter() {
        allowed.push((*offset, code.len()));
    }
    for (index, (offset, _, _, _)) in hook_specs.iter().enumerate() {
        allowed.push((*offset, hook_patches[index].len()));
    }
    verify_changes_within(&original, &patched, &allowed)?;
    let differences = original
        .iter()
        .zip(&patched)
        .filter(|(old, new)| old != new)
        .count();
    if patched.len() != original.len() || differences != LOBBY_EQUIP_PROBE_CHANGED_POSITIONS {
        return Err(format!(
            "lobby equip probe changed {differences} positions; expected {LOBBY_EQUIP_PROBE_CHANGED_POSITIONS}"
        ));
    }

    let patched_hash = hex(&sha256(&patched));
    if let Some(parent) = config.output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(&config.output, &patched)
        .map_err(|error| format!("cannot write {}: {error}", config.output.display()))?;
    println!("mode=probe_lobby_skin_equip");
    println!("original_sha256={original_hash}");
    println!("patched_sha256={patched_hash}");
    println!("record_magic=OPRP0006");
    println!("record_size={LOBBY_EQUIP_PROBE_RECORD_SIZE}");
    println!("writer_va=0x{LOBBY_EQUIP_PROBE_WRITER_VA:x}");
    println!("sequence_va=0x{LOBBY_EQUIP_PROBE_SEQUENCE_VA:x}");
    println!("log_path_va=0x{LOBBY_EQUIP_PROBE_LOG_PATH_VA:x}");
    println!("universal_raw=0x{LOBBY_EQUIP_PROBE_UNIVERSAL_OFFSET:x}");
    println!("universal_va=0x{LOBBY_EQUIP_PROBE_UNIVERSAL_VA:x}");
    println!("universal_length={}", built.universal.len());
    println!("finish_raw=0x{LOBBY_EQUIP_PROBE_FINISH_OFFSET:x}");
    println!("finish_va=0x{LOBBY_EQUIP_PROBE_FINISH_VA:x}");
    println!("finish_length={}", built.finish.len());
    println!("tab2_stub_length={}", built.tab2.len());
    println!("binding_stub_length={}", built.binding.len());
    println!("thunk_stub_length={}", built.thunk.len());
    println!("predicate_stub_length={}", built.predicate.len());
    println!("second_stub_length={}", built.second.len());
    println!("preconstructor_stub_length={}", built.preconstructor.len());
    println!("changed_positions={differences}");
    println!("output={}", config.output.display());
    Ok(())
}

fn validate_selective_lobby_skin_equip(config: &Config) -> Result<(), String> {
    if config.unlock_custom_draft_skins
        || config.unlock_custom_draft_heroes
        || config.init_custom_bot_defaults
        || config.unlock_custom_bot_availability
        || config.unlock_skin_emotion_visibility
        || config.unlock_karma
        || config.unlock_skin_ownership
        || config.unlock_collection_heroes
        || config.update_collection_population_probe
        || config.update_collection_runtime_probe
        || config.update_collection_direct_tabs
        || config.update_collection_auto_select
        || config.collection_auto_select
        || config.collection_lifecycle_select
        || config.skip_onboarding
        || config.cdn_url.is_some()
        || config.guest
        || config.direct_login
        || config.local_token
        || config.multi_instance
        || config.auto_start
        || config.install_id
        || config.install_id_hex.is_some()
    {
        return Err(
            "--unlock-lobby-skin-equip accepts no other patch option; use only --input/--output/--overwrite with the exact custom-draft-skins base"
                .into(),
        );
    }
    Ok(())
}

fn lobby_skin_equip_patch_bytes() -> Result<([u8; 5], [u8; LOBBY_SKIN_EQUIP_STUB_LENGTH]), String> {
    let mut hook = [0u8; 5];
    write_branch(
        &mut hook,
        0,
        LOBBY_SKIN_EQUIP_HOOK_VA,
        0xe9,
        LOBBY_SKIN_EQUIP_STUB_VA,
        "lobby skin equip hook",
    )?;
    let mut stub = [0u8; LOBBY_SKIN_EQUIP_STUB_LENGTH];
    stub[..LOBBY_SKIN_EQUIP_STUB_RETURN_INDEX].copy_from_slice(LOBBY_SKIN_EQUIP_STUB_PREFIX);
    write_branch(
        &mut stub,
        LOBBY_SKIN_EQUIP_STUB_RETURN_INDEX,
        LOBBY_SKIN_EQUIP_STUB_VA + LOBBY_SKIN_EQUIP_STUB_RETURN_INDEX as u64,
        0xe9,
        LOBBY_SKIN_EQUIP_CONTINUATION_VA,
        "lobby skin equip continuation",
    )?;
    Ok((hook, stub))
}

fn lobby_skin_equip_has_patch(
    bytes: &[u8],
    hook: &[u8; 5],
    stub: &[u8; LOBBY_SKIN_EQUIP_STUB_LENGTH],
) -> bool {
    region_matches(bytes, LOBBY_SKIN_EQUIP_HOOK_OFFSET, hook)
        && region_matches(bytes, LOBBY_SKIN_EQUIP_STUB_OFFSET, stub)
        && region_matches(
            bytes,
            LOBBY_SKIN_EQUIP_CONTINUATION_OFFSET,
            LOBBY_SKIN_EQUIP_CONTINUATION_ORIGINAL,
        )
}

fn require_lobby_skin_equip_preconditions(bytes: &[u8]) -> Result<(), String> {
    require_custom_draft_skins_preconditions(bytes)?;
    let (prefilter, card) = custom_draft_skins_patched_windows();
    if !custom_draft_skins_has_patch(bytes, &prefilter, &card) {
        return Err(
            "lobby skin equip requires the exact eight-byte custom-draft-skins patch".into(),
        );
    }
    verify_branch(
        bytes,
        LOBBY_SKIN_EQUIP_GETTER_CALL_OFFSET,
        0xe8,
        LOBBY_SKIN_EQUIP_PENDING_HERO_GETTER_VA,
        "lobby skin equip pending HeroID getter",
    )?;
    verify_branch(
        bytes,
        LOBBY_SKIN_EQUIP_REQUEST_CALL_OFFSET,
        0xe8,
        LOBBY_SKIN_EQUIP_REQUEST_CONSTRUCTOR_VA,
        "lobby skin equip request constructor",
    )?;
    Ok(())
}

fn run_selective_lobby_skin_equip(config: &Config) -> Result<(), String> {
    let original = fs::read(&config.input)
        .map_err(|error| format!("cannot read {}: {error}", config.input.display()))?;
    let (hook, stub) = lobby_skin_equip_patch_bytes()?;
    if lobby_skin_equip_has_patch(&original, &hook, &stub) {
        return Err("lobby skin equip is already unlocked; refusing idempotent update".into());
    }
    let original_hash = hex(&sha256(&original));
    if original_hash != LOBBY_SKIN_EQUIP_BASE_SHA256 {
        return Err(format!(
            "unexpected lobby-skin-equip input SHA-256: {original_hash}; expected {LOBBY_SKIN_EQUIP_BASE_SHA256}"
        ));
    }
    if original.len() != LOBBY_SKIN_EQUIP_FILE_LENGTH {
        return Err(format!(
            "unexpected lobby-skin-equip input length: {}; expected {LOBBY_SKIN_EQUIP_FILE_LENGTH}",
            original.len()
        ));
    }
    require_region(
        &original,
        LOBBY_SKIN_EQUIP_HOOK_OFFSET,
        LOBBY_SKIN_EQUIP_HOOK_ORIGINAL,
        "lobby skin equip original pending HeroID load",
    )?;
    require_region(
        &original,
        LOBBY_SKIN_EQUIP_CONTINUATION_OFFSET,
        LOBBY_SKIN_EQUIP_CONTINUATION_ORIGINAL,
        "lobby skin equip original continuation",
    )?;
    let cave = original
        .get(
            LOBBY_SKIN_EQUIP_STUB_OFFSET
                ..LOBBY_SKIN_EQUIP_STUB_OFFSET + LOBBY_SKIN_EQUIP_CAVE_LENGTH,
        )
        .ok_or_else(|| "lobby skin equip cave is outside the file".to_string())?;
    if cave.iter().any(|byte| *byte != 0xcc) {
        return Err("lobby skin equip cave is not 31 bytes of INT3 padding".into());
    }
    require_lobby_skin_equip_preconditions(&original)?;

    let mappings = [
        (LOBBY_SKIN_EQUIP_HOOK_OFFSET, LOBBY_SKIN_EQUIP_HOOK_VA),
        (
            LOBBY_SKIN_EQUIP_CONTINUATION_OFFSET,
            LOBBY_SKIN_EQUIP_CONTINUATION_VA,
        ),
        (
            LOBBY_SKIN_EQUIP_GETTER_CALL_OFFSET,
            LOBBY_SKIN_EQUIP_GETTER_CALL_VA,
        ),
        (
            LOBBY_SKIN_EQUIP_REQUEST_CALL_OFFSET,
            LOBBY_SKIN_EQUIP_REQUEST_CALL_VA,
        ),
        (LOBBY_SKIN_EQUIP_STUB_OFFSET, LOBBY_SKIN_EQUIP_STUB_VA),
    ];
    if mappings
        .iter()
        .any(|(offset, va)| raw_to_va(*offset) != *va)
        || LOBBY_SKIN_EQUIP_HOOK_VA - 0x140000000 != u64::from(LOBBY_SKIN_EQUIP_HOOK_RVA)
        || LOBBY_SKIN_EQUIP_HOOK_OFFSET + 5 != LOBBY_SKIN_EQUIP_CONTINUATION_OFFSET
        || LOBBY_SKIN_EQUIP_STUB_RETURN_INDEX + 5 != LOBBY_SKIN_EQUIP_STUB_LENGTH
        || LOBBY_SKIN_EQUIP_STUB_OFFSET + LOBBY_SKIN_EQUIP_STUB_LENGTH
            > LOBBY_SKIN_EQUIP_STUB_OFFSET + LOBBY_SKIN_EQUIP_CAVE_LENGTH
        || LOBBY_SKIN_EQUIP_STUB_PREFIX[6] != 0x75
        || 8 + LOBBY_SKIN_EQUIP_STUB_PREFIX[7] as usize != LOBBY_SKIN_EQUIP_STUB_RETURN_INDEX
    {
        return Err("lobby skin equip VA/RVA/raw/cave/internal-branch mismatch".into());
    }

    let mut patched = original.clone();
    patched[LOBBY_SKIN_EQUIP_HOOK_OFFSET..LOBBY_SKIN_EQUIP_HOOK_OFFSET + hook.len()]
        .copy_from_slice(&hook);
    patched[LOBBY_SKIN_EQUIP_STUB_OFFSET..LOBBY_SKIN_EQUIP_STUB_OFFSET + stub.len()]
        .copy_from_slice(&stub);

    require_region(
        &patched,
        LOBBY_SKIN_EQUIP_HOOK_OFFSET,
        &hook,
        "written lobby skin equip hook",
    )?;
    require_region(
        &patched,
        LOBBY_SKIN_EQUIP_STUB_OFFSET,
        &stub,
        "written lobby skin equip fallback stub",
    )?;
    require_region(
        &patched,
        LOBBY_SKIN_EQUIP_CONTINUATION_OFFSET,
        LOBBY_SKIN_EQUIP_CONTINUATION_ORIGINAL,
        "preserved lobby skin equip continuation",
    )?;
    let remaining_cave = patched
        .get(
            LOBBY_SKIN_EQUIP_STUB_OFFSET + LOBBY_SKIN_EQUIP_STUB_LENGTH
                ..LOBBY_SKIN_EQUIP_STUB_OFFSET + LOBBY_SKIN_EQUIP_CAVE_LENGTH,
        )
        .ok_or_else(|| "remaining lobby skin equip cave is outside the file".to_string())?;
    if remaining_cave.iter().any(|byte| *byte != 0xcc) {
        return Err("lobby skin equip wrote outside the 27-byte stub".into());
    }
    let actual_hook = branch_target(
        &patched,
        LOBBY_SKIN_EQUIP_HOOK_OFFSET,
        LOBBY_SKIN_EQUIP_HOOK_VA,
        0xe9,
        "written lobby skin equip hook",
    )?;
    let actual_return = branch_target(
        &patched,
        LOBBY_SKIN_EQUIP_STUB_OFFSET + LOBBY_SKIN_EQUIP_STUB_RETURN_INDEX,
        LOBBY_SKIN_EQUIP_STUB_VA + LOBBY_SKIN_EQUIP_STUB_RETURN_INDEX as u64,
        0xe9,
        "written lobby skin equip return jump",
    )?;
    if actual_hook != LOBBY_SKIN_EQUIP_STUB_VA || actual_return != LOBBY_SKIN_EQUIP_CONTINUATION_VA
    {
        return Err("lobby skin equip relative target verification failed".into());
    }
    require_lobby_skin_equip_preconditions(&patched)?;
    verify_changes_within(
        &original,
        &patched,
        &[
            (LOBBY_SKIN_EQUIP_HOOK_OFFSET, hook.len()),
            (LOBBY_SKIN_EQUIP_STUB_OFFSET, stub.len()),
        ],
    )?;
    let differences = original
        .iter()
        .zip(&patched)
        .filter(|(old, new)| old != new)
        .count();
    if patched.len() != original.len() || differences != LOBBY_SKIN_EQUIP_CHANGED_POSITIONS {
        return Err(format!(
            "lobby skin equip changed {differences} positions; expected {LOBBY_SKIN_EQUIP_CHANGED_POSITIONS}"
        ));
    }

    let patched_hash = hex(&sha256(&patched));
    if let Some(parent) = config.output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(&config.output, &patched)
        .map_err(|error| format!("cannot write {}: {error}", config.output.display()))?;
    println!("mode=unlock_lobby_skin_equip");
    println!("original_sha256={original_hash}");
    println!("patched_sha256={patched_hash}");
    println!("hook_raw_offset=0x{LOBBY_SKIN_EQUIP_HOOK_OFFSET:x}");
    println!("hook_va=0x{LOBBY_SKIN_EQUIP_HOOK_VA:x}");
    println!("hook_rva=0x{LOBBY_SKIN_EQUIP_HOOK_RVA:x}");
    println!("hook_original={:02x?}", LOBBY_SKIN_EQUIP_HOOK_ORIGINAL);
    println!("hook_patched={hook:02x?}");
    println!("stub_raw_offset=0x{LOBBY_SKIN_EQUIP_STUB_OFFSET:x}");
    println!("stub_va=0x{LOBBY_SKIN_EQUIP_STUB_VA:x}");
    println!("stub_length={LOBBY_SKIN_EQUIP_STUB_LENGTH}");
    println!("stub_bytes={stub:02x?}");
    println!("continuation_raw_offset=0x{LOBBY_SKIN_EQUIP_CONTINUATION_OFFSET:x}");
    println!("continuation_va=0x{LOBBY_SKIN_EQUIP_CONTINUATION_VA:x}");
    println!("request_constructor_va=0x{LOBBY_SKIN_EQUIP_REQUEST_CONSTRUCTOR_VA:x}");
    println!("changed_positions={differences}");
    println!("output={}", config.output.display());
    Ok(())
}

fn validate_selective_custom_draft_skins(config: &Config) -> Result<(), String> {
    if config.unlock_custom_draft_heroes
        || config.init_custom_bot_defaults
        || config.unlock_custom_bot_availability
        || config.unlock_skin_emotion_visibility
        || config.unlock_karma
        || config.unlock_skin_ownership
        || config.unlock_collection_heroes
        || config.update_collection_population_probe
        || config.update_collection_runtime_probe
        || config.update_collection_direct_tabs
        || config.update_collection_auto_select
        || config.collection_auto_select
        || config.collection_lifecycle_select
        || config.skip_onboarding
        || config.cdn_url.is_some()
        || config.guest
        || config.direct_login
        || config.local_token
        || config.multi_instance
        || config.auto_start
        || config.install_id
        || config.install_id_hex.is_some()
    {
        return Err(
            "--unlock-custom-draft-skins accepts no other patch option; use only --input/--output/--overwrite with the exact custom-draft-access base"
                .into(),
        );
    }
    Ok(())
}

fn custom_draft_skins_patched_windows() -> ([u8; 36], [u8; 28]) {
    let prefilter_branch_index =
        CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_OFFSET - CUSTOM_DRAFT_SKINS_PREFILTER_WINDOW_OFFSET;
    let mut prefilter = *CUSTOM_DRAFT_SKINS_PREFILTER_WINDOW_ORIGINAL;
    prefilter[prefilter_branch_index
        ..prefilter_branch_index + CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_NOPS.len()]
        .copy_from_slice(CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_NOPS);

    let card_branch_index =
        CUSTOM_DRAFT_SKINS_CARD_BRANCH_OFFSET - CUSTOM_DRAFT_SKINS_CARD_WINDOW_OFFSET;
    let mut card = *CUSTOM_DRAFT_SKINS_CARD_WINDOW_ORIGINAL;
    card[card_branch_index..card_branch_index + CUSTOM_DRAFT_SKINS_CARD_BRANCH_NOPS.len()]
        .copy_from_slice(CUSTOM_DRAFT_SKINS_CARD_BRANCH_NOPS);
    (prefilter, card)
}

fn custom_draft_skins_has_patch(bytes: &[u8], prefilter: &[u8; 36], card: &[u8; 28]) -> bool {
    region_matches(bytes, CUSTOM_DRAFT_SKINS_PREFILTER_WINDOW_OFFSET, prefilter)
        && region_matches(bytes, CUSTOM_DRAFT_SKINS_CARD_WINDOW_OFFSET, card)
        && region_matches(
            bytes,
            CUSTOM_DRAFT_SKINS_PREFILTER_CONTINUATION_OFFSET,
            CUSTOM_DRAFT_SKINS_PREFILTER_CONTINUATION,
        )
        && region_matches(
            bytes,
            CUSTOM_DRAFT_SKINS_CARD_CONTINUATION_OFFSET,
            CUSTOM_DRAFT_SKINS_CARD_CONTINUATION,
        )
}

fn custom_draft_skins_content_contexts() -> ([u8; 16], [u8; 16]) {
    let aspectos_index = ASPECTOS_VISIBILITY_OFFSET - ASPECTOS_VISIBILITY_CONTEXT_OFFSET;
    let mut aspectos = *ASPECTOS_VISIBILITY_CONTEXT;
    aspectos[aspectos_index..aspectos_index + CONTENT_VISIBILITY_NOPS.len()]
        .copy_from_slice(CONTENT_VISIBILITY_NOPS);
    let gesto_index = GESTO_VISIBILITY_OFFSET - GESTO_VISIBILITY_CONTEXT_OFFSET;
    let mut gesto = *GESTO_VISIBILITY_CONTEXT;
    gesto[gesto_index..gesto_index + CONTENT_VISIBILITY_NOPS.len()]
        .copy_from_slice(CONTENT_VISIBILITY_NOPS);
    (aspectos, gesto)
}

fn require_custom_draft_skins_preconditions(bytes: &[u8]) -> Result<(), String> {
    require_custom_draft_access_preconditions(bytes)?;
    let (grid, bot) = custom_draft_access_patched_windows();
    if !custom_draft_access_has_patch(bytes, &grid, &bot) {
        return Err(
            "custom draft skins requires the exact draft-access grid and Custom bot wrapper patches"
                .into(),
        );
    }
    let (aspectos, gesto) = custom_draft_skins_content_contexts();
    for (offset, expected, label) in [
        (
            SKIN_OWNERSHIP_DISABLED_BRANCH_OFFSET,
            SKIN_OWNERSHIP_DISABLED_BRANCH_NOPS.as_slice(),
            "custom draft skins HasSkin precondition",
        ),
        (
            ASPECTOS_VISIBILITY_CONTEXT_OFFSET,
            aspectos.as_slice(),
            "custom draft skins Collection Aspectos precondition",
        ),
        (
            GESTO_VISIBILITY_CONTEXT_OFFSET,
            gesto.as_slice(),
            "custom draft skins Collection Gesto precondition",
        ),
        (
            CUSTOM_DRAFT_SKINS_BANNED_CLICK_GUARD_OFFSET,
            CUSTOM_DRAFT_SKINS_BANNED_CLICK_GUARD.as_slice(),
            "custom draft skins IsSkinBanned click guard",
        ),
    ] {
        require_region(bytes, offset, expected, label)?;
    }
    verify_branch(
        bytes,
        CUSTOM_DRAFT_SKINS_PREFILTER_CALL_OFFSET,
        0xe8,
        IS_SKIN_DISABLED_VA,
        "custom draft skins prefilter IsSkinDisabled call",
    )?;
    verify_branch(
        bytes,
        CUSTOM_DRAFT_SKINS_CARD_CALL_OFFSET,
        0xe8,
        IS_SKIN_DISABLED_VA,
        "custom draft skins card IsSkinDisabled call",
    )?;
    Ok(())
}

fn run_selective_custom_draft_skins(config: &Config) -> Result<(), String> {
    let original = fs::read(&config.input)
        .map_err(|error| format!("cannot read {}: {error}", config.input.display()))?;
    let (prefilter_window, card_window) = custom_draft_skins_patched_windows();
    if custom_draft_skins_has_patch(&original, &prefilter_window, &card_window) {
        return Err("custom draft skins are already unlocked; refusing idempotent update".into());
    }
    let original_hash = hex(&sha256(&original));
    if original_hash != CUSTOM_DRAFT_SKINS_BASE_SHA256 {
        return Err(format!(
            "unexpected custom-draft-skins input SHA-256: {original_hash}; expected {CUSTOM_DRAFT_SKINS_BASE_SHA256}"
        ));
    }
    if original.len() != CUSTOM_DRAFT_SKINS_FILE_LENGTH {
        return Err(format!(
            "unexpected custom-draft-skins input length: {}; expected {CUSTOM_DRAFT_SKINS_FILE_LENGTH}",
            original.len()
        ));
    }
    for (offset, expected, label) in [
        (
            CUSTOM_DRAFT_SKINS_PREFILTER_WINDOW_OFFSET,
            CUSTOM_DRAFT_SKINS_PREFILTER_WINDOW_ORIGINAL.as_slice(),
            "custom draft skins prefilter 36-byte window",
        ),
        (
            CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_OFFSET,
            CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_ORIGINAL.as_slice(),
            "custom draft skins prefilter disabled branch",
        ),
        (
            CUSTOM_DRAFT_SKINS_CARD_WINDOW_OFFSET,
            CUSTOM_DRAFT_SKINS_CARD_WINDOW_ORIGINAL.as_slice(),
            "custom draft skins card 28-byte window",
        ),
        (
            CUSTOM_DRAFT_SKINS_CARD_BRANCH_OFFSET,
            CUSTOM_DRAFT_SKINS_CARD_BRANCH_ORIGINAL.as_slice(),
            "custom draft skins card disabled branch",
        ),
        (
            CUSTOM_DRAFT_SKINS_PREFILTER_CONTINUATION_OFFSET,
            CUSTOM_DRAFT_SKINS_PREFILTER_CONTINUATION.as_slice(),
            "custom draft skins prefilter continuation",
        ),
        (
            CUSTOM_DRAFT_SKINS_CARD_CONTINUATION_OFFSET,
            CUSTOM_DRAFT_SKINS_CARD_CONTINUATION.as_slice(),
            "custom draft skins card continuation",
        ),
    ] {
        require_region(&original, offset, expected, label)?;
    }
    require_custom_draft_skins_preconditions(&original)?;

    let mappings = [
        (
            CUSTOM_DRAFT_SKINS_PREFILTER_WINDOW_OFFSET,
            CUSTOM_DRAFT_SKINS_PREFILTER_WINDOW_VA,
        ),
        (
            CUSTOM_DRAFT_SKINS_PREFILTER_CALL_OFFSET,
            CUSTOM_DRAFT_SKINS_PREFILTER_CALL_VA,
        ),
        (
            CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_OFFSET,
            CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_VA,
        ),
        (
            CUSTOM_DRAFT_SKINS_PREFILTER_CONTINUATION_OFFSET,
            CUSTOM_DRAFT_SKINS_PREFILTER_CONTINUATION_VA,
        ),
        (
            CUSTOM_DRAFT_SKINS_CARD_WINDOW_OFFSET,
            CUSTOM_DRAFT_SKINS_CARD_WINDOW_VA,
        ),
        (
            CUSTOM_DRAFT_SKINS_CARD_CALL_OFFSET,
            CUSTOM_DRAFT_SKINS_CARD_CALL_VA,
        ),
        (
            CUSTOM_DRAFT_SKINS_CARD_BRANCH_OFFSET,
            CUSTOM_DRAFT_SKINS_CARD_BRANCH_VA,
        ),
        (
            CUSTOM_DRAFT_SKINS_CARD_CONTINUATION_OFFSET,
            CUSTOM_DRAFT_SKINS_CARD_CONTINUATION_VA,
        ),
        (
            CUSTOM_DRAFT_SKINS_BANNED_CLICK_GUARD_OFFSET,
            CUSTOM_DRAFT_SKINS_BANNED_CLICK_GUARD_VA,
        ),
    ];
    if mappings
        .iter()
        .any(|(offset, va)| raw_to_va(*offset) != *va)
        || CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_VA - 0x140000000
            != u64::from(CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_RVA)
        || CUSTOM_DRAFT_SKINS_CARD_BRANCH_VA - 0x140000000
            != u64::from(CUSTOM_DRAFT_SKINS_CARD_BRANCH_RVA)
        || CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_VA + 2 + 0x2b != 0x14189ad12
        || CUSTOM_DRAFT_SKINS_CARD_BRANCH_VA + 6 + 0x39c != 0x141874ab8
    {
        return Err("custom draft skins VA/RVA/raw/branch mapping mismatch".into());
    }

    let mut patched = original.clone();
    patched[CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_OFFSET
        ..CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_OFFSET
            + CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_NOPS.len()]
        .copy_from_slice(CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_NOPS);
    patched[CUSTOM_DRAFT_SKINS_CARD_BRANCH_OFFSET
        ..CUSTOM_DRAFT_SKINS_CARD_BRANCH_OFFSET + CUSTOM_DRAFT_SKINS_CARD_BRANCH_NOPS.len()]
        .copy_from_slice(CUSTOM_DRAFT_SKINS_CARD_BRANCH_NOPS);

    require_region(
        &patched,
        CUSTOM_DRAFT_SKINS_PREFILTER_WINDOW_OFFSET,
        &prefilter_window,
        "written custom draft skins prefilter window",
    )?;
    require_region(
        &patched,
        CUSTOM_DRAFT_SKINS_CARD_WINDOW_OFFSET,
        &card_window,
        "written custom draft skins card window",
    )?;
    require_custom_draft_skins_preconditions(&patched)?;
    require_region(
        &patched,
        CUSTOM_BOT_DEFAULTS_CAVE_OFFSET,
        &original[CUSTOM_BOT_DEFAULTS_CAVE_OFFSET
            ..CUSTOM_BOT_DEFAULTS_CAVE_OFFSET + CUSTOM_BOT_DEFAULTS_CAVE_LENGTH],
        "preserved custom draft skins AddBot defaults cave",
    )?;
    if !custom_draft_skins_has_patch(&patched, &prefilter_window, &card_window) {
        return Err("custom draft skins final patch verification failed".into());
    }
    verify_changes_within(
        &original,
        &patched,
        &[
            (
                CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_OFFSET,
                CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_NOPS.len(),
            ),
            (
                CUSTOM_DRAFT_SKINS_CARD_BRANCH_OFFSET,
                CUSTOM_DRAFT_SKINS_CARD_BRANCH_NOPS.len(),
            ),
        ],
    )?;
    let differences = original
        .iter()
        .zip(&patched)
        .filter(|(old, new)| old != new)
        .count();
    if patched.len() != original.len() || differences != CUSTOM_DRAFT_SKINS_CHANGED_POSITIONS {
        return Err(format!(
            "custom draft skins changed {differences} positions; expected {CUSTOM_DRAFT_SKINS_CHANGED_POSITIONS}"
        ));
    }

    let patched_hash = hex(&sha256(&patched));
    if let Some(parent) = config.output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(&config.output, &patched)
        .map_err(|error| format!("cannot write {}: {error}", config.output.display()))?;
    println!("mode=unlock_custom_draft_skins");
    println!("original_sha256={original_hash}");
    println!("patched_sha256={patched_hash}");
    println!("prefilter_window_raw_offset=0x{CUSTOM_DRAFT_SKINS_PREFILTER_WINDOW_OFFSET:x}");
    println!("prefilter_window_va=0x{CUSTOM_DRAFT_SKINS_PREFILTER_WINDOW_VA:x}");
    println!("prefilter_call_raw_offset=0x{CUSTOM_DRAFT_SKINS_PREFILTER_CALL_OFFSET:x}");
    println!("prefilter_call_va=0x{CUSTOM_DRAFT_SKINS_PREFILTER_CALL_VA:x}");
    println!("prefilter_branch_raw_offset=0x{CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_OFFSET:x}");
    println!("prefilter_branch_va=0x{CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_VA:x}");
    println!("prefilter_branch_rva=0x{CUSTOM_DRAFT_SKINS_PREFILTER_BRANCH_RVA:x}");
    println!("prefilter_continuation_va=0x{CUSTOM_DRAFT_SKINS_PREFILTER_CONTINUATION_VA:x}");
    println!("card_window_raw_offset=0x{CUSTOM_DRAFT_SKINS_CARD_WINDOW_OFFSET:x}");
    println!("card_window_va=0x{CUSTOM_DRAFT_SKINS_CARD_WINDOW_VA:x}");
    println!("card_call_raw_offset=0x{CUSTOM_DRAFT_SKINS_CARD_CALL_OFFSET:x}");
    println!("card_call_va=0x{CUSTOM_DRAFT_SKINS_CARD_CALL_VA:x}");
    println!("card_branch_raw_offset=0x{CUSTOM_DRAFT_SKINS_CARD_BRANCH_OFFSET:x}");
    println!("card_branch_va=0x{CUSTOM_DRAFT_SKINS_CARD_BRANCH_VA:x}");
    println!("card_branch_rva=0x{CUSTOM_DRAFT_SKINS_CARD_BRANCH_RVA:x}");
    println!("card_continuation_va=0x{CUSTOM_DRAFT_SKINS_CARD_CONTINUATION_VA:x}");
    println!("banned_click_guard_raw_offset=0x{CUSTOM_DRAFT_SKINS_BANNED_CLICK_GUARD_OFFSET:x}");
    println!("banned_click_guard_va=0x{CUSTOM_DRAFT_SKINS_BANNED_CLICK_GUARD_VA:x}");
    println!("changed_positions={differences}");
    println!("output={}", config.output.display());
    Ok(())
}

fn validate_selective_custom_draft_access(config: &Config) -> Result<(), String> {
    if config.init_custom_bot_defaults
        || config.unlock_custom_bot_availability
        || config.unlock_skin_emotion_visibility
        || config.unlock_karma
        || config.unlock_skin_ownership
        || config.unlock_collection_heroes
        || config.update_collection_population_probe
        || config.update_collection_runtime_probe
        || config.update_collection_direct_tabs
        || config.update_collection_auto_select
        || config.collection_auto_select
        || config.collection_lifecycle_select
        || config.skip_onboarding
        || config.cdn_url.is_some()
        || config.guest
        || config.direct_login
        || config.local_token
        || config.multi_instance
        || config.auto_start
        || config.install_id
        || config.install_id_hex.is_some()
    {
        return Err(
            "--unlock-custom-draft-heroes accepts no other patch option; use only --input/--output/--overwrite with the exact custom-bot-defaults base"
                .into(),
        );
    }
    Ok(())
}

fn custom_draft_access_patched_windows() -> ([u8; 64], [u8; 16]) {
    let grid_branch_index =
        CUSTOM_DRAFT_ACCESS_GRID_BRANCH_OFFSET - CUSTOM_DRAFT_ACCESS_GRID_WINDOW_OFFSET;
    let mut grid = *CUSTOM_DRAFT_ACCESS_GRID_WINDOW_ORIGINAL;
    grid[grid_branch_index..grid_branch_index + CUSTOM_DRAFT_ACCESS_GRID_BRANCH_NOPS.len()]
        .copy_from_slice(CUSTOM_DRAFT_ACCESS_GRID_BRANCH_NOPS);

    let bot_branch_index =
        CUSTOM_DRAFT_ACCESS_BOT_BRANCH_OFFSET - CUSTOM_DRAFT_ACCESS_BOT_WINDOW_OFFSET;
    let mut bot = *CUSTOM_DRAFT_ACCESS_BOT_WINDOW_ORIGINAL;
    bot[bot_branch_index..bot_branch_index + CUSTOM_DRAFT_ACCESS_BOT_BRANCH_PATCHED.len()]
        .copy_from_slice(CUSTOM_DRAFT_ACCESS_BOT_BRANCH_PATCHED);
    (grid, bot)
}

fn custom_draft_access_has_patch(bytes: &[u8], grid: &[u8; 64], bot: &[u8; 16]) -> bool {
    region_matches(bytes, CUSTOM_DRAFT_ACCESS_GRID_WINDOW_OFFSET, grid)
        && region_matches(bytes, CUSTOM_DRAFT_ACCESS_BOT_WINDOW_OFFSET, bot)
        && region_matches(
            bytes,
            CUSTOM_DRAFT_ACCESS_BOT_CONTINUATION_OFFSET,
            CUSTOM_DRAFT_ACCESS_BOT_CONTINUATION,
        )
}

fn require_custom_draft_access_preconditions(bytes: &[u8]) -> Result<(), String> {
    verify_custom_bot_pe(bytes, CUSTOM_BOT_DEFAULTS_OPLOG_VIRTUAL_SIZE)?;
    let availability_window = custom_bot_defaults_availability_window();
    require_region(
        bytes,
        CUSTOM_BOT_AVAILABILITY_WINDOW_OFFSET,
        &availability_window,
        "custom draft access AddBot availability precondition",
    )?;
    let (onclick, random, changed) = custom_bot_defaults_stubs()?;
    if !custom_bot_defaults_has_patch(bytes, &onclick, &random, &changed) {
        return Err(
            "custom draft access requires the exact AddBot defaults hooks and cave stubs".into(),
        );
    }
    verify_custom_bot_defaults_stub_branches(bytes)?;
    let runtime_blob = decode_runtime_probe_blob()?;
    require_region(
        bytes,
        RUNTIME_PROBE_SECTION_RAW_OFFSET,
        &runtime_blob,
        "custom draft access existing .oplog blob",
    )?;
    for (offset, expected, label) in [
        (
            COLLECTION_UNLOCK_DISABLED_BRANCH_OFFSET,
            COLLECTION_UNLOCK_DISABLED_BRANCH_NOPS.as_slice(),
            "custom draft access Collection precondition",
        ),
        (
            HERO_OWNERSHIP_PRECONDITION_OFFSET,
            HERO_OWNERSHIP_PRECONDITION.as_slice(),
            "custom draft access HasHero precondition",
        ),
        (
            KARMA_PC_LEVEL_OFFSET,
            KARMA_PC_LEVEL_PATCHED.as_slice(),
            "custom draft access Karma PC159 precondition",
        ),
        (
            KARMA_DRAFT_LEVEL_OFFSET,
            KARMA_DRAFT_LEVEL_PATCHED.as_slice(),
            "custom draft access Karma draft precondition",
        ),
        (
            KARMA_COLLECTION_LEVEL_OFFSET,
            KARMA_COLLECTION_LEVEL_PATCHED.as_slice(),
            "custom draft access Karma collection precondition",
        ),
    ] {
        require_region(bytes, offset, expected, label)?;
    }
    Ok(())
}

fn run_selective_custom_draft_access(config: &Config) -> Result<(), String> {
    let original = fs::read(&config.input)
        .map_err(|error| format!("cannot read {}: {error}", config.input.display()))?;
    let (grid_window, bot_window) = custom_draft_access_patched_windows();
    if custom_draft_access_has_patch(&original, &grid_window, &bot_window) {
        return Err("custom draft heroes are already unlocked; refusing idempotent update".into());
    }
    let original_hash = hex(&sha256(&original));
    if original_hash != CUSTOM_DRAFT_ACCESS_BASE_SHA256 {
        return Err(format!(
            "unexpected custom-draft-access input SHA-256: {original_hash}; expected {CUSTOM_DRAFT_ACCESS_BASE_SHA256}"
        ));
    }
    require_region(
        &original,
        CUSTOM_DRAFT_ACCESS_GRID_WINDOW_OFFSET,
        CUSTOM_DRAFT_ACCESS_GRID_WINDOW_ORIGINAL,
        "custom draft access grid 64-byte window",
    )?;
    require_region(
        &original,
        CUSTOM_DRAFT_ACCESS_GRID_BRANCH_OFFSET,
        CUSTOM_DRAFT_ACCESS_GRID_BRANCH_ORIGINAL,
        "custom draft access grid disabled branch",
    )?;
    require_region(
        &original,
        CUSTOM_DRAFT_ACCESS_BOT_WINDOW_OFFSET,
        CUSTOM_DRAFT_ACCESS_BOT_WINDOW_ORIGINAL,
        "custom draft access bot activation window",
    )?;
    require_region(
        &original,
        CUSTOM_DRAFT_ACCESS_BOT_BRANCH_OFFSET,
        CUSTOM_DRAFT_ACCESS_BOT_BRANCH_ORIGINAL,
        "custom draft access bot activation branch",
    )?;
    require_region(
        &original,
        CUSTOM_DRAFT_ACCESS_BOT_CONTINUATION_OFFSET,
        CUSTOM_DRAFT_ACCESS_BOT_CONTINUATION,
        "custom draft access bot activation destination",
    )?;
    require_custom_draft_access_preconditions(&original)?;

    if raw_to_va(CUSTOM_DRAFT_ACCESS_GRID_WINDOW_OFFSET) != CUSTOM_DRAFT_ACCESS_GRID_WINDOW_VA
        || raw_to_va(CUSTOM_DRAFT_ACCESS_GRID_BRANCH_OFFSET) != CUSTOM_DRAFT_ACCESS_GRID_BRANCH_VA
        || CUSTOM_DRAFT_ACCESS_GRID_BRANCH_VA - 0x140000000
            != u64::from(CUSTOM_DRAFT_ACCESS_GRID_BRANCH_RVA)
        || raw_to_va(CUSTOM_DRAFT_ACCESS_BOT_WINDOW_OFFSET) != CUSTOM_DRAFT_ACCESS_BOT_WINDOW_VA
        || raw_to_va(CUSTOM_DRAFT_ACCESS_BOT_BRANCH_OFFSET) != CUSTOM_DRAFT_ACCESS_BOT_BRANCH_VA
        || CUSTOM_DRAFT_ACCESS_BOT_BRANCH_VA - 0x140000000
            != u64::from(CUSTOM_DRAFT_ACCESS_BOT_BRANCH_RVA)
        || raw_to_va(CUSTOM_DRAFT_ACCESS_BOT_CONTINUATION_OFFSET)
            != CUSTOM_DRAFT_ACCESS_BOT_CONTINUATION_VA
        || CUSTOM_DRAFT_ACCESS_BOT_BRANCH_VA + 2 + 0x0b != CUSTOM_DRAFT_ACCESS_BOT_CONTINUATION_VA
    {
        return Err("custom draft access VA/RVA/raw/branch mapping mismatch".into());
    }

    let mut patched = original.clone();
    patched[CUSTOM_DRAFT_ACCESS_GRID_BRANCH_OFFSET
        ..CUSTOM_DRAFT_ACCESS_GRID_BRANCH_OFFSET + CUSTOM_DRAFT_ACCESS_GRID_BRANCH_NOPS.len()]
        .copy_from_slice(CUSTOM_DRAFT_ACCESS_GRID_BRANCH_NOPS);
    patched[CUSTOM_DRAFT_ACCESS_BOT_BRANCH_OFFSET
        ..CUSTOM_DRAFT_ACCESS_BOT_BRANCH_OFFSET + CUSTOM_DRAFT_ACCESS_BOT_BRANCH_PATCHED.len()]
        .copy_from_slice(CUSTOM_DRAFT_ACCESS_BOT_BRANCH_PATCHED);

    require_region(
        &patched,
        CUSTOM_DRAFT_ACCESS_GRID_WINDOW_OFFSET,
        &grid_window,
        "written custom draft access grid window",
    )?;
    require_region(
        &patched,
        CUSTOM_DRAFT_ACCESS_BOT_WINDOW_OFFSET,
        &bot_window,
        "written custom draft access bot activation window",
    )?;
    require_region(
        &patched,
        CUSTOM_DRAFT_ACCESS_BOT_CONTINUATION_OFFSET,
        CUSTOM_DRAFT_ACCESS_BOT_CONTINUATION,
        "preserved custom draft access bot activation destination",
    )?;
    require_custom_draft_access_preconditions(&patched)?;
    require_region(
        &patched,
        CUSTOM_BOT_DEFAULTS_CAVE_OFFSET,
        &original[CUSTOM_BOT_DEFAULTS_CAVE_OFFSET
            ..CUSTOM_BOT_DEFAULTS_CAVE_OFFSET + CUSTOM_BOT_DEFAULTS_CAVE_LENGTH],
        "preserved custom draft access AddBot defaults cave",
    )?;
    if !custom_draft_access_has_patch(&patched, &grid_window, &bot_window) {
        return Err("custom draft access final patch verification failed".into());
    }
    verify_changes_within(
        &original,
        &patched,
        &[
            (
                CUSTOM_DRAFT_ACCESS_GRID_BRANCH_OFFSET,
                CUSTOM_DRAFT_ACCESS_GRID_BRANCH_NOPS.len(),
            ),
            (
                CUSTOM_DRAFT_ACCESS_BOT_BRANCH_OFFSET,
                CUSTOM_DRAFT_ACCESS_BOT_BRANCH_PATCHED.len(),
            ),
        ],
    )?;
    let differences = original
        .iter()
        .zip(&patched)
        .filter(|(old, new)| old != new)
        .count();
    if differences != CUSTOM_DRAFT_ACCESS_CHANGED_POSITIONS {
        return Err(format!(
            "custom draft access changed {differences} positions; expected {CUSTOM_DRAFT_ACCESS_CHANGED_POSITIONS}"
        ));
    }

    let patched_hash = hex(&sha256(&patched));
    if let Some(parent) = config.output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(&config.output, &patched)
        .map_err(|error| format!("cannot write {}: {error}", config.output.display()))?;
    println!("mode=unlock_custom_draft_heroes");
    println!("original_sha256={original_hash}");
    println!("patched_sha256={patched_hash}");
    println!("grid_window_raw_offset=0x{CUSTOM_DRAFT_ACCESS_GRID_WINDOW_OFFSET:x}");
    println!("grid_window_va=0x{CUSTOM_DRAFT_ACCESS_GRID_WINDOW_VA:x}");
    println!("grid_branch_raw_offset=0x{CUSTOM_DRAFT_ACCESS_GRID_BRANCH_OFFSET:x}");
    println!("grid_branch_va=0x{CUSTOM_DRAFT_ACCESS_GRID_BRANCH_VA:x}");
    println!("grid_branch_rva=0x{CUSTOM_DRAFT_ACCESS_GRID_BRANCH_RVA:x}");
    println!("bot_window_raw_offset=0x{CUSTOM_DRAFT_ACCESS_BOT_WINDOW_OFFSET:x}");
    println!("bot_window_va=0x{CUSTOM_DRAFT_ACCESS_BOT_WINDOW_VA:x}");
    println!("bot_branch_raw_offset=0x{CUSTOM_DRAFT_ACCESS_BOT_BRANCH_OFFSET:x}");
    println!("bot_branch_va=0x{CUSTOM_DRAFT_ACCESS_BOT_BRANCH_VA:x}");
    println!("bot_branch_rva=0x{CUSTOM_DRAFT_ACCESS_BOT_BRANCH_RVA:x}");
    println!("bot_continuation_va=0x{CUSTOM_DRAFT_ACCESS_BOT_CONTINUATION_VA:x}");
    println!("changed_positions={differences}");
    println!("output={}", config.output.display());
    Ok(())
}

fn validate_selective_custom_bot_defaults(config: &Config) -> Result<(), String> {
    if config.unlock_custom_bot_availability
        || config.unlock_skin_emotion_visibility
        || config.unlock_karma
        || config.unlock_skin_ownership
        || config.unlock_collection_heroes
        || config.update_collection_population_probe
        || config.update_collection_runtime_probe
        || config.update_collection_direct_tabs
        || config.update_collection_auto_select
        || config.collection_auto_select
        || config.collection_lifecycle_select
        || config.skip_onboarding
        || config.cdn_url.is_some()
        || config.guest
        || config.direct_login
        || config.local_token
        || config.multi_instance
        || config.auto_start
        || config.install_id
        || config.install_id_hex.is_some()
    {
        return Err(
            "--init-custom-bot-defaults accepts no other patch option; use only --input/--output/--overwrite with the exact custom-bot-availability base"
                .into(),
        );
    }
    Ok(())
}

fn custom_bot_defaults_availability_window() -> [u8; 38] {
    let branch_index =
        CUSTOM_BOT_AVAILABILITY_BRANCH_OFFSET - CUSTOM_BOT_AVAILABILITY_WINDOW_OFFSET;
    let mut window = *CUSTOM_BOT_AVAILABILITY_WINDOW_ORIGINAL;
    window[branch_index..branch_index + CUSTOM_BOT_AVAILABILITY_BRANCH_NOPS.len()]
        .copy_from_slice(CUSTOM_BOT_AVAILABILITY_BRANCH_NOPS);
    window
}

fn custom_bot_defaults_stubs() -> Result<(Vec<u8>, Vec<u8>, Vec<u8>), String> {
    let mut onclick = vec![0u8; 0x56];
    onclick[0..10].copy_from_slice(&[0x81, 0xbb, 0xd0, 0x02, 0x00, 0x00, 0xe8, 0x03, 0x00, 0x00]);
    write_conditional_branch_at(
        &mut onclick,
        0x0a,
        CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_VA + 0x0a,
        0x8f,
        CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_VA + 0x4b,
        "custom bot defaults initialized hero guard",
    )?;
    onclick[0x10..0x17].copy_from_slice(&[0x80, 0xbb, 0xd4, 0x02, 0x00, 0x00, 0x00]);
    write_conditional_branch_at(
        &mut onclick,
        0x17,
        CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_VA + 0x17,
        0x85,
        CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_VA + 0x4b,
        "custom bot defaults initialized position guard",
    )?;
    onclick[0x1d..0x20].copy_from_slice(&[0x48, 0x8b, 0xcb]);
    onclick[0x20..0x27].copy_from_slice(&[0x0f, 0xb6, 0x93, 0x78, 0x02, 0x00, 0x00]);
    onclick[0x27..0x2f].copy_from_slice(&[0x44, 0x0f, 0xb6, 0x83, 0x79, 0x02, 0x00, 0x00]);
    onclick[0x2f..0x36].copy_from_slice(&[0x44, 0x8b, 0x8b, 0xd0, 0x02, 0x00, 0x00]);
    onclick[0x36..0x3d].copy_from_slice(&[0x0f, 0xb6, 0x83, 0xd4, 0x02, 0x00, 0x00]);
    onclick[0x3d..0x41].copy_from_slice(&[0x89, 0x44, 0x24, 0x20]);
    write_branch(
        &mut onclick,
        0x41,
        CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_VA + 0x41,
        0xe8,
        0x1419ad6b0,
        "custom bot defaults SetBot call",
    )?;
    write_branch(
        &mut onclick,
        0x46,
        CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_VA + 0x46,
        0xe9,
        0x14199fc3f,
        "custom bot defaults outer OnClick return",
    )?;
    onclick[0x4b..0x51].copy_from_slice(CUSTOM_BOT_DEFAULTS_ONCLICK_ORIGINAL);
    write_branch(
        &mut onclick,
        0x51,
        CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_VA + 0x51,
        0xe9,
        0x14199fc08,
        "custom bot defaults original OnClick continuation",
    )?;

    let mut random = vec![0u8; 0x17];
    random[0..5].copy_from_slice(&[0x83, 0xfb, 0x01, 0x7e, 0x08]);
    random[0x05..0x0b].copy_from_slice(&[0x48, 0x83, 0x44, 0x24, 0x30, 0x04]);
    random[0x0b..0x0d].copy_from_slice(&[0xff, 0xcb]);
    random[0x0d..0x12].copy_from_slice(CUSTOM_BOT_DEFAULTS_RANDOM_ORIGINAL);
    write_branch(
        &mut random,
        0x12,
        CUSTOM_BOT_DEFAULTS_RANDOM_STUB_VA + 0x12,
        0xe9,
        0x1419ad7d1,
        "custom bot defaults native random continuation",
    )?;

    let mut changed = vec![0u8; 0x1c];
    changed[0..6].copy_from_slice(&[0x8b, 0x44, 0x24, 0x38, 0x39, 0xc3]);
    changed[0x06..0x08].copy_from_slice(&[0x74, 0x08]);
    changed[0x08..0x0e].copy_from_slice(&[0x48, 0x83, 0x6c, 0x24, 0x30, 0x04]);
    changed[0x0e..0x10].copy_from_slice(&[0xff, 0xc3]);
    changed[0x10..0x17].copy_from_slice(CUSTOM_BOT_DEFAULTS_CHANGED_ORIGINAL);
    write_branch(
        &mut changed,
        0x17,
        CUSTOM_BOT_DEFAULTS_CHANGED_STUB_VA + 0x17,
        0xe9,
        0x1419ad819,
        "custom bot defaults changed-flag continuation",
    )?;

    if onclick.len() > 0x60
        || random.len() > 0x60
        || changed.len() > 0x50
        || CUSTOM_BOT_DEFAULTS_CHANGED_STUB_OFFSET + changed.len()
            > CUSTOM_BOT_DEFAULTS_CAVE_OFFSET + CUSTOM_BOT_DEFAULTS_CAVE_LENGTH
    {
        return Err("custom bot defaults stubs exceed the verified .oplog cave".into());
    }
    Ok((onclick, random, changed))
}

fn custom_bot_defaults_has_patch(
    bytes: &[u8],
    onclick: &[u8],
    random: &[u8],
    changed: &[u8],
) -> bool {
    read_u32_at(bytes, CUSTOM_BOT_DEFAULTS_OPLOG_VIRTUAL_SIZE_FIELD)
        .is_ok_and(|value| value as usize == CUSTOM_BOT_DEFAULTS_OPLOG_VIRTUAL_SIZE)
        && region_matches(bytes, CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_OFFSET, onclick)
        && region_matches(bytes, CUSTOM_BOT_DEFAULTS_RANDOM_STUB_OFFSET, random)
        && region_matches(bytes, CUSTOM_BOT_DEFAULTS_CHANGED_STUB_OFFSET, changed)
        && branch_target(
            bytes,
            CUSTOM_BOT_DEFAULTS_ONCLICK_HOOK_OFFSET,
            CUSTOM_BOT_DEFAULTS_ONCLICK_HOOK_VA,
            0xe9,
            "custom bot defaults OnClick hook",
        )
        .ok()
            == Some(CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_VA)
        && branch_target(
            bytes,
            CUSTOM_BOT_DEFAULTS_RANDOM_HOOK_OFFSET,
            CUSTOM_BOT_DEFAULTS_RANDOM_HOOK_VA,
            0xe9,
            "custom bot defaults random hook",
        )
        .ok()
            == Some(CUSTOM_BOT_DEFAULTS_RANDOM_STUB_VA)
        && branch_target(
            bytes,
            CUSTOM_BOT_DEFAULTS_CHANGED_HOOK_OFFSET,
            CUSTOM_BOT_DEFAULTS_CHANGED_HOOK_VA,
            0xe9,
            "custom bot defaults changed hook",
        )
        .ok()
            == Some(CUSTOM_BOT_DEFAULTS_CHANGED_STUB_VA)
}

fn verify_custom_bot_defaults_stub_branches(bytes: &[u8]) -> Result<(), String> {
    for (offset, instruction_va, opcode, target, label) in [
        (
            CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_OFFSET + 0x41,
            CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_VA + 0x41,
            0xe8,
            0x1419ad6b0,
            "custom bot defaults SetBot call",
        ),
        (
            CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_OFFSET + 0x46,
            CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_VA + 0x46,
            0xe9,
            0x14199fc3f,
            "custom bot defaults outer OnClick return",
        ),
        (
            CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_OFFSET + 0x51,
            CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_VA + 0x51,
            0xe9,
            0x14199fc08,
            "custom bot defaults original OnClick continuation",
        ),
        (
            CUSTOM_BOT_DEFAULTS_RANDOM_STUB_OFFSET + 0x12,
            CUSTOM_BOT_DEFAULTS_RANDOM_STUB_VA + 0x12,
            0xe9,
            0x1419ad7d1,
            "custom bot defaults native random continuation",
        ),
        (
            CUSTOM_BOT_DEFAULTS_CHANGED_STUB_OFFSET + 0x17,
            CUSTOM_BOT_DEFAULTS_CHANGED_STUB_VA + 0x17,
            0xe9,
            0x1419ad819,
            "custom bot defaults changed-flag continuation",
        ),
    ] {
        let actual = branch_target(bytes, offset, instruction_va, opcode, label)?;
        if actual != target {
            return Err(format!(
                "{label} target mismatch: 0x{actual:x}; expected 0x{target:x}"
            ));
        }
    }
    for (offset, instruction_va, condition) in [
        (
            CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_OFFSET + 0x0a,
            CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_VA + 0x0a,
            0x8f,
        ),
        (
            CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_OFFSET + 0x17,
            CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_VA + 0x17,
            0x85,
        ),
    ] {
        let target = conditional_branch_target_at(
            bytes,
            offset,
            instruction_va,
            condition,
            "custom bot defaults initialized guard",
        )?;
        if target != CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_VA + 0x4b {
            return Err("custom bot defaults initialized-guard target mismatch".into());
        }
    }
    Ok(())
}

fn run_selective_custom_bot_defaults(config: &Config) -> Result<(), String> {
    let original = fs::read(&config.input)
        .map_err(|error| format!("cannot read {}: {error}", config.input.display()))?;
    let (onclick_stub, random_stub, changed_stub) = custom_bot_defaults_stubs()?;
    if custom_bot_defaults_has_patch(&original, &onclick_stub, &random_stub, &changed_stub) {
        return Err(
            "custom bot defaults are already initialized; refusing idempotent update".into(),
        );
    }
    let original_hash = hex(&sha256(&original));
    if original_hash != CUSTOM_BOT_DEFAULTS_BASE_SHA256 {
        return Err(format!(
            "unexpected custom-bot-defaults input SHA-256: {original_hash}; expected {CUSTOM_BOT_DEFAULTS_BASE_SHA256}"
        ));
    }
    verify_custom_bot_availability_pe(&original)?;
    let availability_window = custom_bot_defaults_availability_window();
    require_region(
        &original,
        CUSTOM_BOT_AVAILABILITY_WINDOW_OFFSET,
        &availability_window,
        "custom bot defaults availability NOP precondition",
    )?;
    for (offset, expected, label) in [
        (
            CUSTOM_BOT_DEFAULTS_ONCLICK_HOOK_OFFSET,
            CUSTOM_BOT_DEFAULTS_ONCLICK_ORIGINAL.as_slice(),
            "custom bot defaults OnClick hook",
        ),
        (
            CUSTOM_BOT_DEFAULTS_RANDOM_HOOK_OFFSET,
            CUSTOM_BOT_DEFAULTS_RANDOM_ORIGINAL.as_slice(),
            "custom bot defaults random hook",
        ),
        (
            CUSTOM_BOT_DEFAULTS_CHANGED_HOOK_OFFSET,
            CUSTOM_BOT_DEFAULTS_CHANGED_ORIGINAL.as_slice(),
            "custom bot defaults changed hook",
        ),
    ] {
        require_region(&original, offset, expected, label)?;
    }
    let runtime_blob = decode_runtime_probe_blob()?;
    require_region(
        &original,
        RUNTIME_PROBE_SECTION_RAW_OFFSET,
        &runtime_blob,
        "custom bot defaults existing .oplog blob",
    )?;
    let cave = original
        .get(
            CUSTOM_BOT_DEFAULTS_CAVE_OFFSET
                ..CUSTOM_BOT_DEFAULTS_CAVE_OFFSET + CUSTOM_BOT_DEFAULTS_CAVE_LENGTH,
        )
        .ok_or_else(|| "custom bot defaults cave is outside the file".to_string())?;
    if cave.iter().any(|byte| *byte != 0) {
        return Err("custom bot defaults .oplog tail is not zero-filled".into());
    }
    if CUSTOM_BOT_DEFAULTS_CAVE_OFFSET
        != RUNTIME_PROBE_SECTION_RAW_OFFSET + RUNTIME_PROBE_SECTION_VIRTUAL_SIZE
        || CUSTOM_BOT_DEFAULTS_CAVE_VA
            != RUNTIME_PROBE_SECTION_VA + RUNTIME_PROBE_SECTION_VIRTUAL_SIZE as u64
        || CUSTOM_BOT_DEFAULTS_CAVE_OFFSET + CUSTOM_BOT_DEFAULTS_CAVE_LENGTH
            != RUNTIME_PROBE_CERTIFICATE_COPY_OFFSET
        || raw_to_va(CUSTOM_BOT_DEFAULTS_ONCLICK_HOOK_OFFSET) != CUSTOM_BOT_DEFAULTS_ONCLICK_HOOK_VA
        || raw_to_va(CUSTOM_BOT_DEFAULTS_RANDOM_HOOK_OFFSET) != CUSTOM_BOT_DEFAULTS_RANDOM_HOOK_VA
        || raw_to_va(CUSTOM_BOT_DEFAULTS_CHANGED_HOOK_OFFSET) != CUSTOM_BOT_DEFAULTS_CHANGED_HOOK_VA
    {
        return Err("custom bot defaults raw/VA/cave mapping mismatch".into());
    }

    let mut patched = original.clone();
    patched[CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_OFFSET
        ..CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_OFFSET + onclick_stub.len()]
        .copy_from_slice(&onclick_stub);
    patched[CUSTOM_BOT_DEFAULTS_RANDOM_STUB_OFFSET
        ..CUSTOM_BOT_DEFAULTS_RANDOM_STUB_OFFSET + random_stub.len()]
        .copy_from_slice(&random_stub);
    patched[CUSTOM_BOT_DEFAULTS_CHANGED_STUB_OFFSET
        ..CUSTOM_BOT_DEFAULTS_CHANGED_STUB_OFFSET + changed_stub.len()]
        .copy_from_slice(&changed_stub);
    write_u32_at(
        &mut patched,
        CUSTOM_BOT_DEFAULTS_OPLOG_VIRTUAL_SIZE_FIELD,
        CUSTOM_BOT_DEFAULTS_OPLOG_VIRTUAL_SIZE as u32,
    )?;
    for (offset, instruction_va, expected, stub_va, label) in [
        (
            CUSTOM_BOT_DEFAULTS_ONCLICK_HOOK_OFFSET,
            CUSTOM_BOT_DEFAULTS_ONCLICK_HOOK_VA,
            CUSTOM_BOT_DEFAULTS_ONCLICK_ORIGINAL.as_slice(),
            CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_VA,
            "custom bot defaults OnClick hook",
        ),
        (
            CUSTOM_BOT_DEFAULTS_RANDOM_HOOK_OFFSET,
            CUSTOM_BOT_DEFAULTS_RANDOM_HOOK_VA,
            CUSTOM_BOT_DEFAULTS_RANDOM_ORIGINAL.as_slice(),
            CUSTOM_BOT_DEFAULTS_RANDOM_STUB_VA,
            "custom bot defaults random hook",
        ),
        (
            CUSTOM_BOT_DEFAULTS_CHANGED_HOOK_OFFSET,
            CUSTOM_BOT_DEFAULTS_CHANGED_HOOK_VA,
            CUSTOM_BOT_DEFAULTS_CHANGED_ORIGINAL.as_slice(),
            CUSTOM_BOT_DEFAULTS_CHANGED_STUB_VA,
            "custom bot defaults changed hook",
        ),
    ] {
        require_region(&patched, offset, expected, label)?;
        let mut replacement = vec![0x90; expected.len()];
        write_branch(&mut replacement, 0, instruction_va, 0xe9, stub_va, label)?;
        patched[offset..offset + expected.len()].copy_from_slice(&replacement);
    }

    require_region(
        &patched,
        CUSTOM_BOT_AVAILABILITY_WINDOW_OFFSET,
        &availability_window,
        "preserved custom bot availability NOPs",
    )?;
    require_region(
        &patched,
        RUNTIME_PROBE_SECTION_RAW_OFFSET,
        &runtime_blob,
        "preserved custom bot defaults .oplog blob",
    )?;
    require_region(
        &patched,
        CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_OFFSET,
        &onclick_stub,
        "written custom bot defaults OnClick stub",
    )?;
    require_region(
        &patched,
        CUSTOM_BOT_DEFAULTS_RANDOM_STUB_OFFSET,
        &random_stub,
        "written custom bot defaults random stub",
    )?;
    require_region(
        &patched,
        CUSTOM_BOT_DEFAULTS_CHANGED_STUB_OFFSET,
        &changed_stub,
        "written custom bot defaults changed stub",
    )?;
    verify_custom_bot_pe(&patched, CUSTOM_BOT_DEFAULTS_OPLOG_VIRTUAL_SIZE)?;
    for (offset, target, label) in [
        (
            CUSTOM_BOT_DEFAULTS_ONCLICK_HOOK_OFFSET,
            CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_VA,
            "custom bot defaults OnClick hook",
        ),
        (
            CUSTOM_BOT_DEFAULTS_RANDOM_HOOK_OFFSET,
            CUSTOM_BOT_DEFAULTS_RANDOM_STUB_VA,
            "custom bot defaults random hook",
        ),
        (
            CUSTOM_BOT_DEFAULTS_CHANGED_HOOK_OFFSET,
            CUSTOM_BOT_DEFAULTS_CHANGED_STUB_VA,
            "custom bot defaults changed hook",
        ),
    ] {
        verify_branch(&patched, offset, 0xe9, target, label)?;
    }
    verify_custom_bot_defaults_stub_branches(&patched)?;
    if !custom_bot_defaults_has_patch(&patched, &onclick_stub, &random_stub, &changed_stub) {
        return Err("custom bot defaults final patch verification failed".into());
    }
    verify_changes_within(
        &original,
        &patched,
        &[
            (
                CUSTOM_BOT_DEFAULTS_ONCLICK_HOOK_OFFSET,
                CUSTOM_BOT_DEFAULTS_ONCLICK_ORIGINAL.len(),
            ),
            (
                CUSTOM_BOT_DEFAULTS_RANDOM_HOOK_OFFSET,
                CUSTOM_BOT_DEFAULTS_RANDOM_ORIGINAL.len(),
            ),
            (
                CUSTOM_BOT_DEFAULTS_CHANGED_HOOK_OFFSET,
                CUSTOM_BOT_DEFAULTS_CHANGED_ORIGINAL.len(),
            ),
            (CUSTOM_BOT_DEFAULTS_OPLOG_VIRTUAL_SIZE_FIELD, 4),
            (CUSTOM_BOT_DEFAULTS_ONCLICK_STUB_OFFSET, onclick_stub.len()),
            (CUSTOM_BOT_DEFAULTS_RANDOM_STUB_OFFSET, random_stub.len()),
            (CUSTOM_BOT_DEFAULTS_CHANGED_STUB_OFFSET, changed_stub.len()),
        ],
    )?;
    let differences = original
        .iter()
        .zip(&patched)
        .filter(|(old, new)| old != new)
        .count();
    let patched_hash = hex(&sha256(&patched));
    if let Some(parent) = config.output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(&config.output, &patched)
        .map_err(|error| format!("cannot write {}: {error}", config.output.display()))?;
    println!("mode=init_custom_bot_defaults");
    println!("original_sha256={original_hash}");
    println!("patched_sha256={patched_hash}");
    println!("onclick_hook_raw_offset=0x{CUSTOM_BOT_DEFAULTS_ONCLICK_HOOK_OFFSET:x}");
    println!("onclick_hook_va=0x{CUSTOM_BOT_DEFAULTS_ONCLICK_HOOK_VA:x}");
    println!("random_hook_raw_offset=0x{CUSTOM_BOT_DEFAULTS_RANDOM_HOOK_OFFSET:x}");
    println!("random_hook_va=0x{CUSTOM_BOT_DEFAULTS_RANDOM_HOOK_VA:x}");
    println!("changed_hook_raw_offset=0x{CUSTOM_BOT_DEFAULTS_CHANGED_HOOK_OFFSET:x}");
    println!("changed_hook_va=0x{CUSTOM_BOT_DEFAULTS_CHANGED_HOOK_VA:x}");
    println!("oplog_cave_raw_offset=0x{CUSTOM_BOT_DEFAULTS_CAVE_OFFSET:x}");
    println!("oplog_cave_va=0x{CUSTOM_BOT_DEFAULTS_CAVE_VA:x}");
    println!("oplog_virtual_size=0x{CUSTOM_BOT_DEFAULTS_OPLOG_VIRTUAL_SIZE:x}");
    println!("changed_positions={differences}");
    println!("output={}", config.output.display());
    Ok(())
}

fn validate_selective_custom_bot_availability(config: &Config) -> Result<(), String> {
    if config.unlock_skin_emotion_visibility
        || config.unlock_karma
        || config.unlock_skin_ownership
        || config.unlock_collection_heroes
        || config.update_collection_population_probe
        || config.update_collection_runtime_probe
        || config.update_collection_direct_tabs
        || config.update_collection_auto_select
        || config.collection_auto_select
        || config.collection_lifecycle_select
        || config.skip_onboarding
        || config.cdn_url.is_some()
        || config.guest
        || config.direct_login
        || config.local_token
        || config.multi_instance
        || config.auto_start
        || config.install_id
        || config.install_id_hex.is_some()
    {
        return Err(
            "--unlock-custom-bot-availability accepts no other patch option; use only --input/--output/--overwrite with the exact content-unlock base"
                .into(),
        );
    }
    Ok(())
}

fn verify_custom_bot_availability_pe(bytes: &[u8]) -> Result<(), String> {
    verify_custom_bot_pe(bytes, RUNTIME_PROBE_SECTION_VIRTUAL_SIZE)
}

fn verify_custom_bot_pe(bytes: &[u8], expected_oplog_virtual_size: usize) -> Result<(), String> {
    if bytes.len() != CUSTOM_BOT_AVAILABILITY_FILE_LENGTH {
        return Err("unexpected custom-bot-availability input file length".into());
    }
    if bytes.get(..2) != Some(b"MZ") {
        return Err("invalid custom-bot-availability DOS signature".into());
    }
    let pe_offset = read_u32_at(bytes, 0x3c)? as usize;
    if read_u32_at(bytes, pe_offset)? != 0x4550 {
        return Err("invalid custom-bot-availability PE signature".into());
    }
    let optional_offset = pe_offset + 24;
    let optional_size = read_u16_at(bytes, pe_offset + 20)? as usize;
    if read_u16_at(bytes, optional_offset)? != 0x20b || optional_size != 240 {
        return Err("custom-bot-availability input is not the expected PE32+ image".into());
    }
    let image_base = u64::from(read_u32_at(bytes, optional_offset + 24)?)
        | (u64::from(read_u32_at(bytes, optional_offset + 28)?) << 32);
    if image_base != 0x140000000
        || read_u32_at(bytes, optional_offset + 32)? != 0x1000
        || read_u32_at(bytes, optional_offset + 36)? != 0x200
        || read_u32_at(bytes, optional_offset + 56)? != RUNTIME_PROBE_SIZE_OF_IMAGE
        || read_u32_at(bytes, optional_offset + 60)? != 0x600
    {
        return Err("unexpected custom-bot-availability PE image layout".into());
    }
    let certificate_offset = read_u32_at(bytes, optional_offset + 144)? as usize;
    let certificate_size = read_u32_at(bytes, optional_offset + 148)? as usize;
    if certificate_offset != RUNTIME_PROBE_CERTIFICATE_COPY_OFFSET
        || certificate_size != DIRECT_TABS_CERTIFICATE_SIZE
        || certificate_offset + certificate_size != bytes.len()
    {
        return Err("unexpected custom-bot-availability certificate layout".into());
    }

    let section_count = read_u16_at(bytes, pe_offset + 6)? as usize;
    if section_count != 10 {
        return Err(format!(
            "unexpected custom-bot-availability section count {section_count}; expected 10"
        ));
    }
    let section_table = optional_offset + optional_size;
    let mut text_layout = None;
    let mut oprev_count = 0usize;
    let mut oplog_count = 0usize;
    for index in 0..section_count {
        let header = section_table + index * 40;
        let name = bytes
            .get(header..header + 8)
            .ok_or_else(|| "custom-bot-availability section name outside file".to_string())?;
        if name == b".text\0\0\0" {
            let layout = (
                read_u32_at(bytes, header + 12)?,
                read_u32_at(bytes, header + 20)?,
                read_u32_at(bytes, header + 8)? as usize,
                read_u32_at(bytes, header + 16)? as usize,
            );
            if header != section_table
                || layout != (0x1000, 0x600, 0x44b65de, 0x44b6600)
                || text_layout.replace(layout).is_some()
            {
                return Err("unexpected custom-bot-availability .text layout".into());
            }
        } else if name == b".oprev\0\0" {
            oprev_count += 1;
            if header != DIRECT_TABS_SECTION_HEADER_OFFSET
                || read_u32_at(bytes, header + 8)? as usize != DIRECT_TABS_SECTION_VIRTUAL_SIZE
                || read_u32_at(bytes, header + 12)? != DIRECT_TABS_SECTION_RVA
                || read_u32_at(bytes, header + 16)? as usize != DIRECT_TABS_SECTION_RAW_SIZE
                || read_u32_at(bytes, header + 20)? as usize != DIRECT_TABS_SECTION_RAW_OFFSET
                || read_u32_at(bytes, header + 36)? != DIRECT_TABS_SECTION_CHARACTERISTICS
            {
                return Err("custom-bot-availability .oprev layout mismatch".into());
            }
        } else if name == b".oplog\0\0" {
            oplog_count += 1;
            if header != RUNTIME_PROBE_SECTION_HEADER_OFFSET
                || read_u32_at(bytes, header + 8)? as usize != expected_oplog_virtual_size
                || read_u32_at(bytes, header + 12)? != RUNTIME_PROBE_SECTION_RVA
                || read_u32_at(bytes, header + 16)? as usize != RUNTIME_PROBE_SECTION_RAW_SIZE
                || read_u32_at(bytes, header + 20)? as usize != RUNTIME_PROBE_SECTION_RAW_OFFSET
                || read_u32_at(bytes, header + 36)? != RUNTIME_PROBE_SECTION_CHARACTERISTICS
            {
                return Err("custom-bot-availability .oplog layout mismatch".into());
            }
        }
    }
    let (text_rva, text_raw, text_virtual_size, text_raw_size) = text_layout
        .filter(|_| oprev_count == 1 && oplog_count == 1)
        .ok_or_else(|| {
            "custom-bot-availability requires one .text, .oprev and .oplog section".to_string()
        })?;
    let raw_for_va = |va: u64| -> Result<usize, String> {
        let rva = va
            .checked_sub(image_base)
            .and_then(|value| u32::try_from(value).ok())
            .ok_or_else(|| "custom-bot-availability VA is outside the image".to_string())?;
        let delta = rva
            .checked_sub(text_rva)
            .ok_or_else(|| "custom-bot-availability VA is outside .text".to_string())?
            as usize;
        if delta >= text_virtual_size || delta >= text_raw_size {
            return Err("custom-bot-availability VA is outside raw-backed .text".into());
        }
        Ok(text_raw as usize + delta)
    };
    if CUSTOM_BOT_AVAILABILITY_BRANCH_VA - image_base
        != u64::from(CUSTOM_BOT_AVAILABILITY_BRANCH_RVA)
        || raw_for_va(CUSTOM_BOT_AVAILABILITY_WINDOW_VA)? != CUSTOM_BOT_AVAILABILITY_WINDOW_OFFSET
        || raw_for_va(
            CUSTOM_BOT_AVAILABILITY_WINDOW_VA
                + (CUSTOM_BOT_AVAILABILITY_WINDOW_ORIGINAL.len() - 1) as u64,
        )? != CUSTOM_BOT_AVAILABILITY_WINDOW_OFFSET
            + CUSTOM_BOT_AVAILABILITY_WINDOW_ORIGINAL.len()
            - 1
        || raw_for_va(CUSTOM_BOT_AVAILABILITY_BRANCH_VA)? != CUSTOM_BOT_AVAILABILITY_BRANCH_OFFSET
    {
        return Err("custom-bot-availability VA/RVA/raw mapping mismatch".into());
    }
    Ok(())
}

fn run_selective_custom_bot_availability(config: &Config) -> Result<(), String> {
    let original = fs::read(&config.input)
        .map_err(|error| format!("cannot read {}: {error}", config.input.display()))?;
    let branch_index =
        CUSTOM_BOT_AVAILABILITY_BRANCH_OFFSET - CUSTOM_BOT_AVAILABILITY_WINDOW_OFFSET;
    let mut patched_window = *CUSTOM_BOT_AVAILABILITY_WINDOW_ORIGINAL;
    patched_window[branch_index..branch_index + CUSTOM_BOT_AVAILABILITY_BRANCH_NOPS.len()]
        .copy_from_slice(CUSTOM_BOT_AVAILABILITY_BRANCH_NOPS);
    if original.get(
        CUSTOM_BOT_AVAILABILITY_WINDOW_OFFSET
            ..CUSTOM_BOT_AVAILABILITY_WINDOW_OFFSET + CUSTOM_BOT_AVAILABILITY_WINDOW_ORIGINAL.len(),
    ) == Some(patched_window.as_slice())
    {
        return Err(
            "custom bot availability is already unlocked; refusing idempotent update".into(),
        );
    }
    require_region(
        &original,
        CUSTOM_BOT_AVAILABILITY_WINDOW_OFFSET,
        CUSTOM_BOT_AVAILABILITY_WINDOW_ORIGINAL,
        "custom bot availability 38-byte filter window",
    )?;
    let original_hash = hex(&sha256(&original));
    if original_hash != CUSTOM_BOT_AVAILABILITY_BASE_SHA256 {
        return Err(format!(
            "unexpected custom-bot-availability input SHA-256: {original_hash}; expected {CUSTOM_BOT_AVAILABILITY_BASE_SHA256}"
        ));
    }
    verify_custom_bot_availability_pe(&original)?;

    let mut patched = original.clone();
    patched[CUSTOM_BOT_AVAILABILITY_BRANCH_OFFSET
        ..CUSTOM_BOT_AVAILABILITY_BRANCH_OFFSET + CUSTOM_BOT_AVAILABILITY_BRANCH_NOPS.len()]
        .copy_from_slice(CUSTOM_BOT_AVAILABILITY_BRANCH_NOPS);
    require_region(
        &patched,
        CUSTOM_BOT_AVAILABILITY_WINDOW_OFFSET,
        &patched_window,
        "written custom bot availability filter window",
    )?;
    verify_custom_bot_availability_pe(&patched)?;
    if original.len() != patched.len() || patched.len() != CUSTOM_BOT_AVAILABILITY_FILE_LENGTH {
        return Err("custom bot availability patch changed the executable length".into());
    }
    let mut differences = 0usize;
    for offset in 0..original.len() {
        if original[offset] != patched[offset] {
            if !(CUSTOM_BOT_AVAILABILITY_BRANCH_OFFSET
                ..CUSTOM_BOT_AVAILABILITY_BRANCH_OFFSET + CUSTOM_BOT_AVAILABILITY_BRANCH_NOPS.len())
                .contains(&offset)
            {
                return Err(format!(
                    "custom bot availability unexplained difference at 0x{offset:x}"
                ));
            }
            differences += 1;
        }
    }
    if differences != CUSTOM_BOT_AVAILABILITY_BRANCH_NOPS.len() {
        return Err("custom bot availability did not change exactly two positions".into());
    }

    let patched_hash = hex(&sha256(&patched));
    if let Some(parent) = config.output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(&config.output, &patched)
        .map_err(|error| format!("cannot write {}: {error}", config.output.display()))?;
    println!("mode=unlock_custom_bot_availability");
    println!("original_sha256={original_hash}");
    println!("patched_sha256={patched_hash}");
    println!("filter_window_raw_offset=0x{CUSTOM_BOT_AVAILABILITY_WINDOW_OFFSET:x}");
    println!("filter_window_va=0x{CUSTOM_BOT_AVAILABILITY_WINDOW_VA:x}");
    println!("custom_bot_branch_raw_offset=0x{CUSTOM_BOT_AVAILABILITY_BRANCH_OFFSET:x}");
    println!("custom_bot_branch_va=0x{CUSTOM_BOT_AVAILABILITY_BRANCH_VA:x}");
    println!("custom_bot_branch_rva=0x{CUSTOM_BOT_AVAILABILITY_BRANCH_RVA:x}");
    println!("changed_positions={differences}");
    println!("output={}", config.output.display());
    Ok(())
}

fn require_content_composition_preconditions(bytes: &[u8]) -> Result<(), String> {
    require_karma_composition_preconditions(bytes)?;
    for (offset, expected, label) in [
        (
            KARMA_PC_LEVEL_OFFSET,
            KARMA_PC_LEVEL_PATCHED,
            "content PC159 Karma precondition",
        ),
        (
            KARMA_DRAFT_LEVEL_OFFSET,
            KARMA_DRAFT_LEVEL_PATCHED,
            "content draft Karma precondition",
        ),
        (
            KARMA_COLLECTION_LEVEL_OFFSET,
            KARMA_COLLECTION_LEVEL_PATCHED,
            "content collection Karma precondition",
        ),
    ] {
        require_region(bytes, offset, expected, label)?;
    }
    Ok(())
}

fn validate_selective_skin_emotion_visibility(config: &Config) -> Result<(), String> {
    if config.unlock_karma
        || config.unlock_skin_ownership
        || config.unlock_collection_heroes
        || config.update_collection_population_probe
        || config.update_collection_runtime_probe
        || config.update_collection_direct_tabs
        || config.update_collection_auto_select
        || config.collection_auto_select
        || config.collection_lifecycle_select
        || config.skip_onboarding
        || config.cdn_url.is_some()
        || config.guest
        || config.direct_login
        || config.local_token
        || config.multi_instance
        || config.auto_start
        || config.install_id
        || config.install_id_hex.is_some()
    {
        return Err(
            "--unlock-skin-emotion-visibility accepts no other patch option; use only --input/--output/--overwrite with the exact Karma base"
                .into(),
        );
    }
    Ok(())
}

fn run_selective_skin_emotion_visibility(config: &Config) -> Result<(), String> {
    let original = fs::read(&config.input)
        .map_err(|error| format!("cannot read {}: {error}", config.input.display()))?;
    if original.get(ASPECTOS_VISIBILITY_OFFSET..ASPECTOS_VISIBILITY_OFFSET + 6)
        == Some(CONTENT_VISIBILITY_NOPS.as_slice())
        && original.get(GESTO_VISIBILITY_OFFSET..GESTO_VISIBILITY_OFFSET + 6)
            == Some(CONTENT_VISIBILITY_NOPS.as_slice())
    {
        return Err(
            "skin/emotion visibility is already unlocked; refusing idempotent update".into(),
        );
    }
    let original_hash = hex(&sha256(&original));
    if original_hash != CONTENT_UNLOCK_BASE_SHA256 {
        return Err(format!(
            "unexpected content-unlock input SHA-256: {original_hash}; expected {CONTENT_UNLOCK_BASE_SHA256}"
        ));
    }
    require_content_composition_preconditions(&original)?;
    require_region(
        &original,
        ASPECTOS_VISIBILITY_CONTEXT_OFFSET,
        ASPECTOS_VISIBILITY_CONTEXT,
        "Aspectos 16-byte visibility context",
    )?;
    require_region(
        &original,
        GESTO_VISIBILITY_CONTEXT_OFFSET,
        GESTO_VISIBILITY_CONTEXT,
        "Gesto 16-byte visibility context",
    )?;
    require_region(
        &original,
        ASPECTOS_VISIBILITY_OFFSET,
        ASPECTOS_VISIBILITY_ORIGINAL,
        "Aspectos disabled rejection JNZ",
    )?;
    require_region(
        &original,
        GESTO_VISIBILITY_OFFSET,
        GESTO_VISIBILITY_ORIGINAL,
        "Gesto disabled rejection JNZ",
    )?;
    if raw_to_va(ASPECTOS_VISIBILITY_OFFSET) != ASPECTOS_VISIBILITY_VA
        || raw_to_va(ASPECTOS_VISIBILITY_OFFSET + 6) != ASPECTOS_VISIBILITY_CONTINUATION_VA
        || raw_to_va(GESTO_VISIBILITY_OFFSET) != GESTO_VISIBILITY_VA
        || raw_to_va(GESTO_VISIBILITY_OFFSET + 6) != GESTO_VISIBILITY_CONTINUATION_VA
    {
        return Err("content visibility raw/VA mapping mismatch".into());
    }

    let mut patched = original.clone();
    patched[ASPECTOS_VISIBILITY_OFFSET..ASPECTOS_VISIBILITY_OFFSET + 6]
        .copy_from_slice(CONTENT_VISIBILITY_NOPS);
    patched[GESTO_VISIBILITY_OFFSET..GESTO_VISIBILITY_OFFSET + 6]
        .copy_from_slice(CONTENT_VISIBILITY_NOPS);
    require_content_composition_preconditions(&patched)?;
    require_region(
        &patched,
        ASPECTOS_VISIBILITY_OFFSET,
        CONTENT_VISIBILITY_NOPS,
        "written Aspectos visibility NOPs",
    )?;
    require_region(
        &patched,
        GESTO_VISIBILITY_OFFSET,
        CONTENT_VISIBILITY_NOPS,
        "written Gesto visibility NOPs",
    )?;
    let mut differences = 0usize;
    for offset in 0..original.len() {
        if original[offset] != patched[offset] {
            let allowed = (ASPECTOS_VISIBILITY_OFFSET..ASPECTOS_VISIBILITY_OFFSET + 6)
                .contains(&offset)
                || (GESTO_VISIBILITY_OFFSET..GESTO_VISIBILITY_OFFSET + 6).contains(&offset);
            if !allowed {
                return Err(format!(
                    "content visibility unexplained difference at 0x{offset:x}"
                ));
            }
            differences += 1;
        }
    }
    if original.len() != patched.len() || differences != 12 {
        return Err("content visibility patch did not change exactly twelve positions".into());
    }

    let patched_hash = hex(&sha256(&patched));
    if let Some(parent) = config.output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(&config.output, &patched)
        .map_err(|error| format!("cannot write {}: {error}", config.output.display()))?;
    println!("mode=unlock_skin_emotion_visibility");
    println!("original_sha256={original_hash}");
    println!("patched_sha256={patched_hash}");
    println!("aspectos_raw_offset=0x{ASPECTOS_VISIBILITY_OFFSET:x}");
    println!("aspectos_continuation_va=0x{ASPECTOS_VISIBILITY_CONTINUATION_VA:x}");
    println!("gesto_raw_offset=0x{GESTO_VISIBILITY_OFFSET:x}");
    println!("gesto_continuation_va=0x{GESTO_VISIBILITY_CONTINUATION_VA:x}");
    println!("changed_positions={differences}");
    println!("output={}", config.output.display());
    Ok(())
}

fn require_karma_composition_preconditions(bytes: &[u8]) -> Result<(), String> {
    require_region(
        bytes,
        HERO_OWNERSHIP_PRECONDITION_OFFSET,
        HERO_OWNERSHIP_PRECONDITION,
        "Karma HasHero ownership precondition",
    )?;
    require_region(
        bytes,
        SKIN_OWNERSHIP_DISABLED_BRANCH_OFFSET,
        SKIN_OWNERSHIP_DISABLED_BRANCH_NOPS,
        "Karma HasSkin ownership precondition",
    )?;
    require_region(
        bytes,
        COLLECTION_UNLOCK_DISABLED_BRANCH_OFFSET,
        COLLECTION_UNLOCK_DISABLED_BRANCH_NOPS,
        "Karma collection population precondition",
    )
}

fn validate_selective_karma(config: &Config) -> Result<(), String> {
    if config.unlock_skin_ownership
        || config.unlock_collection_heroes
        || config.update_collection_population_probe
        || config.update_collection_runtime_probe
        || config.update_collection_direct_tabs
        || config.update_collection_auto_select
        || config.collection_auto_select
        || config.collection_lifecycle_select
        || config.skip_onboarding
        || config.cdn_url.is_some()
        || config.guest
        || config.direct_login
        || config.local_token
        || config.multi_instance
        || config.auto_start
        || config.install_id
        || config.install_id_hex.is_some()
    {
        return Err(
            "--unlock-karma accepts no other patch option; use only --input/--output/--overwrite with the exact skin-ownership base"
                .into(),
        );
    }
    Ok(())
}

fn run_selective_karma(config: &Config) -> Result<(), String> {
    let original = fs::read(&config.input)
        .map_err(|error| format!("cannot read {}: {error}", config.input.display()))?;
    if original.get(KARMA_PC_LEVEL_OFFSET..KARMA_PC_LEVEL_OFFSET + 2)
        == Some(KARMA_PC_LEVEL_PATCHED.as_slice())
        && original.get(KARMA_DRAFT_LEVEL_OFFSET..KARMA_DRAFT_LEVEL_OFFSET + 2)
            == Some(KARMA_DRAFT_LEVEL_PATCHED.as_slice())
        && original.get(KARMA_COLLECTION_LEVEL_OFFSET..KARMA_COLLECTION_LEVEL_OFFSET + 2)
            == Some(KARMA_COLLECTION_LEVEL_PATCHED.as_slice())
    {
        return Err("Karma is already unlocked; refusing idempotent update".into());
    }
    let original_hash = hex(&sha256(&original));
    if original_hash != KARMA_BASE_SHA256 {
        return Err(format!(
            "unexpected Karma input SHA-256: {original_hash}; expected {KARMA_BASE_SHA256}"
        ));
    }
    require_karma_composition_preconditions(&original)?;
    for (offset, expected, label) in [
        (
            KARMA_PC_LEVEL_OFFSET,
            KARMA_PC_LEVEL_ORIGINAL,
            "Karma PC159 level gate",
        ),
        (
            KARMA_DRAFT_LEVEL_OFFSET,
            KARMA_DRAFT_LEVEL_ORIGINAL,
            "Karma draft level gate",
        ),
        (
            KARMA_COLLECTION_LEVEL_OFFSET,
            KARMA_COLLECTION_LEVEL_ORIGINAL,
            "Karma collection level gate",
        ),
    ] {
        require_region(&original, offset, expected, label)?;
    }
    if raw_to_va(KARMA_PC_LEVEL_OFFSET) != KARMA_PC_LEVEL_VA
        || raw_to_va(KARMA_DRAFT_LEVEL_OFFSET) != KARMA_DRAFT_LEVEL_VA
        || raw_to_va(KARMA_COLLECTION_LEVEL_OFFSET) != KARMA_COLLECTION_LEVEL_VA
    {
        return Err("Karma raw/VA mapping mismatch".into());
    }

    let mut patched = original.clone();
    patched[KARMA_PC_LEVEL_OFFSET..KARMA_PC_LEVEL_OFFSET + 2]
        .copy_from_slice(KARMA_PC_LEVEL_PATCHED);
    patched[KARMA_DRAFT_LEVEL_OFFSET..KARMA_DRAFT_LEVEL_OFFSET + 2]
        .copy_from_slice(KARMA_DRAFT_LEVEL_PATCHED);
    patched[KARMA_COLLECTION_LEVEL_OFFSET..KARMA_COLLECTION_LEVEL_OFFSET + 2]
        .copy_from_slice(KARMA_COLLECTION_LEVEL_PATCHED);
    require_karma_composition_preconditions(&patched)?;
    for (offset, expected, label) in [
        (
            KARMA_PC_LEVEL_OFFSET,
            KARMA_PC_LEVEL_PATCHED,
            "written Karma PC159 gate",
        ),
        (
            KARMA_DRAFT_LEVEL_OFFSET,
            KARMA_DRAFT_LEVEL_PATCHED,
            "written Karma draft gate",
        ),
        (
            KARMA_COLLECTION_LEVEL_OFFSET,
            KARMA_COLLECTION_LEVEL_PATCHED,
            "written Karma collection gate",
        ),
    ] {
        require_region(&patched, offset, expected, label)?;
    }
    let mut differences = 0usize;
    for offset in 0..original.len() {
        if original[offset] != patched[offset] {
            let allowed = offset == KARMA_PC_LEVEL_OFFSET
                || offset == KARMA_PC_LEVEL_OFFSET + 1
                || offset == KARMA_DRAFT_LEVEL_OFFSET
                || offset == KARMA_COLLECTION_LEVEL_OFFSET;
            if !allowed {
                return Err(format!("Karma unexplained difference at 0x{offset:x}"));
            }
            differences += 1;
        }
    }
    if original.len() != patched.len() || differences != 4 {
        return Err("Karma patch did not change exactly four positions".into());
    }

    let patched_hash = hex(&sha256(&patched));
    if let Some(parent) = config.output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(&config.output, &patched)
        .map_err(|error| format!("cannot write {}: {error}", config.output.display()))?;
    println!("mode=unlock_karma");
    println!("original_sha256={original_hash}");
    println!("patched_sha256={patched_hash}");
    println!("pc159_level_raw_offset=0x{KARMA_PC_LEVEL_OFFSET:x}");
    println!("draft_level_raw_offset=0x{KARMA_DRAFT_LEVEL_OFFSET:x}");
    println!("collection_level_raw_offset=0x{KARMA_COLLECTION_LEVEL_OFFSET:x}");
    println!("changed_positions={differences}");
    println!("output={}", config.output.display());
    Ok(())
}

fn validate_selective_hero_ownership(config: &Config) -> Result<(), String> {
    if config.unlock_lobby_skin_equip
        || config.probe_lobby_skin_equip
        || config.unlock_custom_draft_skins
        || config.unlock_custom_draft_heroes
        || config.init_custom_bot_defaults
        || config.unlock_custom_bot_availability
        || config.unlock_skin_emotion_visibility
        || config.unlock_karma
        || config.unlock_skin_ownership
        || config.unlock_collection_heroes
        || config.update_collection_population_probe
        || config.update_collection_runtime_probe
        || config.update_collection_direct_tabs
        || config.update_collection_auto_select
        || config.legacy_collection_auto_select
        || config.collection_auto_select
        || config.collection_lifecycle_select
        || config.skip_onboarding
        || config.cdn_url.is_some()
        || config.guest
        || config.direct_login
        || config.local_token
        || config.multi_instance
        || config.auto_start
        || config.install_id
        || config.install_id_hex.is_some()
    {
        return Err(
            "--unlock-hero-ownership accepts no other patch option; use only --input/--output/--overwrite with the exact collection-unlock base"
                .into(),
        );
    }
    Ok(())
}

fn run_selective_hero_ownership(config: &Config) -> Result<(), String> {
    let original = fs::read(&config.input)
        .map_err(|error| format!("cannot read {}: {error}", config.input.display()))?;
    if original.len() != HERO_OWNERSHIP_FILE_LENGTH {
        return Err(format!(
            "unexpected hero-ownership input size: {}; expected {HERO_OWNERSHIP_FILE_LENGTH}",
            original.len()
        ));
    }
    if original.get(HERO_OWNERSHIP_PRECONDITION_OFFSET..HERO_OWNERSHIP_PRECONDITION_OFFSET + 2)
        == Some(HERO_OWNERSHIP_PRECONDITION.as_slice())
    {
        return Err("hero ownership is already unlocked; refusing idempotent update".into());
    }
    let original_hash = hex(&sha256(&original));
    if original_hash != HERO_OWNERSHIP_BASE_SHA256 {
        return Err(format!(
            "unexpected hero-ownership input SHA-256: {original_hash}; expected {HERO_OWNERSHIP_BASE_SHA256}"
        ));
    }
    require_region(
        &original,
        HERO_OWNERSHIP_PRECONDITION_OFFSET,
        HERO_OWNERSHIP_ORIGINAL_CONTEXT,
        "HasHero ownership context",
    )?;
    if raw_to_va(HERO_OWNERSHIP_PRECONDITION_OFFSET) != HERO_OWNERSHIP_PRECONDITION_VA {
        return Err("hero-ownership raw/VA mapping mismatch".into());
    }

    let mut patched = original.clone();
    patched[HERO_OWNERSHIP_PRECONDITION_OFFSET..HERO_OWNERSHIP_PRECONDITION_OFFSET + 2]
        .copy_from_slice(HERO_OWNERSHIP_PRECONDITION);
    let mut differences = 0usize;
    for offset in 0..original.len() {
        if original[offset] != patched[offset] {
            if offset != HERO_OWNERSHIP_PRECONDITION_OFFSET {
                return Err(format!(
                    "hero-ownership unexplained difference at 0x{offset:x}"
                ));
            }
            differences += 1;
        }
    }
    if differences != 1 {
        return Err("hero-ownership did not change exactly one position".into());
    }
    let patched_hash = hex(&sha256(&patched));
    if patched_hash != HERO_OWNERSHIP_PATCHED_SHA256 {
        return Err(format!(
            "unexpected hero-ownership output SHA-256: {patched_hash}; expected {HERO_OWNERSHIP_PATCHED_SHA256}"
        ));
    }
    if let Some(parent) = config.output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(&config.output, &patched)
        .map_err(|error| format!("cannot write {}: {error}", config.output.display()))?;
    println!("mode=unlock_hero_ownership");
    println!("original_sha256={original_hash}");
    println!("patched_sha256={patched_hash}");
    println!("has_hero_raw_offset=0x{HERO_OWNERSHIP_PRECONDITION_OFFSET:x}");
    println!("has_hero_va=0x{HERO_OWNERSHIP_PRECONDITION_VA:x}");
    println!("changed_positions={differences}");
    println!("output={}", config.output.display());
    Ok(())
}

fn validate_selective_skin_ownership(config: &Config) -> Result<(), String> {
    if config.unlock_collection_heroes
        || config.update_collection_population_probe
        || config.update_collection_runtime_probe
        || config.update_collection_direct_tabs
        || config.update_collection_auto_select
        || config.collection_auto_select
        || config.collection_lifecycle_select
        || config.skip_onboarding
        || config.cdn_url.is_some()
        || config.guest
        || config.direct_login
        || config.local_token
        || config.multi_instance
        || config.auto_start
        || config.install_id
        || config.install_id_hex.is_some()
    {
        return Err(
            "--unlock-skin-ownership accepts no other patch option; use only --input/--output/--overwrite with the exact hero-ownership base"
                .into(),
        );
    }
    Ok(())
}

fn run_selective_skin_ownership(config: &Config) -> Result<(), String> {
    let original = fs::read(&config.input)
        .map_err(|error| format!("cannot read {}: {error}", config.input.display()))?;
    let branch_end =
        SKIN_OWNERSHIP_DISABLED_BRANCH_OFFSET + SKIN_OWNERSHIP_DISABLED_BRANCH_NOPS.len();
    if original.get(SKIN_OWNERSHIP_DISABLED_BRANCH_OFFSET..branch_end)
        == Some(SKIN_OWNERSHIP_DISABLED_BRANCH_NOPS.as_slice())
    {
        return Err("skin ownership is already unlocked; refusing idempotent update".into());
    }
    let original_hash = hex(&sha256(&original));
    if original_hash != SKIN_OWNERSHIP_BASE_SHA256 {
        return Err(format!(
            "unexpected skin-ownership input SHA-256: {original_hash}; expected {SKIN_OWNERSHIP_BASE_SHA256}"
        ));
    }
    require_region(
        &original,
        SKIN_OWNERSHIP_DISABLED_BRANCH_OFFSET,
        SKIN_OWNERSHIP_DISABLED_BRANCH_ORIGINAL,
        "HasSkin disabled rejection JNZ",
    )?;
    require_region(
        &original,
        HERO_OWNERSHIP_PRECONDITION_OFFSET,
        HERO_OWNERSHIP_PRECONDITION,
        "HasHero ownership precondition",
    )?;
    if raw_to_va(SKIN_OWNERSHIP_DISABLED_BRANCH_OFFSET) != SKIN_OWNERSHIP_DISABLED_BRANCH_VA
        || raw_to_va(branch_end) != SKIN_OWNERSHIP_CONTINUATION_VA
        || raw_to_va(HERO_OWNERSHIP_PRECONDITION_OFFSET) != HERO_OWNERSHIP_PRECONDITION_VA
    {
        return Err("skin-ownership raw/VA mapping mismatch".into());
    }

    let mut patched = original.clone();
    patched[SKIN_OWNERSHIP_DISABLED_BRANCH_OFFSET..branch_end]
        .copy_from_slice(SKIN_OWNERSHIP_DISABLED_BRANCH_NOPS);
    require_region(
        &patched,
        SKIN_OWNERSHIP_DISABLED_BRANCH_OFFSET,
        SKIN_OWNERSHIP_DISABLED_BRANCH_NOPS,
        "written HasSkin disabled NOPs",
    )?;
    require_region(
        &patched,
        HERO_OWNERSHIP_PRECONDITION_OFFSET,
        HERO_OWNERSHIP_PRECONDITION,
        "preserved HasHero ownership byte",
    )?;
    let mut differences = 0usize;
    for offset in 0..original.len() {
        if original[offset] != patched[offset] {
            if !(SKIN_OWNERSHIP_DISABLED_BRANCH_OFFSET..branch_end).contains(&offset) {
                return Err(format!(
                    "skin-ownership unexplained difference at 0x{offset:x}"
                ));
            }
            differences += 1;
        }
    }
    if original.len() != patched.len() || differences != SKIN_OWNERSHIP_DISABLED_BRANCH_NOPS.len() {
        return Err("skin-ownership did not change exactly two positions".into());
    }

    let patched_hash = hex(&sha256(&patched));
    if let Some(parent) = config.output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(&config.output, &patched)
        .map_err(|error| format!("cannot write {}: {error}", config.output.display()))?;
    println!("mode=unlock_skin_ownership");
    println!("original_sha256={original_hash}");
    println!("patched_sha256={patched_hash}");
    println!("has_skin_branch_raw_offset=0x{SKIN_OWNERSHIP_DISABLED_BRANCH_OFFSET:x}");
    println!("has_skin_branch_va=0x{SKIN_OWNERSHIP_DISABLED_BRANCH_VA:x}");
    println!("has_skin_continuation_va=0x{SKIN_OWNERSHIP_CONTINUATION_VA:x}");
    println!("has_hero_raw_offset=0x{HERO_OWNERSHIP_PRECONDITION_OFFSET:x}");
    println!("has_hero_byte=0x{:02x}", HERO_OWNERSHIP_PRECONDITION[0]);
    println!("changed_positions={differences}");
    println!("output={}", config.output.display());
    Ok(())
}

fn validate_selective_collection_unlock(config: &Config) -> Result<(), String> {
    if config.update_collection_population_probe
        || config.update_collection_runtime_probe
        || config.update_collection_direct_tabs
        || config.update_collection_auto_select
        || config.collection_auto_select
        || config.collection_lifecycle_select
        || config.skip_onboarding
        || config.cdn_url.is_some()
        || config.guest
        || config.direct_login
        || config.local_token
        || config.multi_instance
        || config.auto_start
        || config.install_id
        || config.install_id_hex.is_some()
    {
        return Err(
            "--unlock-collection-heroes accepts no other patch option; use only --input/--output/--overwrite with the exact runtime-probe base"
                .into(),
        );
    }
    Ok(())
}

fn run_selective_collection_unlock(config: &Config) -> Result<(), String> {
    let original = fs::read(&config.input)
        .map_err(|error| format!("cannot read {}: {error}", config.input.display()))?;
    let branch_end =
        COLLECTION_UNLOCK_DISABLED_BRANCH_OFFSET + COLLECTION_UNLOCK_DISABLED_BRANCH_NOPS.len();
    if original.get(COLLECTION_UNLOCK_DISABLED_BRANCH_OFFSET..branch_end)
        == Some(COLLECTION_UNLOCK_DISABLED_BRANCH_NOPS.as_slice())
    {
        return Err("collection heroes are already unlocked; refusing idempotent update".into());
    }
    let original_hash = hex(&sha256(&original));
    if original_hash != COLLECTION_UNLOCK_BASE_SHA256 {
        return Err(format!(
            "unexpected collection-unlock input SHA-256: {original_hash}; expected {COLLECTION_UNLOCK_BASE_SHA256}"
        ));
    }
    require_region(
        &original,
        COLLECTION_UNLOCK_DISABLED_BRANCH_OFFSET,
        COLLECTION_UNLOCK_DISABLED_BRANCH_ORIGINAL,
        "collection disabled rejection JNZ",
    )?;
    if raw_to_va(COLLECTION_UNLOCK_DISABLED_BRANCH_OFFSET) != COLLECTION_UNLOCK_DISABLED_BRANCH_VA
        || raw_to_va(branch_end) != COLLECTION_UNLOCK_CONTINUATION_VA
    {
        return Err("collection-unlock raw/VA mapping mismatch".into());
    }

    let mut patched = original.clone();
    patched[COLLECTION_UNLOCK_DISABLED_BRANCH_OFFSET..branch_end]
        .copy_from_slice(COLLECTION_UNLOCK_DISABLED_BRANCH_NOPS);
    require_region(
        &patched,
        COLLECTION_UNLOCK_DISABLED_BRANCH_OFFSET,
        COLLECTION_UNLOCK_DISABLED_BRANCH_NOPS,
        "written collection disabled NOPs",
    )?;
    let mut differences = 0usize;
    for offset in 0..original.len() {
        if original[offset] != patched[offset] {
            if !(COLLECTION_UNLOCK_DISABLED_BRANCH_OFFSET..branch_end).contains(&offset) {
                return Err(format!(
                    "collection-unlock unexplained difference at 0x{offset:x}"
                ));
            }
            differences += 1;
        }
    }
    if original.len() != patched.len()
        || differences != COLLECTION_UNLOCK_DISABLED_BRANCH_NOPS.len()
    {
        return Err("collection-unlock did not change exactly six positions".into());
    }

    let patched_hash = hex(&sha256(&patched));
    if let Some(parent) = config.output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(&config.output, &patched)
        .map_err(|error| format!("cannot write {}: {error}", config.output.display()))?;
    println!("mode=unlock_collection_heroes");
    println!("policy=local_collection_disabled_filter_only");
    println!("original_sha256={original_hash}");
    println!("patched_sha256={patched_hash}");
    println!("disabled_branch_raw_offset=0x{COLLECTION_UNLOCK_DISABLED_BRANCH_OFFSET:x}");
    println!("disabled_branch_va=0x{COLLECTION_UNLOCK_DISABLED_BRANCH_VA:x}");
    println!("continuation_va=0x{COLLECTION_UNLOCK_CONTINUATION_VA:x}");
    println!("changed_positions={differences}");
    println!("output={}", config.output.display());
    Ok(())
}

fn validate_selective_population_probe(config: &Config) -> Result<(), String> {
    if config.update_collection_runtime_probe
        || config.update_collection_direct_tabs
        || config.update_collection_auto_select
        || config.collection_auto_select
        || config.collection_lifecycle_select
        || config.skip_onboarding
        || config.cdn_url.is_some()
        || config.guest
        || config.direct_login
        || config.local_token
        || config.multi_instance
        || config.auto_start
        || config.install_id
        || config.install_id_hex.is_some()
    {
        return Err(
            "--update-collection-population-probe accepts no other patch option; use only --input/--output/--overwrite with the exact runtime-probe base"
                .into(),
        );
    }
    Ok(())
}

fn decode_population_probe_blob() -> Result<Vec<u8>, String> {
    let text = POPULATION_PROBE_BLOB_HEX.trim();
    if text.len() % 2 != 0 || !text.is_ascii() {
        return Err("population probe blob is not even-length ASCII hex".into());
    }
    let mut bytes = Vec::with_capacity(text.len() / 2);
    for index in 0..text.len() / 2 {
        let digit = |value: u8| -> Result<u8, String> {
            match value {
                b'0'..=b'9' => Ok(value - b'0'),
                b'a'..=b'f' => Ok(value - b'a' + 10),
                b'A'..=b'F' => Ok(value - b'A' + 10),
                _ => Err("population probe blob contains non-hex digits".into()),
            }
        };
        bytes.push(
            (digit(text.as_bytes()[index * 2])? << 4) | digit(text.as_bytes()[index * 2 + 1])?,
        );
    }
    if bytes.len() != POPULATION_PROBE_SECTION_VIRTUAL_SIZE
        || hex(&sha256(&bytes)) != POPULATION_PROBE_BLOB_SHA256
    {
        return Err("population probe blob length/hash mismatch".into());
    }
    Ok(bytes)
}

fn has_population_probe_section(bytes: &[u8]) -> bool {
    let Ok(pe) = read_u32_at(bytes, 0x3c) else {
        return false;
    };
    let pe = pe as usize;
    let Ok(count) = read_u16_at(bytes, pe + 6) else {
        return false;
    };
    let Ok(optional_size) = read_u16_at(bytes, pe + 20) else {
        return false;
    };
    let table = pe + 24 + optional_size as usize;
    for index in 0..count as usize {
        let header = table + index * 40;
        if bytes.get(header..header + 8) == Some(b".oplist\0") {
            return true;
        }
    }
    false
}

fn inspect_population_probe_pe(bytes: &[u8]) -> Result<DirectTabsPeLayout, String> {
    if bytes.len() != RUNTIME_PROBE_FINAL_FILE_LENGTH {
        return Err("unexpected population-probe input file length".into());
    }
    let pe_offset = read_u32_at(bytes, 0x3c)? as usize;
    if read_u32_at(bytes, pe_offset)? != 0x4550 {
        return Err("invalid population-probe PE signature".into());
    }
    let optional_offset = pe_offset + 24;
    let optional_size = read_u16_at(bytes, pe_offset + 20)? as usize;
    if read_u16_at(bytes, optional_offset)? != 0x20b || optional_size != 240 {
        return Err("population-probe input is not the expected PE32+ image".into());
    }
    let section_count = read_u16_at(bytes, pe_offset + 6)? as usize;
    if section_count != 10 {
        return Err(format!(
            "unexpected population-probe section count {section_count}; expected 10"
        ));
    }
    let section_table = optional_offset + optional_size;
    let section_table_end = section_table + section_count * 40;
    if section_table_end != POPULATION_PROBE_SECTION_HEADER_OFFSET {
        return Err("unexpected population-probe section table layout".into());
    }
    let section_alignment = read_u32_at(bytes, optional_offset + 32)? as usize;
    let file_alignment = read_u32_at(bytes, optional_offset + 36)? as usize;
    if section_alignment != 0x1000
        || file_alignment != 0x200
        || read_u32_at(bytes, optional_offset + 60)? != 0x600
    {
        return Err("unexpected population-probe PE alignment/headers".into());
    }
    let checksum_offset = optional_offset + 64;
    let security_offset_field = optional_offset + 144;
    let security_size_field = optional_offset + 148;
    let certificate_offset = read_u32_at(bytes, security_offset_field)? as usize;
    let certificate_size = read_u32_at(bytes, security_size_field)? as usize;
    if certificate_offset != RUNTIME_PROBE_CERTIFICATE_COPY_OFFSET
        || certificate_size != DIRECT_TABS_CERTIFICATE_SIZE
        || certificate_offset + certificate_size != bytes.len()
        || read_u32_at(bytes, certificate_offset)? as usize != certificate_size
    {
        return Err("unexpected runtime-probe certificate layout".into());
    }
    let mut sections = Vec::new();
    let mut first_raw = usize::MAX;
    let mut last_raw_end = 0usize;
    let mut oplog_count = 0usize;
    for index in 0..section_count {
        let header_offset = section_table + index * 40;
        let name = bytes
            .get(header_offset..header_offset + 8)
            .ok_or_else(|| "population-probe section name outside file".to_string())?;
        if name == b".oplist\0" {
            return Err("population probe .oplist section is already present".into());
        }
        if name == b".oplog\0\0" {
            oplog_count += 1;
            if header_offset != RUNTIME_PROBE_SECTION_HEADER_OFFSET
                || read_u32_at(bytes, header_offset + 8)? as usize
                    != RUNTIME_PROBE_SECTION_VIRTUAL_SIZE
                || read_u32_at(bytes, header_offset + 12)? != RUNTIME_PROBE_SECTION_RVA
                || read_u32_at(bytes, header_offset + 16)? as usize
                    != RUNTIME_PROBE_SECTION_RAW_SIZE
                || read_u32_at(bytes, header_offset + 20)? as usize
                    != RUNTIME_PROBE_SECTION_RAW_OFFSET
                || read_u32_at(bytes, header_offset + 36)? != RUNTIME_PROBE_SECTION_CHARACTERISTICS
            {
                return Err(".oplog layout differs from the runtime-probe base".into());
            }
        }
        let section = DirectTabsSection {
            header_offset,
            virtual_address: read_u32_at(bytes, header_offset + 12)?,
            virtual_size: read_u32_at(bytes, header_offset + 8)?,
            raw_offset: read_u32_at(bytes, header_offset + 20)?,
            raw_size: read_u32_at(bytes, header_offset + 16)?,
        };
        first_raw = first_raw.min(section.raw_offset as usize);
        last_raw_end = last_raw_end.max(section.raw_offset as usize + section.raw_size as usize);
        sections.push(section);
    }
    if oplog_count != 1
        || first_raw != 0x600
        || last_raw_end != certificate_offset
        || bytes[section_table_end..section_table_end + 40]
            .iter()
            .any(|byte| *byte != 0)
        || first_raw - (section_table_end + 40) != 320
        || read_u32_at(bytes, optional_offset + 56)? != RUNTIME_PROBE_SIZE_OF_IMAGE
    {
        return Err("population-probe section/certificate preconditions failed".into());
    }
    Ok(DirectTabsPeLayout {
        pe_offset,
        optional_offset,
        section_table_end,
        checksum_offset,
        security_offset_field,
        security_size_field,
        certificate_offset,
        certificate_size,
        section_alignment,
        file_alignment,
        sections,
    })
}

fn apply_population_probe_hook(executable: &mut [u8]) -> Result<(), String> {
    require_region(
        executable,
        COLLECTION_LIFECYCLE_HOOK_OFFSET,
        &[0xe8, 0xbb, 0x2d, 0xf5, 0x04],
        "population probe lifecycle hook",
    )?;
    write_branch(
        executable,
        COLLECTION_LIFECYCLE_HOOK_OFFSET,
        raw_to_va(COLLECTION_LIFECYCLE_HOOK_OFFSET),
        0xe8,
        POPULATION_PROBE_SECTION_VA,
        "population probe lifecycle hook",
    )?;
    verify_branch(
        executable,
        COLLECTION_LIFECYCLE_HOOK_OFFSET,
        0xe8,
        POPULATION_PROBE_SECTION_VA,
        "population probe lifecycle hook",
    )
}

fn build_population_probe_image(
    before: &[u8],
    patched: &[u8],
    blob: &[u8],
    layout: &DirectTabsPeLayout,
) -> Result<Vec<u8>, String> {
    if before.len() != patched.len() || blob.len() != POPULATION_PROBE_SECTION_VIRTUAL_SIZE {
        return Err("invalid population-probe construction input".into());
    }
    let mut output = Vec::with_capacity(POPULATION_PROBE_FINAL_FILE_LENGTH);
    output.extend_from_slice(&patched[..POPULATION_PROBE_SECTION_RAW_OFFSET]);
    output.extend_from_slice(blob);
    output.resize(POPULATION_PROBE_CERTIFICATE_COPY_OFFSET, 0);
    output.extend_from_slice(
        &before[layout.certificate_offset..layout.certificate_offset + layout.certificate_size],
    );
    if output.len() != POPULATION_PROBE_FINAL_FILE_LENGTH {
        return Err("unexpected population-probe output length".into());
    }
    write_u16_at(&mut output, layout.pe_offset + 6, 11)?;
    let size_of_code = read_u32_at(before, layout.optional_offset + 4)?;
    write_u32_at(
        &mut output,
        layout.optional_offset + 4,
        size_of_code + POPULATION_PROBE_SECTION_RAW_SIZE as u32,
    )?;
    write_u32_at(
        &mut output,
        layout.optional_offset + 56,
        POPULATION_PROBE_SIZE_OF_IMAGE,
    )?;
    write_u32_at(
        &mut output,
        layout.security_offset_field,
        POPULATION_PROBE_CERTIFICATE_COPY_OFFSET as u32,
    )?;
    write_u32_at(
        &mut output,
        layout.security_size_field,
        layout.certificate_size as u32,
    )?;
    let header = layout.section_table_end;
    output[header..header + 40].fill(0);
    output[header..header + 8].copy_from_slice(b".oplist\0");
    write_u32_at(&mut output, header + 8, blob.len() as u32)?;
    write_u32_at(&mut output, header + 12, POPULATION_PROBE_SECTION_RVA)?;
    write_u32_at(
        &mut output,
        header + 16,
        POPULATION_PROBE_SECTION_RAW_SIZE as u32,
    )?;
    write_u32_at(
        &mut output,
        header + 20,
        POPULATION_PROBE_SECTION_RAW_OFFSET as u32,
    )?;
    write_u32_at(
        &mut output,
        header + 36,
        POPULATION_PROBE_SECTION_CHARACTERISTICS,
    )?;
    write_u32_at(&mut output, layout.checksum_offset, 0)?;
    let checksum = pe_checksum(&output, layout.checksum_offset);
    write_u32_at(&mut output, layout.checksum_offset, checksum)?;
    Ok(output)
}

fn verify_population_probe_output(
    before: &[u8],
    output: &[u8],
    blob: &[u8],
    layout: &DirectTabsPeLayout,
) -> Result<(), String> {
    if output.len() != POPULATION_PROBE_FINAL_FILE_LENGTH
        || read_u16_at(output, layout.pe_offset + 6)? != 11
        || read_u32_at(output, layout.optional_offset + 4)?
            != read_u32_at(before, layout.optional_offset + 4)?
                + POPULATION_PROBE_SECTION_RAW_SIZE as u32
        || read_u32_at(output, layout.optional_offset + 56)? != POPULATION_PROBE_SIZE_OF_IMAGE
        || read_u32_at(output, layout.security_offset_field)? as usize
            != POPULATION_PROBE_CERTIFICATE_COPY_OFFSET
        || read_u32_at(output, layout.security_size_field)? as usize != layout.certificate_size
        || read_u32_at(output, layout.checksum_offset)?
            != pe_checksum(output, layout.checksum_offset)
    {
        return Err("population-probe PE header/checksum verification failed".into());
    }
    for section in &layout.sections {
        if output[section.header_offset..section.header_offset + 40]
            != before[section.header_offset..section.header_offset + 40]
        {
            return Err("population probe moved or resized an existing section".into());
        }
    }
    let header = layout.section_table_end;
    if &output[header..header + 8] != b".oplist\0"
        || read_u32_at(output, header + 8)? as usize != blob.len()
        || read_u32_at(output, header + 12)? != POPULATION_PROBE_SECTION_RVA
        || read_u32_at(output, header + 16)? as usize != POPULATION_PROBE_SECTION_RAW_SIZE
        || read_u32_at(output, header + 20)? as usize != POPULATION_PROBE_SECTION_RAW_OFFSET
        || read_u32_at(output, header + 36)? != POPULATION_PROBE_SECTION_CHARACTERISTICS
        || POPULATION_PROBE_SIZE_OF_IMAGE as usize
            != align_up_usize(
                POPULATION_PROBE_SECTION_RVA as usize + blob.len(),
                layout.section_alignment,
            )?
    {
        return Err(".oplist header/alignment mismatch".into());
    }
    require_region(
        output,
        POPULATION_PROBE_SECTION_RAW_OFFSET,
        blob,
        "written .oplist blob",
    )?;
    if output
        [POPULATION_PROBE_SECTION_RAW_OFFSET + blob.len()..POPULATION_PROBE_CERTIFICATE_COPY_OFFSET]
        .iter()
        .any(|byte| *byte != 0)
        || output[POPULATION_PROBE_CERTIFICATE_COPY_OFFSET..]
            != before
                [layout.certificate_offset..layout.certificate_offset + layout.certificate_size]
        || POPULATION_PROBE_CERTIFICATE_COPY_OFFSET + layout.certificate_size != output.len()
        || output[DIRECT_TABS_SECTION_RAW_OFFSET..RUNTIME_PROBE_CERTIFICATE_COPY_OFFSET]
            != before[DIRECT_TABS_SECTION_RAW_OFFSET..RUNTIME_PROBE_CERTIFICATE_COPY_OFFSET]
    {
        return Err(
            "population-probe padding/.oprev/.oplog/certificate preservation failed".into(),
        );
    }
    for (offset, length) in [
        (
            COLLECTION_AUTO_SELECT_STUB_OFFSET,
            COLLECTION_AUTO_SELECT_STUB.len(),
        ),
        (
            COLLECTION_LIFECYCLE_STUB_OFFSET,
            COLLECTION_LIFECYCLE_STUB.len(),
        ),
        (
            ONBOARDING_SKIP_RELOCATED_STUB_OFFSET,
            ONBOARDING_SKIP_STUB.len(),
        ),
        (
            DIRECT_ASPECTOS_OPEN_STUB_OFFSET,
            DIRECT_ASPECTOS_OPEN_STUB.len(),
        ),
        (
            DIRECT_ASPECTOS_RECEIVER_STUB_OFFSET,
            DIRECT_ASPECTOS_RECEIVER_STUB.len(),
        ),
        (DIRECT_GESTO_OPEN_STUB_OFFSET, DIRECT_GESTO_OPEN_STUB.len()),
        (
            DIRECT_GESTO_RECEIVER_STUB_OFFSET,
            DIRECT_GESTO_RECEIVER_STUB.len(),
        ),
    ] {
        if output[offset..offset + length] != before[offset..offset + length] {
            return Err("population probe changed an existing stub".into());
        }
    }
    verify_vista_direct_stub_at(
        output,
        DIRECT_TABS_SECTION_RAW_OFFSET,
        DIRECT_TABS_SECTION_VA,
    )?;
    verify_branch(
        output,
        COLLECTION_LIFECYCLE_HOOK_OFFSET,
        0xe8,
        POPULATION_PROBE_SECTION_VA,
        "written population lifecycle hook",
    )?;
    let allowed = [
        (layout.pe_offset + 6, 2),
        (layout.optional_offset + 4, 4),
        (layout.optional_offset + 56, 4),
        (layout.checksum_offset, 4),
        (layout.security_offset_field, 4),
        (layout.section_table_end, 40),
        (COLLECTION_LIFECYCLE_HOOK_OFFSET, 5),
    ];
    for offset in 0..POPULATION_PROBE_SECTION_RAW_OFFSET {
        if before[offset] != output[offset]
            && !allowed
                .iter()
                .any(|&(start, length)| offset >= start && offset < start + length)
        {
            return Err(format!(
                "population-probe unexplained existing-file difference at 0x{offset:x}"
            ));
        }
    }
    Ok(())
}

fn run_selective_population_probe(config: &Config) -> Result<(), String> {
    let mut executable = fs::read(&config.input)
        .map_err(|error| format!("cannot read {}: {error}", config.input.display()))?;
    if has_population_probe_section(&executable) {
        return Err(
            "collection population probe is already applied; refusing idempotent update".into(),
        );
    }
    let original_hash = hex(&sha256(&executable));
    if original_hash != POPULATION_PROBE_BASE_SHA256 {
        return Err(format!(
            "unexpected population-probe input SHA-256: {original_hash}; expected {POPULATION_PROBE_BASE_SHA256}"
        ));
    }
    let before = executable.clone();
    let layout = inspect_population_probe_pe(&before)?;
    let blob = decode_population_probe_blob()?;
    apply_population_probe_hook(&mut executable)?;
    let output = build_population_probe_image(&before, &executable, &blob, &layout)?;
    verify_population_probe_output(&before, &output, &blob, &layout)?;
    let patched_hash = hex(&sha256(&output));
    if let Some(parent) = config.output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(&config.output, &output)
        .map_err(|error| format!("cannot write {}: {error}", config.output.display()))?;
    println!("mode=selective_collection_population_probe");
    println!("original_sha256={original_hash}");
    println!("patched_sha256={patched_hash}");
    println!("oplist_raw_offset=0x{POPULATION_PROBE_SECTION_RAW_OFFSET:x}");
    println!("oplist_rva=0x{POPULATION_PROBE_SECTION_RVA:x}");
    println!("oplist_va=0x{POPULATION_PROBE_SECTION_VA:x}");
    println!("oplist_raw_size=0x{POPULATION_PROBE_SECTION_RAW_SIZE:x}");
    println!("oplist_certificate_copy_offset=0x{POPULATION_PROBE_CERTIFICATE_COPY_OFFSET:x}");
    println!("output={}", config.output.display());
    Ok(())
}

fn apply_onboarding_skip_patch(executable: &mut [u8]) -> Result<(usize, usize), String> {
    apply_onboarding_skip_patch_at(
        executable,
        ONBOARDING_SKIP_DEFAULT_STUB_OFFSET,
        ONBOARDING_SKIP_DEFAULT_HOOK_REPLACEMENT,
        ONBOARDING_SKIP_STUB,
    )?;
    verify_onboarding_skip_patch(executable, ONBOARDING_SKIP_DEFAULT_STUB_OFFSET)?;
    Ok((
        ONBOARDING_SKIP_HOOK_OFFSET,
        ONBOARDING_SKIP_DEFAULT_STUB_OFFSET,
    ))
}

fn apply_relocated_onboarding_skip_patch(executable: &mut [u8]) -> Result<(usize, usize), String> {
    let (hook_replacement, stub) = relocated_onboarding_skip_bytes()?;
    apply_onboarding_skip_patch_at(
        executable,
        ONBOARDING_SKIP_RELOCATED_STUB_OFFSET,
        &hook_replacement,
        &stub,
    )?;
    verify_onboarding_skip_patch(executable, ONBOARDING_SKIP_RELOCATED_STUB_OFFSET)?;
    Ok((
        ONBOARDING_SKIP_HOOK_OFFSET,
        ONBOARDING_SKIP_RELOCATED_STUB_OFFSET,
    ))
}

fn apply_onboarding_skip_patch_at(
    executable: &mut [u8],
    stub_offset: usize,
    hook_replacement: &[u8; 5],
    stub: &[u8],
) -> Result<(), String> {
    require_region(
        executable,
        ONBOARDING_SKIP_HOOK_OFFSET,
        ONBOARDING_SKIP_HOOK_ORIGINAL,
        "onboarding skip hook",
    )?;
    let cave = executable
        .get(stub_offset..stub_offset + stub.len())
        .ok_or_else(|| "onboarding skip stub is outside the file".to_string())?;
    if cave.iter().any(|byte| *byte != 0xcc) {
        return Err("onboarding skip code cave is not filled with INT3 padding".into());
    }
    executable[ONBOARDING_SKIP_HOOK_OFFSET..ONBOARDING_SKIP_HOOK_OFFSET + 5]
        .copy_from_slice(hook_replacement);
    executable[stub_offset..stub_offset + stub.len()].copy_from_slice(stub);
    require_region(
        executable,
        ONBOARDING_SKIP_HOOK_OFFSET,
        hook_replacement,
        "written onboarding skip hook",
    )?;
    require_region(
        executable,
        stub_offset,
        stub,
        "written onboarding skip stub",
    )?;
    Ok(())
}

fn relocated_onboarding_skip_bytes() -> Result<([u8; 5], Vec<u8>), String> {
    const CALL_OFFSET: usize = 0x1e;
    const RETURN_JUMP_OFFSET: usize = 0x4c;
    let old_stub_va = raw_to_va(ONBOARDING_SKIP_DEFAULT_STUB_OFFSET);
    let new_stub_va = raw_to_va(ONBOARDING_SKIP_RELOCATED_STUB_OFFSET);
    let hook_va = raw_to_va(ONBOARDING_SKIP_HOOK_OFFSET);
    let continuation = hook_va + 5;
    let call_target = branch_target(
        ONBOARDING_SKIP_STUB,
        CALL_OFFSET,
        old_stub_va + CALL_OFFSET as u64,
        0xe8,
        "onboarding skip original call",
    )?;
    let old_continuation = branch_target(
        ONBOARDING_SKIP_STUB,
        RETURN_JUMP_OFFSET,
        old_stub_va + RETURN_JUMP_OFFSET as u64,
        0xe9,
        "onboarding skip original return jump",
    )?;
    if old_continuation != continuation {
        return Err("onboarding skip template returns to an unexpected address".into());
    }

    let mut stub = ONBOARDING_SKIP_STUB.to_vec();
    write_branch(
        &mut stub,
        CALL_OFFSET,
        new_stub_va + CALL_OFFSET as u64,
        0xe8,
        call_target,
        "relocated onboarding skip call",
    )?;
    write_branch(
        &mut stub,
        RETURN_JUMP_OFFSET,
        new_stub_va + RETURN_JUMP_OFFSET as u64,
        0xe9,
        continuation,
        "relocated onboarding skip return jump",
    )?;
    let mut hook_replacement = [0u8; 5];
    write_branch(
        &mut hook_replacement,
        0,
        hook_va,
        0xe9,
        new_stub_va,
        "relocated onboarding skip hook",
    )?;
    Ok((hook_replacement, stub))
}

fn verify_onboarding_skip_patch(executable: &[u8], stub_offset: usize) -> Result<(), String> {
    const CALL_OFFSET: usize = 0x1e;
    const RETURN_JUMP_OFFSET: usize = 0x4c;
    let old_stub_va = raw_to_va(ONBOARDING_SKIP_DEFAULT_STUB_OFFSET);
    let stub_va = raw_to_va(stub_offset);
    let expected_call = branch_target(
        ONBOARDING_SKIP_STUB,
        CALL_OFFSET,
        old_stub_va + CALL_OFFSET as u64,
        0xe8,
        "onboarding skip template call",
    )?;
    let actual_hook = branch_target(
        executable,
        ONBOARDING_SKIP_HOOK_OFFSET,
        raw_to_va(ONBOARDING_SKIP_HOOK_OFFSET),
        0xe9,
        "written onboarding skip hook",
    )?;
    let actual_call = branch_target(
        executable,
        stub_offset + CALL_OFFSET,
        stub_va + CALL_OFFSET as u64,
        0xe8,
        "written onboarding skip call",
    )?;
    let actual_continuation = branch_target(
        executable,
        stub_offset + RETURN_JUMP_OFFSET,
        stub_va + RETURN_JUMP_OFFSET as u64,
        0xe9,
        "written onboarding skip return jump",
    )?;
    if actual_hook != stub_va
        || actual_call != expected_call
        || actual_continuation != raw_to_va(ONBOARDING_SKIP_HOOK_OFFSET) + 5
    {
        return Err("onboarding skip relative target verification failed".into());
    }
    Ok(())
}

fn apply_collection_lifecycle_select_patch(
    executable: &mut [u8],
) -> Result<(usize, usize), String> {
    if collection_lifecycle_has_patch(executable) {
        return Err("collection lifecycle select fix is already applied".into());
    }
    require_region(
        executable,
        COLLECTION_LIFECYCLE_HOOK_OFFSET,
        COLLECTION_LIFECYCLE_HOOK_ORIGINAL,
        "collection lifecycle select hook",
    )?;
    let cave = executable
        .get(
            COLLECTION_LIFECYCLE_STUB_OFFSET
                ..COLLECTION_LIFECYCLE_STUB_OFFSET + COLLECTION_LIFECYCLE_CAVE_LENGTH,
        )
        .ok_or_else(|| "collection lifecycle select cave is outside the file".to_string())?;
    if cave.iter().any(|byte| *byte != 0xcc) {
        return Err("collection lifecycle select cave is not 248 bytes of INT3 padding".into());
    }
    executable[COLLECTION_LIFECYCLE_HOOK_OFFSET..COLLECTION_LIFECYCLE_HOOK_OFFSET + 5]
        .copy_from_slice(COLLECTION_LIFECYCLE_HOOK_REPLACEMENT);
    executable[COLLECTION_LIFECYCLE_STUB_OFFSET
        ..COLLECTION_LIFECYCLE_STUB_OFFSET + COLLECTION_LIFECYCLE_STUB.len()]
        .copy_from_slice(COLLECTION_LIFECYCLE_STUB);
    verify_collection_lifecycle_select_patch(executable)?;
    Ok((
        COLLECTION_LIFECYCLE_HOOK_OFFSET,
        COLLECTION_LIFECYCLE_STUB_OFFSET,
    ))
}

fn collection_lifecycle_has_patch(executable: &[u8]) -> bool {
    region_matches(
        executable,
        COLLECTION_LIFECYCLE_HOOK_OFFSET,
        COLLECTION_LIFECYCLE_HOOK_REPLACEMENT,
    ) && region_matches(
        executable,
        COLLECTION_LIFECYCLE_STUB_OFFSET,
        COLLECTION_LIFECYCLE_STUB,
    )
}

fn verify_collection_lifecycle_select_patch(executable: &[u8]) -> Result<(), String> {
    require_region(
        executable,
        COLLECTION_LIFECYCLE_HOOK_OFFSET,
        COLLECTION_LIFECYCLE_HOOK_REPLACEMENT,
        "written collection lifecycle select hook",
    )?;
    require_region(
        executable,
        COLLECTION_LIFECYCLE_STUB_OFFSET,
        COLLECTION_LIFECYCLE_STUB,
        "written collection lifecycle select stub",
    )?;
    if raw_to_va(COLLECTION_LIFECYCLE_HOOK_OFFSET) + 5 != COLLECTION_LIFECYCLE_CONTINUATION_VA {
        return Err("collection lifecycle select continuation constant mismatch".into());
    }
    verify_branch(
        executable,
        COLLECTION_LIFECYCLE_HOOK_OFFSET,
        0xe8,
        raw_to_va(COLLECTION_LIFECYCLE_STUB_OFFSET),
        "collection lifecycle select hook",
    )?;
    for (offset, target) in [
        (0x04, 0x1443f1b00),
        (0x15, 0x1414df2a0),
        (0x35, 0x1414ddc50),
        (0x66, 0x14194ef00),
        (0x81, 0x141500c20),
        (0x90, 0x141501e00),
        (0x98, 0x1414e1050),
        (0xb2, 0x1414d3b90),
    ] {
        verify_branch(
            executable,
            COLLECTION_LIFECYCLE_STUB_OFFSET + offset,
            0xe8,
            target,
            "collection lifecycle select stub call",
        )?;
    }
    let epilogue = COLLECTION_LIFECYCLE_STUB_OFFSET + 0xb7;
    for (offset, condition) in [
        (0x0c, 0x84),
        (0x1e, 0x85),
        (0x2c, 0x85),
        (0x3d, 0x84),
        (0x4d, 0x85),
        (0x58, 0x85),
        (0x71, 0x84),
        (0xa0, 0x84),
    ] {
        verify_conditional_branch(
            executable,
            COLLECTION_LIFECYCLE_STUB_OFFSET + offset,
            condition,
            raw_to_va(epilogue),
            "collection lifecycle select conditional branch",
        )?;
    }
    require_region(
        executable,
        epilogue,
        &[0x48, 0x83, 0xc4, 0x38, 0xc3],
        "collection lifecycle select epilogue",
    )?;
    let cave_tail = executable
        .get(
            COLLECTION_LIFECYCLE_STUB_OFFSET + COLLECTION_LIFECYCLE_STUB.len()
                ..COLLECTION_LIFECYCLE_STUB_OFFSET + COLLECTION_LIFECYCLE_CAVE_LENGTH,
        )
        .ok_or_else(|| "collection lifecycle select cave tail is outside the file".to_string())?;
    if cave_tail.iter().any(|byte| *byte != 0xcc) {
        return Err("collection lifecycle select cave tail was modified".into());
    }
    Ok(())
}

fn verify_conditional_branch(
    executable: &[u8],
    offset: usize,
    condition: u8,
    expected_target: u64,
    label: &str,
) -> Result<(), String> {
    let instruction = executable
        .get(offset..offset.saturating_add(6))
        .ok_or_else(|| format!("{label} is outside the file"))?;
    if instruction[0] != 0x0f || instruction[1] != condition {
        return Err(format!("{label} has an unexpected opcode"));
    }
    let displacement = i32::from_le_bytes(instruction[2..6].try_into().unwrap()) as i64;
    let actual_target = (raw_to_va(offset) + 6) as i64 + displacement;
    if actual_target <= 0 || actual_target as u64 != expected_target {
        return Err(format!(
            "{label} target mismatch: 0x{actual_target:x}; expected 0x{expected_target:x}"
        ));
    }
    Ok(())
}

fn apply_legacy_collection_auto_select_patch(
    executable: &mut [u8],
) -> Result<(usize, usize), String> {
    require_region(
        executable,
        COLLECTION_AUTO_SELECT_HOOK_OFFSET,
        COLLECTION_AUTO_SELECT_HOOK_ORIGINAL,
        "legacy collection auto-select new hook site",
    )?;
    require_region(
        executable,
        COLLECTION_AUTO_SELECT_OLD_HOOK_OFFSET,
        COLLECTION_AUTO_SELECT_OLD_HOOK_ORIGINAL,
        "legacy collection auto-select hook",
    )?;
    let cave = executable
        .get(
            COLLECTION_AUTO_SELECT_STUB_OFFSET
                ..COLLECTION_AUTO_SELECT_STUB_OFFSET + COLLECTION_AUTO_SELECT_STUB.len(),
        )
        .ok_or_else(|| "legacy collection auto-select stub is outside the file".to_string())?;
    if cave.iter().any(|byte| *byte != 0xcc) {
        return Err(
            "legacy collection auto-select code cave is not filled with INT3 padding".into(),
        );
    }
    executable[COLLECTION_AUTO_SELECT_OLD_HOOK_OFFSET..COLLECTION_AUTO_SELECT_OLD_HOOK_OFFSET + 5]
        .copy_from_slice(COLLECTION_AUTO_SELECT_OLD_HOOK_REPLACEMENT);
    executable[COLLECTION_AUTO_SELECT_STUB_OFFSET
        ..COLLECTION_AUTO_SELECT_STUB_OFFSET + COLLECTION_AUTO_SELECT_OLD_STUB.len()]
        .copy_from_slice(COLLECTION_AUTO_SELECT_OLD_STUB);
    require_region(
        executable,
        COLLECTION_AUTO_SELECT_HOOK_OFFSET,
        COLLECTION_AUTO_SELECT_HOOK_ORIGINAL,
        "preserved legacy collection new hook site",
    )?;
    require_region(
        executable,
        COLLECTION_AUTO_SELECT_OLD_HOOK_OFFSET,
        COLLECTION_AUTO_SELECT_OLD_HOOK_REPLACEMENT,
        "written legacy collection auto-select hook",
    )?;
    require_region(
        executable,
        COLLECTION_AUTO_SELECT_STUB_OFFSET,
        COLLECTION_AUTO_SELECT_OLD_STUB,
        "written legacy collection auto-select stub",
    )?;
    Ok((
        COLLECTION_AUTO_SELECT_OLD_HOOK_OFFSET,
        COLLECTION_AUTO_SELECT_STUB_OFFSET,
    ))
}

fn apply_collection_auto_select_patch(executable: &mut [u8]) -> Result<(usize, usize), String> {
    if collection_auto_select_has_new_patch(executable) {
        return Err("collection auto-select fix is already applied".into());
    }
    require_region(
        executable,
        COLLECTION_AUTO_SELECT_HOOK_OFFSET,
        COLLECTION_AUTO_SELECT_HOOK_ORIGINAL,
        "collection auto-select hook",
    )?;
    require_region(
        executable,
        COLLECTION_AUTO_SELECT_OLD_HOOK_OFFSET,
        COLLECTION_AUTO_SELECT_OLD_HOOK_ORIGINAL,
        "collection auto-select old call",
    )?;
    let cave = executable
        .get(
            COLLECTION_AUTO_SELECT_STUB_OFFSET
                ..COLLECTION_AUTO_SELECT_STUB_OFFSET + COLLECTION_AUTO_SELECT_STUB.len(),
        )
        .ok_or_else(|| "collection auto-select stub is outside the file".to_string())?;
    if cave.iter().any(|byte| *byte != 0xcc) {
        return Err("collection auto-select code cave is not filled with INT3 padding".into());
    }
    executable[COLLECTION_AUTO_SELECT_HOOK_OFFSET..COLLECTION_AUTO_SELECT_HOOK_OFFSET + 5]
        .copy_from_slice(COLLECTION_AUTO_SELECT_HOOK_REPLACEMENT);
    executable[COLLECTION_AUTO_SELECT_OLD_HOOK_OFFSET..COLLECTION_AUTO_SELECT_OLD_HOOK_OFFSET + 5]
        .copy_from_slice(COLLECTION_AUTO_SELECT_OLD_HOOK_ORIGINAL);
    executable[COLLECTION_AUTO_SELECT_STUB_OFFSET
        ..COLLECTION_AUTO_SELECT_STUB_OFFSET + COLLECTION_AUTO_SELECT_STUB.len()]
        .copy_from_slice(COLLECTION_AUTO_SELECT_STUB);
    verify_collection_auto_select_patch(executable)?;
    Ok((
        COLLECTION_AUTO_SELECT_HOOK_OFFSET,
        COLLECTION_AUTO_SELECT_STUB_OFFSET,
    ))
}

fn upgrade_collection_auto_select_patch(executable: &mut [u8]) -> Result<(), String> {
    if collection_auto_select_has_new_patch(executable) {
        return Err("collection auto-select fix is already applied".into());
    }
    require_region(
        executable,
        COLLECTION_AUTO_SELECT_HOOK_OFFSET,
        COLLECTION_AUTO_SELECT_HOOK_ORIGINAL,
        "selective collection auto-select new hook site",
    )?;
    require_region(
        executable,
        COLLECTION_AUTO_SELECT_OLD_HOOK_OFFSET,
        COLLECTION_AUTO_SELECT_OLD_HOOK_REPLACEMENT,
        "selective collection auto-select old hook",
    )?;
    let previous_stub = executable
        .get(
            COLLECTION_AUTO_SELECT_STUB_OFFSET
                ..COLLECTION_AUTO_SELECT_STUB_OFFSET + COLLECTION_AUTO_SELECT_STUB.len(),
        )
        .ok_or_else(|| "selective collection auto-select stub is outside the file".to_string())?;
    if previous_stub[..COLLECTION_AUTO_SELECT_OLD_STUB.len()] != *COLLECTION_AUTO_SELECT_OLD_STUB
        || previous_stub[COLLECTION_AUTO_SELECT_OLD_STUB.len()..]
            .iter()
            .any(|byte| *byte != 0xcc)
    {
        return Err(
            "selective collection auto-select previous stub/padding bytes do not match".into(),
        );
    }
    executable[COLLECTION_AUTO_SELECT_HOOK_OFFSET..COLLECTION_AUTO_SELECT_HOOK_OFFSET + 5]
        .copy_from_slice(COLLECTION_AUTO_SELECT_HOOK_REPLACEMENT);
    executable[COLLECTION_AUTO_SELECT_OLD_HOOK_OFFSET..COLLECTION_AUTO_SELECT_OLD_HOOK_OFFSET + 5]
        .copy_from_slice(COLLECTION_AUTO_SELECT_OLD_HOOK_ORIGINAL);
    executable[COLLECTION_AUTO_SELECT_STUB_OFFSET
        ..COLLECTION_AUTO_SELECT_STUB_OFFSET + COLLECTION_AUTO_SELECT_STUB.len()]
        .copy_from_slice(COLLECTION_AUTO_SELECT_STUB);
    verify_collection_auto_select_patch(executable)
}

fn collection_auto_select_has_new_patch(executable: &[u8]) -> bool {
    region_matches(
        executable,
        COLLECTION_AUTO_SELECT_HOOK_OFFSET,
        COLLECTION_AUTO_SELECT_HOOK_REPLACEMENT,
    ) && region_matches(
        executable,
        COLLECTION_AUTO_SELECT_OLD_HOOK_OFFSET,
        COLLECTION_AUTO_SELECT_OLD_HOOK_ORIGINAL,
    ) && region_matches(
        executable,
        COLLECTION_AUTO_SELECT_STUB_OFFSET,
        COLLECTION_AUTO_SELECT_STUB,
    )
}

fn verify_collection_auto_select_patch(executable: &[u8]) -> Result<(), String> {
    require_region(
        executable,
        COLLECTION_AUTO_SELECT_HOOK_OFFSET,
        COLLECTION_AUTO_SELECT_HOOK_REPLACEMENT,
        "written collection auto-select hook",
    )?;
    require_region(
        executable,
        COLLECTION_AUTO_SELECT_OLD_HOOK_OFFSET,
        COLLECTION_AUTO_SELECT_OLD_HOOK_ORIGINAL,
        "written collection auto-select old call",
    )?;
    require_region(
        executable,
        COLLECTION_AUTO_SELECT_STUB_OFFSET,
        COLLECTION_AUTO_SELECT_STUB,
        "written collection auto-select stub",
    )?;
    verify_branch(
        executable,
        COLLECTION_AUTO_SELECT_HOOK_OFFSET,
        0xe8,
        raw_to_va(COLLECTION_AUTO_SELECT_STUB_OFFSET),
        "collection auto-select hook",
    )?;
    verify_branch(
        executable,
        COLLECTION_AUTO_SELECT_OLD_HOOK_OFFSET,
        0xe8,
        0x141501e00,
        "collection auto-select old call",
    )?;
    for (offset, target) in [
        (0x04, 0x1414ddc50),
        (0x8e, 0x14194ef00),
        (0xa7, 0x141501e00),
        (0xaf, 0x1414e1050),
        (0xc0, 0x1414d3b90),
        (0xcd, 0x141500c20),
    ] {
        verify_branch(
            executable,
            COLLECTION_AUTO_SELECT_STUB_OFFSET + offset,
            0xe8,
            target,
            "collection auto-select stub call",
        )?;
    }
    Ok(())
}

fn region_matches(executable: &[u8], offset: usize, expected: &[u8]) -> bool {
    executable
        .get(offset..offset.saturating_add(expected.len()))
        .is_some_and(|region| region == expected)
}

fn require_region(
    executable: &[u8],
    offset: usize,
    expected: &[u8],
    label: &str,
) -> Result<(), String> {
    if region_matches(executable, offset, expected) {
        Ok(())
    } else {
        Err(format!("{label} bytes do not match the required value"))
    }
}

fn raw_to_va(offset: usize) -> u64 {
    offset as u64 + RAW_TO_VA_DELTA
}

fn branch_target(
    bytes: &[u8],
    offset: usize,
    instruction_va: u64,
    opcode: u8,
    label: &str,
) -> Result<u64, String> {
    let instruction = bytes
        .get(offset..offset.saturating_add(5))
        .ok_or_else(|| format!("{label} is outside the file"))?;
    if instruction[0] != opcode {
        return Err(format!(
            "{label} has unexpected opcode 0x{:02x}",
            instruction[0]
        ));
    }
    let displacement = i32::from_le_bytes(instruction[1..5].try_into().unwrap()) as i64;
    let target = (instruction_va + 5) as i64 + displacement;
    if target <= 0 {
        return Err(format!("{label} has an invalid relative target"));
    }
    Ok(target as u64)
}

fn write_branch(
    bytes: &mut [u8],
    offset: usize,
    instruction_va: u64,
    opcode: u8,
    target: u64,
    label: &str,
) -> Result<(), String> {
    let relative = target as i64 - (instruction_va + 5) as i64;
    let displacement =
        i32::try_from(relative).map_err(|_| format!("{label} target is outside rel32 range"))?;
    let instruction = bytes
        .get_mut(offset..offset.saturating_add(5))
        .ok_or_else(|| format!("{label} is outside the buffer"))?;
    instruction[0] = opcode;
    instruction[1..5].copy_from_slice(&displacement.to_le_bytes());
    Ok(())
}

fn verify_branch(
    executable: &[u8],
    offset: usize,
    opcode: u8,
    expected_target: u64,
    label: &str,
) -> Result<(), String> {
    let actual_target = branch_target(executable, offset, raw_to_va(offset), opcode, label)?;
    if actual_target != expected_target {
        return Err(format!(
            "{label} target mismatch: 0x{actual_target:x}; expected 0x{expected_target:x}"
        ));
    }
    Ok(())
}

fn mm_accept_popup_stub() -> Result<Vec<u8>, String> {
    let mut stub = Vec::with_capacity(MM_ACCEPT_POPUP_STUB_LENGTH);
    stub.extend_from_slice(&[
        0x80, 0xfa, 0x01, 0x75, 0x1e, 0x51, 0x52, 0x41, 0x50, 0x41, 0x51, 0x48, 0x83, 0xec, 0x28,
        0xba, 0x02, 0x00, 0x00, 0x00,
    ]);
    if stub.len() != MM_ACCEPT_POPUP_CALL_INDEX {
        return Err("MM accept popup call offset mismatch".into());
    }
    stub.resize(MM_ACCEPT_POPUP_CALL_INDEX + 5, 0);
    write_branch(
        &mut stub,
        MM_ACCEPT_POPUP_CALL_INDEX,
        MM_ACCEPT_POPUP_STUB_VA + MM_ACCEPT_POPUP_CALL_INDEX as u64,
        0xe8,
        MM_ACCEPT_POPUP_OPEN_POPUP_VA,
        "MM accept popup OpenPopup call",
    )?;
    stub.extend_from_slice(&[
        0x48, 0x83, 0xc4, 0x28, 0x41, 0x59, 0x41, 0x58, 0x5a, 0x59, 0x48, 0x89, 0x74, 0x24, 0x10,
    ]);
    if stub.len() != MM_ACCEPT_POPUP_CONTINUATION_INDEX
        || stub[3] != 0x75
        || usize::from(stub[4]) + 5 != MM_ACCEPT_POPUP_REPLAY_INDEX
    {
        return Err("MM accept popup replay layout mismatch".into());
    }
    stub.resize(MM_ACCEPT_POPUP_CONTINUATION_INDEX + 5, 0);
    write_branch(
        &mut stub,
        MM_ACCEPT_POPUP_CONTINUATION_INDEX,
        MM_ACCEPT_POPUP_STUB_VA + MM_ACCEPT_POPUP_CONTINUATION_INDEX as u64,
        0xe9,
        MM_ACCEPT_POPUP_CONTINUATION_VA,
        "MM accept popup native continuation",
    )?;
    if stub.len() != MM_ACCEPT_POPUP_STUB_LENGTH {
        return Err("MM accept popup stub length mismatch".into());
    }
    let call_target = branch_target(
        &stub,
        MM_ACCEPT_POPUP_CALL_INDEX,
        MM_ACCEPT_POPUP_STUB_VA + MM_ACCEPT_POPUP_CALL_INDEX as u64,
        0xe8,
        "MM accept popup OpenPopup call",
    )?;
    if call_target != MM_ACCEPT_POPUP_OPEN_POPUP_VA {
        return Err("MM accept popup OpenPopup target mismatch".into());
    }
    let continuation = branch_target(
        &stub,
        MM_ACCEPT_POPUP_CONTINUATION_INDEX,
        MM_ACCEPT_POPUP_STUB_VA + MM_ACCEPT_POPUP_CONTINUATION_INDEX as u64,
        0xe9,
        "MM accept popup native continuation",
    )?;
    if continuation != MM_ACCEPT_POPUP_CONTINUATION_VA {
        return Err("MM accept popup continuation target mismatch".into());
    }
    Ok(stub)
}

fn apply_mm_accept_popup_patch(executable: &mut [u8]) -> Result<(usize, usize), String> {
    if raw_to_va(MM_ACCEPT_POPUP_HOOK_OFFSET) != MM_ACCEPT_POPUP_HOOK_VA
        || raw_to_va(MM_ACCEPT_POPUP_STUB_OFFSET) != MM_ACCEPT_POPUP_STUB_VA
        || raw_to_va(MM_ACCEPT_POPUP_OPEN_POPUP_OFFSET) != MM_ACCEPT_POPUP_OPEN_POPUP_VA
    {
        return Err("MM accept popup VA/raw mapping mismatch".into());
    }
    require_region(
        executable,
        MM_ACCEPT_POPUP_HOOK_OFFSET - 5,
        MM_ACCEPT_POPUP_ENTRY_ORIGINAL,
        "MM accept popup receiver entry",
    )?;
    require_region(
        executable,
        MM_ACCEPT_POPUP_OPEN_POPUP_OFFSET,
        MM_ACCEPT_POPUP_OPEN_POPUP_ORIGINAL,
        "MM accept popup OpenPopup entry",
    )?;
    let cave = executable
        .get(
            MM_ACCEPT_POPUP_STUB_OFFSET
                ..MM_ACCEPT_POPUP_STUB_OFFSET + MM_ACCEPT_POPUP_STUB_CAPACITY,
        )
        .ok_or_else(|| "MM accept popup cave is outside the file".to_string())?;
    if cave.iter().any(|byte| *byte != 0x90) {
        return Err("MM accept popup cave is not NOP padding".into());
    }

    let stub = mm_accept_popup_stub()?;
    write_branch(
        executable,
        MM_ACCEPT_POPUP_HOOK_OFFSET,
        MM_ACCEPT_POPUP_HOOK_VA,
        0xe9,
        MM_ACCEPT_POPUP_STUB_VA,
        "MM accept popup receiver hook",
    )?;
    executable[MM_ACCEPT_POPUP_STUB_OFFSET..MM_ACCEPT_POPUP_STUB_OFFSET + stub.len()]
        .copy_from_slice(&stub);

    verify_branch(
        executable,
        MM_ACCEPT_POPUP_HOOK_OFFSET,
        0xe9,
        MM_ACCEPT_POPUP_STUB_VA,
        "MM accept popup receiver hook",
    )?;
    require_region(
        executable,
        MM_ACCEPT_POPUP_STUB_OFFSET,
        &stub,
        "written MM accept popup stub",
    )?;
    require_region(
        executable,
        MM_ACCEPT_POPUP_STUB_OFFSET + MM_ACCEPT_POPUP_REPLAY_INDEX,
        &MM_ACCEPT_POPUP_ENTRY_ORIGINAL[5..10],
        "MM accept popup replayed instruction",
    )?;
    if executable[MM_ACCEPT_POPUP_STUB_OFFSET + stub.len()
        ..MM_ACCEPT_POPUP_STUB_OFFSET + MM_ACCEPT_POPUP_STUB_CAPACITY]
        .iter()
        .any(|byte| *byte != 0x90)
    {
        return Err("MM accept popup trailing cave fill changed".into());
    }
    Ok((MM_ACCEPT_POPUP_HOOK_OFFSET, MM_ACCEPT_POPUP_STUB_OFFSET))
}

fn apply_auto_start_patch(executable: &mut [u8]) -> Result<usize, String> {
    const CONTEXT: &[u8] = &[
        0x49, 0x8b, 0xc8, 0xe8, 0x44, 0xb2, 0x01, 0x00, 0x48, 0x8b, 0xcb,
    ];
    const REPLACEMENT: &[u8; 5] = &[0xe8, 0x54, 0xcd, 0x01, 0x00];
    let context_offset = find_unique(executable, CONTEXT, "auto start call")?;
    let offset = context_offset + 3;
    if offset != 0x1a1de77 {
        return Err("auto start call is at an unexpected file offset".into());
    }
    executable[offset..offset + REPLACEMENT.len()].copy_from_slice(REPLACEMENT);
    if &executable[offset..offset + REPLACEMENT.len()] != REPLACEMENT {
        return Err("auto start verification failed".into());
    }
    Ok(offset)
}

fn apply_multi_instance_patch(executable: &mut [u8]) -> Result<(usize, usize), String> {
    const NULL_CONTEXT: &[u8] = &[
        0x48, 0x89, 0x05, 0x93, 0xf5, 0x85, 0x05, 0x48, 0x85, 0xc0, 0x74, 0x45, 0xff, 0x15, 0xe8,
        0xca, 0xca, 0x03,
    ];
    const EXISTING_CONTEXT: &[u8] = &[
        0x3d, 0xb7, 0x00, 0x00, 0x00, 0x74, 0x18, 0x48, 0x8d, 0x15, 0x0a, 0xe1, 0xce, 0x03, 0x48,
        0x8b, 0xcf,
    ];
    let null_context = find_unique(executable, NULL_CONTEXT, "null mutex branch")?;
    let null_branch = null_context + 10;
    executable[null_branch..null_branch + 2].copy_from_slice(&[0x74, 0x20]);
    let existing_context = find_unique(executable, EXISTING_CONTEXT, "existing mutex branch")?;
    let existing_branch = existing_context + 5;
    executable[existing_branch..existing_branch + 2].copy_from_slice(&[0x74, 0x13]);
    if &executable[null_branch..null_branch + 2] != [0x74, 0x20]
        || &executable[existing_branch..existing_branch + 2] != [0x74, 0x13]
    {
        return Err("multi instance verification failed".into());
    }
    Ok((null_branch, existing_branch))
}

fn apply_local_token_patch(executable: &mut [u8]) -> Result<(usize, usize), String> {
    const PROVIDER_ORIGINAL: &[u8] = &[0xe8, 0x3f, 0xd5, 0x81, 0xff];
    const PROVIDER_REPLACEMENT: &[u8] = &[0xe9, 0xe8, 0x01, 0x00, 0x00];
    const CALLBACK_ORIGINAL: &[u8] = &[0xe8, 0xee, 0x18, 0x00, 0x00];
    const CALLBACK_REPLACEMENT: &[u8] = &[0xe8, 0xee, 0xf7, 0xff, 0xff];

    let provider_offset = find_unique(executable, PROVIDER_ORIGINAL, "local token provider")?;
    executable[provider_offset..provider_offset + PROVIDER_ORIGINAL.len()]
        .copy_from_slice(PROVIDER_REPLACEMENT);
    let callback_offset = find_unique(executable, CALLBACK_ORIGINAL, "local token callback")?;
    executable[callback_offset..callback_offset + CALLBACK_ORIGINAL.len()]
        .copy_from_slice(CALLBACK_REPLACEMENT);

    if &executable[provider_offset..provider_offset + PROVIDER_REPLACEMENT.len()]
        != PROVIDER_REPLACEMENT
        || &executable[callback_offset..callback_offset + CALLBACK_REPLACEMENT.len()]
            != CALLBACK_REPLACEMENT
    {
        return Err("local token verification failed".into());
    }
    Ok((provider_offset, callback_offset))
}

fn apply_direct_login_patch(executable: &mut [u8]) -> Result<usize, String> {
    const CONTEXT: &[u8] = &[
        0x40, 0x55, 0x53, 0x56, 0x57, 0x41, 0x56, 0x48, 0x8d, 0x6c, 0x24, 0x90, 0x48, 0x81, 0xec,
        0x70, 0x01, 0x00, 0x00, 0x48, 0x8b, 0xd9, 0x45, 0x33, 0xf6, 0x4c, 0x89, 0x74, 0x24, 0x60,
        0x4c, 0x89, 0x74, 0x24, 0x68,
    ];
    const REPLACEMENT: &[u8; 5] = &[0xe9, 0xbb, 0x25, 0x03, 0x00];
    let offset = find_unique(executable, CONTEXT, "direct login entry")?;
    executable[offset..offset + REPLACEMENT.len()].copy_from_slice(REPLACEMENT);
    if &executable[offset..offset + REPLACEMENT.len()] != REPLACEMENT {
        return Err("direct login verification failed".into());
    }
    Ok(offset)
}

fn apply_guest_patch(executable: &mut [u8]) -> Result<usize, String> {
    const CONTEXT: &[u8] = &[
        0x44, 0x38, 0xb3, 0x3b, 0x01, 0x00, 0x00, 0x0f, 0x84, 0x83, 0x00, 0x00, 0x00, 0x48, 0x8d,
        0x44, 0x24, 0x70,
    ];
    let context_offset = find_unique(executable, CONTEXT, "guest login branch")?;
    let branch_offset = context_offset + 7;
    executable[branch_offset..branch_offset + 6].fill(0x90);
    if executable[branch_offset..branch_offset + 6] != [0x90; 6] {
        return Err("guest branch verification failed".into());
    }
    Ok(branch_offset)
}

fn replace_region(
    executable: &mut [u8],
    offset: usize,
    original_length: usize,
    replacement: &[u8],
    label: &str,
) -> Result<(), String> {
    if replacement.len() > original_length {
        return Err(format!("replacement does not fit {label} region"));
    }
    let region = executable
        .get_mut(offset..offset + original_length)
        .ok_or_else(|| format!("{label} region is outside the file"))?;
    region.fill(0);
    region[..replacement.len()].copy_from_slice(replacement);
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        output.push(DIGITS[(byte >> 4) as usize] as char);
        output.push(DIGITS[(byte & 0xf) as usize] as char);
    }
    output
}
