//! The frame shared by saves and command logs: magic, format version, checksum, payload.

use serde::de::DeserializeOwned;
use serde::Serialize;

const MAGIC_LEN: usize = 4;
const VERSION_LEN: usize = 4;
const HEADER_LEN: usize = MAGIC_LEN + VERSION_LEN + blake3::OUT_LEN;

/// Why bytes are not a save or command log this build can read.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FormatError {
    #[error("this is not a {expected}")]
    WrongKind { expected: &'static str },
    #[error("the {kind} has format version {found}, but this build reads up to {newest}")]
    UnsupportedVersion {
        kind: &'static str,
        found: u32,
        newest: u32,
    },
    #[error("the {kind} is damaged")]
    Damaged { kind: &'static str },
    #[error("the {kind} does not decode as its format version")]
    Undecodable {
        kind: &'static str,
        source: postcard::Error,
    },
}

/// One kind of file.
pub(crate) struct Format {
    pub(crate) kind: &'static str,
    pub(crate) magic: [u8; MAGIC_LEN],
    /// The version written. Readers handle every version from 1 to this one.
    pub(crate) version: u32,
}

impl Format {
    pub(crate) fn seal(&self, content: &impl Serialize) -> Vec<u8> {
        let payload = crate::to_bytes(content);
        let mut bytes = Vec::with_capacity(HEADER_LEN + payload.len());
        bytes.extend(self.magic);
        bytes.extend(self.version.to_le_bytes());
        bytes.extend(self.checksum(self.version, &payload).as_bytes());
        bytes.extend(payload);
        bytes
    }

    /// The version and the undamaged payload.
    pub(crate) fn open<'a>(&self, bytes: &'a [u8]) -> Result<(u32, &'a [u8]), FormatError> {
        let kind = self.kind;
        let rest = bytes
            .strip_prefix(&self.magic)
            .ok_or(FormatError::WrongKind { expected: kind })?;
        let damaged = FormatError::Damaged { kind };
        let (version, rest) = rest.split_first_chunk().ok_or(damaged.clone())?;
        let version = u32::from_le_bytes(*version);
        // Checked before the checksum, whose place could change in a newer version.
        if !(1..=self.version).contains(&version) {
            return Err(FormatError::UnsupportedVersion {
                kind,
                found: version,
                newest: self.version,
            });
        }
        let (checksum, payload) = rest.split_first_chunk().ok_or(damaged.clone())?;
        if self.checksum(version, payload) != *checksum {
            return Err(damaged);
        }
        Ok((version, payload))
    }

    pub(crate) fn decode<T: DeserializeOwned>(&self, payload: &[u8]) -> Result<T, FormatError> {
        postcard::from_bytes(payload).map_err(|source| FormatError::Undecodable {
            kind: self.kind,
            source,
        })
    }

    fn checksum(&self, version: u32, payload: &[u8]) -> blake3::Hash {
        let mut hasher = blake3::Hasher::new();
        hasher.update(&self.magic);
        hasher.update(&version.to_le_bytes());
        hasher.update(payload);
        hasher.finalize()
    }
}
