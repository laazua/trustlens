use crate::model::{ConfigField, EncryptedConfigRecord, EncryptionKey, EncryptionPolicy};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
use ring::rand::{SecureRandom, SystemRandom};
use std::collections::HashSet;
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum EncryptionError {
    #[error("invalid encryption config")]
    InvalidConfig,
    #[error("encryption failed")]
    EncryptFailed,
    #[error("decryption failed")]
    DecryptFailed,
}

impl EncryptionPolicy {
    pub fn validate(&self) -> Result<(), EncryptionError> {
        let mut seen = HashSet::new();
        for f in &self.sensitive_fields {
            if f.trim().is_empty() {
                return Err(EncryptionError::InvalidConfig);
            }
            if !seen.insert(f.clone()) {
                return Err(EncryptionError::InvalidConfig);
            }
        }
        Ok(())
    }

    fn is_sensitive(&self, key: &str) -> bool {
        self.sensitive_fields.iter().any(|k| k == key)
    }
}

impl EncryptionKey {
    pub fn new(bytes: &[u8]) -> Result<Self, EncryptionError> {
        let bytes: [u8; 32] = bytes
            .try_into()
            .map_err(|_| EncryptionError::InvalidConfig)?;
        Ok(Self { bytes })
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.bytes
    }
}

fn seal(key: &EncryptionKey, plaintext: &[u8]) -> Result<String, EncryptionError> {
    let unbound = UnboundKey::new(&AES_256_GCM, key.as_bytes())
        .map_err(|_| EncryptionError::EncryptFailed)?;
    let sealing = LessSafeKey::new(unbound);
    let mut nonce_bytes = [0u8; 12];
    SystemRandom::new()
        .fill(&mut nonce_bytes)
        .map_err(|_| EncryptionError::EncryptFailed)?;
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);
    let mut in_out = plaintext.to_vec();
    sealing
        .seal_in_place_append_tag(nonce, Aad::empty(), &mut in_out)
        .map_err(|_| EncryptionError::EncryptFailed)?;
    let mut buf = Vec::with_capacity(12 + in_out.len());
    buf.extend_from_slice(&nonce_bytes);
    buf.extend_from_slice(&in_out);
    Ok(STANDARD.encode(buf))
}

fn open(key: &EncryptionKey, encoded: &str) -> Result<String, EncryptionError> {
    let buf = STANDARD
        .decode(encoded)
        .map_err(|_| EncryptionError::DecryptFailed)?;
    if buf.len() < 12 {
        return Err(EncryptionError::DecryptFailed);
    }
    let (nonce_bytes, cipher) = buf.split_at(12);
    let nonce_arr: [u8; 12] = nonce_bytes
        .try_into()
        .map_err(|_| EncryptionError::DecryptFailed)?;
    let nonce = Nonce::assume_unique_for_key(nonce_arr);
    let unbound = UnboundKey::new(&AES_256_GCM, key.as_bytes())
        .map_err(|_| EncryptionError::DecryptFailed)?;
    let opening = LessSafeKey::new(unbound);
    let mut in_out = cipher.to_vec();
    let plain = opening
        .open_in_place(nonce, Aad::empty(), &mut in_out)
        .map_err(|_| EncryptionError::DecryptFailed)?;
    String::from_utf8(plain.to_vec()).map_err(|_| EncryptionError::DecryptFailed)
}

pub fn encrypt(
    policy: &EncryptionPolicy,
    key: &EncryptionKey,
    fields: &[ConfigField],
) -> Result<EncryptedConfigRecord, EncryptionError> {
    policy.validate()?;
    let mut out = Vec::with_capacity(fields.len());
    for f in fields {
        let value = if policy.is_sensitive(&f.key) {
            seal(key, f.value.as_bytes())?
        } else {
            f.value.clone()
        };
        out.push((f.key.clone(), value));
    }
    Ok(EncryptedConfigRecord { fields: out })
}

pub fn decrypt(
    policy: &EncryptionPolicy,
    key: &EncryptionKey,
    record: &EncryptedConfigRecord,
) -> Result<Vec<ConfigField>, EncryptionError> {
    policy.validate()?;
    let mut out = Vec::with_capacity(record.fields.len());
    for (k, v) in &record.fields {
        let value = if policy.is_sensitive(k) {
            open(key, v)?
        } else {
            v.clone()
        };
        out.push(ConfigField {
            key: k.clone(),
            value,
        });
    }
    Ok(out)
}
