// SPDX-License-Identifier: GPL-3.0-only
//! AWS-LC supplies entropy, AES-GCM and Ed25519. Message authentication
//! and key derivation share the RustV SHA-256 core with web builds.
#[path = "hash/auth.rs"]
mod auth;
pub use auth::{rv_hkdf_sha256, rv_hmac_sha256, rv_verify_hmac_sha256};

use aws_lc_rs::{
    aead::{Aad, Nonce, RandomizedNonceKey, AES_256_GCM},
    rand,
    signature::{Ed25519KeyPair, KeyPair, UnparsedPublicKey, ED25519},
};
use rustv_std::worker;
use std::sync::Arc;

pub async fn rv_random_bytes(count: u64) -> Result<Arc<[u8]>, String> {
    if count > 16 * 1024 * 1024 {
        return Err("random byte request exceeds 16 MiB".into());
    }
    worker(move || {
        let mut bytes = vec![0; count as usize];
        rand::fill(&mut bytes).map_err(|_| "random source unavailable")?;
        Ok(Arc::from(bytes))
    })
    .await
}

#[derive(Clone)]
pub struct Sealed {
    pub p_nonce: Arc<[u8]>,
    pub p_data: Arc<[u8]>,
}

fn aes_key(bytes: &[u8]) -> Result<RandomizedNonceKey, String> {
    if bytes.len() != 32 {
        return Err("AES-256-GCM needs a 32-byte key".into());
    }
    RandomizedNonceKey::new(&AES_256_GCM, bytes).map_err(|_| "AES-256-GCM unavailable".into())
}

// Share the provider with the vault without scheduling a second worker
// while its transaction owns a file lock.
pub(super) fn seal_bytes(
    key: &[u8],
    mut data: Vec<u8>,
    associated: &[u8],
) -> Result<(Vec<u8>, Vec<u8>), String> {
    let key = aes_key(key)?;
    let nonce = key
        .seal_in_place_append_tag(Aad::from(associated), &mut data)
        .map_err(|_| "AES-256-GCM encryption failed")?;
    Ok((nonce.as_ref().to_vec(), data))
}

pub(super) fn open_bytes(
    key: &[u8],
    nonce: &[u8],
    mut data: Vec<u8>,
    associated: &[u8],
) -> Result<Vec<u8>, String> {
    if key.len() != 32 || nonce.len() != 12 || data.len() < 16 {
        return Err("invalid AES-256-GCM key, nonce or tag length".into());
    }
    let key = aes_key(key)?;
    let nonce = Nonce::try_assume_unique_for_key(nonce).map_err(|_| "invalid nonce")?;
    let size = key
        .open_in_place(nonce, Aad::from(associated), &mut data)
        .map_err(|_| "AES-256-GCM authentication failed")?
        .len();
    data.truncate(size);
    Ok(data)
}

pub async fn rv_seal(
    key: Arc<[u8]>,
    plaintext: Arc<[u8]>,
    associated: Arc<[u8]>,
) -> Result<Sealed, String> {
    worker(move || {
        let (nonce, data) = seal_bytes(&key, plaintext.to_vec(), &associated)?;
        Ok(Sealed {
            p_nonce: nonce.into(),
            p_data: data.into(),
        })
    })
    .await
}

pub async fn rv_open(
    key: Arc<[u8]>,
    nonce: Arc<[u8]>,
    data: Arc<[u8]>,
    associated: Arc<[u8]>,
) -> Result<Arc<[u8]>, String> {
    worker(move || open_bytes(&key, &nonce, data.to_vec(), &associated).map(Arc::from)).await
}

#[derive(Clone)]
pub struct SigningKey(Arc<Ed25519KeyPair>);

pub async fn rv_signing_key() -> Result<SigningKey, String> {
    Ed25519KeyPair::generate()
        .map(|key| SigningKey(Arc::new(key)))
        .map_err(|_| "Ed25519 key generation failed".into())
}

pub async fn rv_signing_key_from_seed(seed: Arc<[u8]>) -> Result<SigningKey, String> {
    if seed.len() != 32 {
        return Err("Ed25519 needs a 32-byte seed".into());
    }
    Ed25519KeyPair::from_seed_unchecked(&seed)
        .map(|key| SigningKey(Arc::new(key)))
        .map_err(|_| "invalid Ed25519 seed".into())
}

pub async fn rv_public_key(key: SigningKey) -> Arc<[u8]> {
    Arc::from(key.0.public_key().as_ref())
}

pub async fn rv_sign(key: SigningKey, data: Arc<[u8]>) -> Result<Arc<[u8]>, String> {
    worker(move || {
        key.0
            .try_sign(&data)
            .map(|signature| Arc::from(signature.as_ref()))
            .map_err(|_| "Ed25519 signing failed".into())
    })
    .await
}

pub async fn rv_verify(public_key: Arc<[u8]>, data: Arc<[u8]>, signature: Arc<[u8]>) -> bool {
    worker(move || {
        UnparsedPublicKey::new(&ED25519, public_key)
            .verify(&data, &signature)
            .is_ok()
    })
    .await
}
