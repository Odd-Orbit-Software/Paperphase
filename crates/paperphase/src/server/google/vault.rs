//! Private authenticated storage; the key travels with workspace backups.
use anyhow::{Context, Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use ring::{
    aead::{self, Aad, LessSafeKey, Nonce, UnboundKey},
    rand::{SecureRandom, SystemRandom},
};
use serde::{Deserialize, Serialize};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};

const AAD: &[u8] = b"paperphase-google-store-v1";
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    schema_version: u32,
    sealed: String,
    nonce: String,
    ciphertext: String,
}
fn key_path(file: &Path) -> PathBuf {
    file.with_extension("key")
}
fn key(file: &Path, create: bool) -> Result<LessSafeKey> {
    let path = key_path(file);
    if create && !path.try_exists()? {
        let mut bytes = [0; 32];
        SystemRandom::new()
            .fill(&mut bytes)
            .map_err(|_| anyhow::anyhow!("Could not create the Google credential key"))?;
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut destination = options.open(&path)?;
        destination.write_all(&bytes)?;
        destination.sync_all()?;
        File::open(path.parent().context("Credential key needs a directory")?)?.sync_all()?;
    }
    let mut bytes = Vec::new();
    File::open(path)
        .context("The private Google credential key is unavailable")?
        .take(33)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() == 32,
        "The private Google credential key is invalid"
    );
    Ok(LessSafeKey::new(
        UnboundKey::new(&aead::CHACHA20_POLY1305, &bytes)
            .map_err(|_| anyhow::anyhow!("The private Google credential key is invalid"))?,
    ))
}
pub(super) fn read(file: &Path) -> Result<super::Saved> {
    let value: serde_json::Value = super::super::read_json(file)?;
    if value.get("sealed").is_none() {
        // Preserve old private-client installations; the next write seals them.
        return serde_json::from_value(value).context("Invalid legacy Google account store");
    }
    let sealed: Envelope = serde_json::from_value(value).context("Invalid Google account store")?;
    ensure!(
        sealed.schema_version == 1 && sealed.sealed == "chacha20poly1305-v1",
        "Unsupported Google credential encryption"
    );
    let nonce: [u8; 12] = STANDARD
        .decode(sealed.nonce)
        .ok()
        .and_then(|bytes| bytes.try_into().ok())
        .context("Invalid Google credential envelope")?;
    let mut bytes = STANDARD
        .decode(sealed.ciphertext)
        .context("Invalid Google credential envelope")?;
    let key = key(file, false)?;
    let plaintext = key
        .open_in_place(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(AAD),
            &mut bytes,
        )
        .map_err(|_| anyhow::anyhow!("Could not decrypt the Google account store"))?;
    serde_json::from_slice(plaintext).context("Invalid decrypted Google account store")
}
pub(super) fn write(file: &Path, saved: &super::Saved) -> Result<()> {
    let key = key(file, true)?;
    let mut nonce = [0; 12];
    SystemRandom::new()
        .fill(&mut nonce)
        .map_err(|_| anyhow::anyhow!("Could not seal Google credentials"))?;
    let mut bytes = serde_json::to_vec(saved)?;
    key.seal_in_place_append_tag(
        Nonce::assume_unique_for_key(nonce),
        Aad::from(AAD),
        &mut bytes,
    )
    .map_err(|_| anyhow::anyhow!("Could not seal Google credentials"))?;
    super::super::persist(
        file,
        &Envelope {
            schema_version: 1,
            sealed: "chacha20poly1305-v1".into(),
            nonce: STANDARD.encode(nonce),
            ciphertext: STANDARD.encode(bytes),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_credentials_are_sealed_and_reopen_with_private_permissions() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("google.json");
        let saved = super::super::Saved {
            config: Some(super::super::tests::config()),
            ..Default::default()
        };
        super::super::super::persist(&file, &saved).unwrap();
        let loaded = read(&file).unwrap();
        write(&file, &loaded).unwrap();
        assert!(
            !std::fs::read_to_string(&file)
                .unwrap()
                .contains("fixture-client-secret")
        );
        assert_eq!(
            read(&file).unwrap().config.unwrap().client_secret,
            "fixture-client-secret"
        );
        #[cfg(unix)]
        for path in [&file, &key_path(&file)] {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        let mut value: serde_json::Value = super::super::super::read_json(&file).unwrap();
        value["ciphertext"] = serde_json::json!(STANDARD.encode([0; 32]));
        super::super::super::persist(&file, &value).unwrap();
        assert!(read(&file).is_err());
    }
}
