use crate::crypto::hmac_sha1;
use crate::unreal::{
    StatelessHandshake, StatelessPacket, decode_stateless_datagram, encode_stateless_packet,
};
use std::collections::HashMap;
use std::net::SocketAddr;

const COOKIE_WINDOW_SECONDS: f64 = 40.0;
const MAX_PENDING_CHALLENGES: usize = 4096;

#[derive(Clone, Copy)]
struct PendingChallenge {
    timestamp: f64,
    cookie: [u8; 20],
    selector: bool,
}

pub struct StatelessServer {
    secrets: [[u8; 64]; 2],
    pending: HashMap<SocketAddr, PendingChallenge>,
}

impl StatelessServer {
    pub fn new(secrets: [[u8; 64]; 2]) -> Self {
        Self {
            secrets,
            pending: HashMap::new(),
        }
    }

    pub fn from_os_random() -> Result<Self, String> {
        let mut secrets = [[0_u8; 64]; 2];
        platform::fill_os_random(&mut secrets[0])?;
        platform::fill_os_random(&mut secrets[1])?;
        Ok(Self::new(secrets))
    }

    pub fn handle_datagram(
        &mut self,
        peer: SocketAddr,
        data: &[u8],
        now_seconds: f64,
    ) -> Result<Option<Vec<u8>>, String> {
        if !now_seconds.is_finite() {
            return Err("stateless timestamp must be finite".into());
        }
        self.remove_expired(now_seconds);

        match decode_stateless_datagram(data)? {
            Some(StatelessPacket::Handshake(packet))
                if !packet.has_restarted_handshake
                    && !packet.challenge_id
                    && packet.timestamp == 0.0
                    && packet.cookie == [0; 20]
                    && packet.restart_cookie.is_none() =>
            {
                self.send_challenge(peer, now_seconds)
            }
            Some(StatelessPacket::Handshake(packet)) => {
                self.send_ack_if_valid(peer, &packet, now_seconds)
            }
            _ => Ok(None),
        }
    }

    fn send_challenge(
        &mut self,
        peer: SocketAddr,
        timestamp: f64,
    ) -> Result<Option<Vec<u8>>, String> {
        let selector = false;
        let cookie = self.cookie(peer, timestamp, selector)?;
        if !self.pending.contains_key(&peer) && self.pending.len() >= MAX_PENDING_CHALLENGES {
            let oldest = self
                .pending
                .iter()
                .min_by(|left, right| left.1.timestamp.total_cmp(&right.1.timestamp))
                .map(|(&address, _)| address);
            if let Some(oldest) = oldest {
                self.pending.remove(&oldest);
            }
        }
        self.pending.insert(
            peer,
            PendingChallenge {
                timestamp,
                cookie,
                selector,
            },
        );
        Ok(Some(encode_stateless_packet(&StatelessPacket::Handshake(
            StatelessHandshake {
                has_restarted_handshake: false,
                challenge_id: selector,
                timestamp,
                cookie,
                restart_cookie: None,
            },
        ))))
    }

    fn send_ack_if_valid(
        &self,
        peer: SocketAddr,
        packet: &StatelessHandshake,
        now_seconds: f64,
    ) -> Result<Option<Vec<u8>>, String> {
        if packet.has_restarted_handshake || packet.restart_cookie.is_some() {
            return Ok(None);
        }
        let Some(pending) = self.pending.get(&peer).copied() else {
            return Ok(None);
        };
        if packet.challenge_id != pending.selector
            || packet.timestamp.to_bits() != pending.timestamp.to_bits()
            || packet.cookie != pending.cookie
        {
            return Ok(None);
        }
        let age = now_seconds - packet.timestamp;
        if !(0.0 <= age && age < COOKIE_WINDOW_SECONDS) {
            return Ok(None);
        }
        if packet.cookie != self.cookie(peer, pending.timestamp, pending.selector)? {
            return Ok(None);
        }
        Ok(Some(encode_stateless_packet(&StatelessPacket::Handshake(
            StatelessHandshake {
                has_restarted_handshake: false,
                challenge_id: true,
                timestamp: -1.0,
                cookie: packet.cookie,
                restart_cookie: None,
            },
        ))))
    }

    fn remove_expired(&mut self, now_seconds: f64) {
        self.pending.retain(|_, pending| {
            let age = now_seconds - pending.timestamp;
            age.is_finite() && 0.0 <= age && age < COOKIE_WINDOW_SECONDS
        });
    }

    fn cookie(&self, peer: SocketAddr, timestamp: f64, selector: bool) -> Result<[u8; 20], String> {
        let address = cookie_address(peer)?;
        let count = i32::try_from(address.len() + 1)
            .map_err(|_| "stateless address exceeds the Unreal string limit")?;
        let mut preimage = Vec::with_capacity(12 + address.len() + 1);
        preimage.extend_from_slice(&timestamp.to_le_bytes());
        preimage.extend_from_slice(&count.to_le_bytes());
        preimage.extend_from_slice(address.as_bytes());
        preimage.push(0);
        Ok(hmac_sha1(&self.secrets[usize::from(selector)], &preimage))
    }
}

fn cookie_address(peer: SocketAddr) -> Result<String, String> {
    let host = platform::numeric_host(&peer)?;
    if !host.is_ascii() {
        return Err("getnameinfo returned a non-ASCII numeric host".into());
    }
    match peer {
        SocketAddr::V4(address) => Ok(format!("{host}:{}", address.port())),
        SocketAddr::V6(address) => {
            let host = host.split('%').next().unwrap_or(&host);
            Ok(format!("[{host}]:{}", address.port()))
        }
    }
}

#[cfg(windows)]
mod platform {
    use std::ffi::{c_char, c_void};
    use std::net::{SocketAddr, SocketAddrV4, SocketAddrV6};
    use std::ptr;
    use std::sync::Once;
    use std::sync::atomic::{AtomicI32, Ordering};

    const AF_INET: u16 = 2;
    const AF_INET6: u16 = 0x17;
    const NI_NUMERICHOST: i32 = 2;
    const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 2;

    #[repr(C)]
    struct SockAddrIn {
        family: u16,
        port: u16,
        address: u32,
        zero: [u8; 8],
    }

    #[repr(C)]
    struct SockAddrIn6 {
        family: u16,
        port: u16,
        flow_info: u32,
        address: [u8; 16],
        scope_id: u32,
    }

    #[link(name = "ws2_32")]
    unsafe extern "system" {
        fn WSAStartup(version: u16, data: *mut c_void) -> i32;
        fn getnameinfo(
            address: *const c_void,
            address_length: i32,
            node_name: *mut c_char,
            node_name_size: u32,
            service_name: *mut c_char,
            service_name_size: u32,
            flags: i32,
        ) -> i32;
    }

    #[link(name = "bcrypt")]
    unsafe extern "system" {
        fn BCryptGenRandom(
            algorithm: *mut c_void,
            buffer: *mut u8,
            buffer_length: u32,
            flags: u32,
        ) -> i32;
    }

    pub(super) fn numeric_host(peer: &SocketAddr) -> Result<String, String> {
        ensure_winsock()?;
        match peer {
            SocketAddr::V4(address) => {
                let raw = ipv4_sockaddr(address);
                lookup_numeric_host((&raw as *const SockAddrIn).cast(), size_of_val(&raw) as i32)
            }
            SocketAddr::V6(address) => {
                let raw = ipv6_sockaddr(address);
                lookup_numeric_host(
                    (&raw as *const SockAddrIn6).cast(),
                    size_of_val(&raw) as i32,
                )
            }
        }
    }

    pub(super) fn fill_os_random(output: &mut [u8]) -> Result<(), String> {
        let length = u32::try_from(output.len()).map_err(|_| "random output is too large")?;
        let status = unsafe {
            BCryptGenRandom(
                ptr::null_mut(),
                output.as_mut_ptr(),
                length,
                BCRYPT_USE_SYSTEM_PREFERRED_RNG,
            )
        };
        if status >= 0 {
            Ok(())
        } else {
            Err(format!(
                "BCryptGenRandom failed with NTSTATUS 0x{:08x}",
                status as u32
            ))
        }
    }

    fn ensure_winsock() -> Result<(), String> {
        static START: Once = Once::new();
        static STATUS: AtomicI32 = AtomicI32::new(-1);
        START.call_once(|| {
            let mut data = [0_u64; 64];
            let status = unsafe { WSAStartup(0x0202, data.as_mut_ptr().cast()) };
            STATUS.store(status, Ordering::Release);
        });
        let status = STATUS.load(Ordering::Acquire);
        if status == 0 {
            Ok(())
        } else {
            Err(format!("WSAStartup 2.2 failed with error {status}"))
        }
    }

    fn lookup_numeric_host(address: *const c_void, length: i32) -> Result<String, String> {
        let mut host = [0_u8; 0x401];
        let status = unsafe {
            getnameinfo(
                address,
                length,
                host.as_mut_ptr().cast(),
                host.len() as u32,
                ptr::null_mut(),
                0,
                NI_NUMERICHOST,
            )
        };
        if status != 0 {
            return Err(format!("getnameinfo failed with error {status}"));
        }
        let length = host
            .iter()
            .position(|&byte| byte == 0)
            .ok_or("getnameinfo returned an unterminated host")?;
        String::from_utf8(host[..length].to_vec())
            .map_err(|error| format!("getnameinfo returned invalid text: {error}"))
    }

    fn ipv4_sockaddr(address: &SocketAddrV4) -> SockAddrIn {
        SockAddrIn {
            family: AF_INET,
            port: address.port().to_be(),
            address: u32::from_ne_bytes(address.ip().octets()),
            zero: [0; 8],
        }
    }

    fn ipv6_sockaddr(address: &SocketAddrV6) -> SockAddrIn6 {
        SockAddrIn6 {
            family: AF_INET6,
            port: address.port().to_be(),
            flow_info: address.flowinfo().to_be(),
            address: address.ip().octets(),
            scope_id: address.scope_id(),
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use std::io::Read;
    use std::net::SocketAddr;

    pub(super) fn numeric_host(_peer: &SocketAddr) -> Result<String, String> {
        Err("stateless cookie address formatting currently requires Windows getnameinfo".into())
    }

    pub(super) fn fill_os_random(output: &mut [u8]) -> Result<(), String> {
        let mut random = std::fs::File::open("/dev/urandom")
            .map_err(|error| format!("cannot open /dev/urandom: {error}"))?;
        random
            .read_exact(output)
            .map_err(|error| format!("cannot read /dev/urandom: {error}"))
    }
}
