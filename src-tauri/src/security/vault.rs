use crate::kernel::data_platform::SecretDataHandle;
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    ChaCha20Poly1305, Key, Nonce,
};
use rand::RngExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::Path;

/// A wrapper struct for sensitive values that redacts its contents
/// in `Debug` and `Display` formatting to prevent accidental leakage in logs.
#[derive(Clone, Serialize, Deserialize)]
pub struct Secret(pub String);

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "********")
    }
}

impl std::fmt::Display for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "********")
    }
}

/// Production key-store providing ChaCha20-Poly1305 at-rest encryption.
pub struct SecretVault {
    handle: SecretDataHandle,
    key: Key,
}

impl SecretVault {
    /// Create a new SecretVault wrapping the SecretDataHandle and using the master key.
    pub fn new(handle: SecretDataHandle, master_key: [u8; 32]) -> Self {
        let key = *Key::from_slice(&master_key);
        Self { handle, key }
    }

    /// Stores a secret in the vault under the given key.
    pub async fn store(&self, key: &str, secret: Secret) -> Result<(), String> {
        let cipher = ChaCha20Poly1305::new(&self.key);

        // Generate a random 12-byte nonce
        let mut nonce_bytes = [0u8; 12];
        rand::rng().fill(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        // Encrypt the plain text bytes
        let ciphertext = cipher
            .encrypt(nonce, secret.0.as_bytes())
            .map_err(|e| format!("Encryption failed: {:?}", e))?;

        // Write ciphertext and nonce to the data platform
        self.handle
            .store_secret(key, &ciphertext, &nonce_bytes)
            .await
    }

    /// Retrieves and decrypts a secret from the vault.
    pub async fn retrieve(&self, key: &str) -> Result<Option<Secret>, String> {
        let cipher = ChaCha20Poly1305::new(&self.key);

        // Fetch ciphertext and nonce from the data platform
        if let Some((ciphertext, nonce_bytes)) = self.handle.retrieve_secret(key).await? {
            let nonce = Nonce::from_slice(&nonce_bytes);

            // Decrypt the ciphertext
            let decrypted_bytes = cipher
                .decrypt(nonce, ciphertext.as_slice())
                .map_err(|e| format!("Decryption failed: {:?}", e))?;

            let plain = String::from_utf8(decrypted_bytes)
                .map_err(|e| format!("Invalid UTF-8 sequence in secret: {:?}", e))?;

            Ok(Some(Secret(plain)))
        } else {
            Ok(None)
        }
    }

    /// Deletes a secret from the vault.
    pub async fn delete(&self, key: &str) -> Result<(), String> {
        self.handle.delete_secret(key).await
    }

    /// Lists all secret keys present in the vault.
    pub async fn list_keys(&self) -> Result<Vec<String>, String> {
        self.handle.list_keys().await
    }

    /// Checks if a secret exists under the given key.
    pub async fn exists(&self, key: &str) -> Result<bool, String> {
        Ok(self.handle.retrieve_secret(key).await?.is_some())
    }

    /// Resolves the 256-bit master key.
    /// 1. Fallback to `AIYRA_MASTER_KEY` environment variable.
    /// 2. Load from `config_dir/aiyra.key`.
    /// 3. Auto-generate `config_dir/aiyra.key` with restricted permissions.
    pub fn resolve_master_key(config_dir: &Path) -> Result<[u8; 32], String> {
        // 1. Env Var fallback
        if let Ok(env_key) = std::env::var("AIYRA_MASTER_KEY") {
            if !env_key.is_empty() {
                let mut hasher = Sha256::new();
                hasher.update(env_key.as_bytes());
                return Ok(hasher.finalize().into());
            }
        }

        // 2. Local file load
        let key_path = config_dir.join("aiyra.key");
        if key_path.exists() {
            let key_bytes = std::fs::read(&key_path)
                .map_err(|e| format!("Failed to read master key file: {}", e))?;
            if key_bytes.len() != 32 {
                return Err("Invalid master key length in file (expected 32 bytes)".to_string());
            }
            let mut key = [0u8; 32];
            key.copy_from_slice(&key_bytes);
            return Ok(key);
        }

        // 3. Generate key and write with restricted permissions
        let mut key = [0u8; 32];
        rand::rng().fill(&mut key);

        if let Some(parent) = key_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create config dir: {}", e))?;
        }

        #[cfg(unix)]
        {
            use std::io::Write;
            use std::os::unix::fs::OpenOptionsExt;
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600) // read/write for owner only
                .open(&key_path)
                .map_err(|e| format!("Failed to create restricted key file: {}", e))?;
            file.write_all(&key)
                .map_err(|e| format!("Failed to write key file: {}", e))?;
        }

        #[cfg(not(unix))]
        {
            std::fs::write(&key_path, &key)
                .map_err(|e| format!("Failed to write key file: {}", e))?;
            restrict_windows_file_permissions(&key_path);
        }

        Ok(key)
    }
}

#[cfg(not(unix))]
fn restrict_windows_file_permissions(path: &Path) {
    if let Some(path_str) = path.to_str() {
        // Disable inheritance and copy permissions
        let _ = std::process::Command::new("icacls")
            .args(&[path_str, "/inheritance:r"])
            .status();
        // Give Administrators group full access
        let _ = std::process::Command::new("icacls")
            .args(&[path_str, "/grant:r", "*S-1-5-32-544:(R,W)"])
            .status();
        // Give current user read/write access
        if let Ok(username) = std::env::var("USERNAME") {
            let _ = std::process::Command::new("icacls")
                .args(&[path_str, "/grant", &format!("{}:(R,W)", username)])
                .status();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::data_platform::DataPlatform;
    use crate::runtime::storage::StorageService;

    #[test]
    fn test_secret_redaction() {
        let secret = Secret("my_super_secret_api_key".to_string());

        let debug_str = format!("{:?}", secret);
        assert_eq!(debug_str, "********");
        assert!(!debug_str.contains("my_super_secret_api_key"));

        let display_str = format!("{}", secret);
        assert_eq!(display_str, "********");
        assert!(!display_str.contains("my_super_secret_api_key"));
    }

    #[tokio::test]
    async fn test_vault_flow() {
        let storage = StorageService::new_test().await;
        let data_platform = DataPlatform::new(storage);
        let secret_handle = data_platform.secret_handle();
        secret_handle.initialize().await.unwrap();

        let master_key = [7u8; 32];
        let vault = SecretVault::new(secret_handle, master_key);

        // Verify key is missing initially
        assert!(!vault.exists("openai_key").await.unwrap());
        assert_eq!(
            vault.retrieve("openai_key").await.unwrap().map(|s| s.0),
            None
        );

        // Store
        vault
            .store("openai_key", Secret("sk-proj-12345".to_string()))
            .await
            .unwrap();

        // Check exists
        assert!(vault.exists("openai_key").await.unwrap());

        // Retrieve
        let retrieved = vault.retrieve("openai_key").await.unwrap().unwrap();
        assert_eq!(retrieved.0, "sk-proj-12345");

        // Verify that the plain text is NOT written to database!
        // We fetch the raw record and ensure it is encrypted.
        let raw = vault
            .handle
            .retrieve_secret("openai_key")
            .await
            .unwrap()
            .unwrap();
        let ciphertext = raw.0;
        let plain_str =
            String::from_utf8(ciphertext).unwrap_or_else(|_| "binary_corrupted".to_string());
        assert_ne!(plain_str, "sk-proj-12345");

        // List keys
        let keys = vault.list_keys().await.unwrap();
        assert_eq!(keys, vec!["openai_key".to_string()]);

        // Delete
        vault.delete("openai_key").await.unwrap();
        assert!(!vault.exists("openai_key").await.unwrap());
    }

    #[test]
    fn test_master_key_env_var_override() {
        let temp_dir = std::env::temp_dir();

        std::env::set_var("AIYRA_MASTER_KEY", "custom_vault_passphrase");
        let derived_key = SecretVault::resolve_master_key(&temp_dir).unwrap();

        // Derivation should be consistent
        let derived_key_2 = SecretVault::resolve_master_key(&temp_dir).unwrap();
        assert_eq!(derived_key, derived_key_2);

        std::env::remove_var("AIYRA_MASTER_KEY");
    }
}
