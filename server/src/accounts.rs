use crate::unreal::{Login, UniqueNetIdData, url_option};
use std::collections::HashMap;
use std::fmt;
use std::net::SocketAddr;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct InstallGuid([u8; 16]);

impl InstallGuid {
    pub fn parse(value: &str) -> Result<Self, String> {
        if value.len() != 32 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("install ID must contain exactly 32 hexadecimal digits".into());
        }
        let mut id = [0_u8; 16];
        for (index, byte) in id.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&value[index * 2..index * 2 + 2], 16)
                .map_err(|_| "invalid install ID".to_string())?;
        }
        Ok(Self(id))
    }

    fn from_identity(value: &str) -> Result<Self, String> {
        let (_, suffix) = value
            .rsplit_once('-')
            .ok_or_else(|| "online identity has no install ID suffix".to_string())?;
        Self::parse(suffix)
    }

    pub fn from_login(login: &Login) -> Result<Self, String> {
        let name = url_option(&login.second, "Name")
            .ok_or_else(|| "Login URL has no Name option".to_string())?;
        let UniqueNetIdData::Text(unique_id) = &login.unique_id.data else {
            return Err("Login UniqueNetId is not textual".into());
        };
        let from_name = Self::from_identity(name)?;
        let from_unique_id = Self::from_identity(unique_id)?;
        if from_name != from_unique_id {
            return Err("Login Name and UniqueNetId install IDs differ".into());
        }
        Ok(from_name)
    }

    pub fn canonical(self) -> String {
        let mut result = String::with_capacity(32);
        for byte in self.0 {
            use fmt::Write;
            write!(result, "{byte:02X}").unwrap();
        }
        result
    }
}

impl fmt::Display for InstallGuid {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.canonical())
    }
}

pub type AccountLeaseId = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccountOwner {
    pub peer: SocketAddr,
    pub cookie: [u8; 20],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AccountLease {
    pub id: AccountLeaseId,
    pub owner: AccountOwner,
    pub last_seen_seconds: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountAcquisition {
    Granted(AccountLeaseId),
    AlreadyOwned(AccountLeaseId),
    Conflict(SocketAddr),
}

pub struct ActiveAccountRegistry {
    leases: HashMap<InstallGuid, AccountLease>,
    next_id: AccountLeaseId,
}

impl Default for ActiveAccountRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ActiveAccountRegistry {
    pub fn new() -> Self {
        Self {
            leases: HashMap::new(),
            next_id: 1,
        }
    }

    pub fn acquire(
        &mut self,
        install_id: InstallGuid,
        owner: AccountOwner,
        now_seconds: f64,
    ) -> Result<AccountAcquisition, String> {
        if let Some(lease) = self.leases.get_mut(&install_id) {
            if lease.owner == owner {
                lease.last_seen_seconds = now_seconds;
                return Ok(AccountAcquisition::AlreadyOwned(lease.id));
            }
            return Ok(AccountAcquisition::Conflict(lease.owner.peer));
        }
        let id = self.next_id;
        self.next_id = self
            .next_id
            .checked_add(1)
            .ok_or_else(|| "active account lease ID space is exhausted".to_string())?;
        self.leases.insert(
            install_id,
            AccountLease {
                id,
                owner,
                last_seen_seconds: now_seconds,
            },
        );
        Ok(AccountAcquisition::Granted(id))
    }

    pub fn release(&mut self, install_id: InstallGuid, lease_id: AccountLeaseId) -> bool {
        if self
            .leases
            .get(&install_id)
            .is_some_and(|lease| lease.id != lease_id)
            || !self.leases.contains_key(&install_id)
        {
            return false;
        }
        self.leases.remove(&install_id).is_some()
    }

    pub fn touch(
        &mut self,
        install_id: InstallGuid,
        lease_id: AccountLeaseId,
        now_seconds: f64,
    ) -> bool {
        let Some(lease) = self.leases.get_mut(&install_id) else {
            return false;
        };
        if lease.id != lease_id {
            return false;
        }
        lease.last_seen_seconds = now_seconds;
        true
    }

    pub fn lease(&self, install_id: InstallGuid) -> Option<AccountLease> {
        self.leases.get(&install_id).copied()
    }

    pub fn len(&self) -> usize {
        self.leases.len()
    }

    pub fn is_empty(&self) -> bool {
        self.leases.is_empty()
    }
}
