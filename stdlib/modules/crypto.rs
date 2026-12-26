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

// The synchronous vault and the async SDK both use the provider above.
// Only the latter schedules workers. Keep secret key storage in AWS-LC.
#[allow(unused, nonstandard_style)]
mod sdk {
    use crate as rustv_modules;
    use rustv_std::prelude::*;

    pub(crate) type rv_ProviderKey = std::sync::Arc<super::Ed25519KeyPair>;

    mod host {
        use super::super::*;
        type Bytes = Arc<[u8]>;

        pub(super) async fn rv_fill_random(count: u64) -> Option<Bytes> {
            worker(move || {
                let mut data = vec![0; count as usize];
                rand::fill(&mut data).ok()?;
                Some(Arc::from(data))
            })
            .await
        }

        pub(super) async fn rv_encrypt(
            key: Bytes, plaintext: Bytes, associated: Bytes,
        ) -> Result<(Bytes, Bytes), String> {
            worker(move || {
                let (nonce, data) = seal_bytes(&key, plaintext.to_vec(), &associated)?;
                Ok((nonce.into(), data.into()))
            })
            .await
        }

        pub(super) async fn rv_decrypt(
            key: Bytes, nonce: Bytes, sealed: Bytes, associated: Bytes,
        ) -> Result<Bytes, String> {
            worker(move || open_bytes(&key, &nonce, sealed.to_vec(), &associated).map(Arc::from))
                .await
        }

        pub(super) async fn rv_keypair(
            seed: Option<Bytes>,
        ) -> Option<(Arc<Ed25519KeyPair>, Bytes)> {
            let key = match seed {
                Some(seed) => Ed25519KeyPair::from_seed_unchecked(&seed).ok()?,
                None => Ed25519KeyPair::generate().ok()?,
            };
            let public = Arc::from(key.public_key().as_ref());
            Some((Arc::new(key), public))
        }

        pub(super) async fn rv_signature(
            key: Arc<Ed25519KeyPair>, data: Bytes,
        ) -> Option<Bytes> {
            worker(move || key.try_sign(&data).ok().map(|s| Arc::from(s.as_ref()))).await
        }

        pub(super) async fn rv_verify_signature(public: Bytes, data: Bytes, proof: Bytes) -> bool {
            worker(move || {
                UnparsedPublicKey::new(&ED25519, public).verify(&data, &proof).is_ok()
            })
            .await
        }
    }

    include!(concat!(env!("RUSTV_CORE_DIR"), "/crypto.rs"));
}

pub type Sealed = sdk::rv_Sealed;
pub type SigningKey = sdk::rv_SigningKey;
pub use sdk::{
    rv_open, rv_public_key, rv_random_bytes, rv_seal, rv_sign, rv_signing_key,
    rv_signing_key_from_seed, rv_verify,
};
pub(super) use sdk::rv_open_aes256_gcm;
