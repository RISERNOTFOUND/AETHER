use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use argon2::Argon2;
use rand::{rngs::OsRng, RngCore, seq::SliceRandom};
use serde::{Deserialize, Serialize};
use url::Url;
use zeroize::Zeroize;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordOptions {
    pub length: usize,
    pub uppercase: bool,
    pub lowercase: bool,
    pub numbers: bool,
    pub symbols: bool,
    pub exclude_ambiguous: bool,
}

impl Default for PasswordOptions {
    fn default() -> Self {
        Self {
            length: 20,
            uppercase: true,
            lowercase: true,
            numbers: true,
            symbols: true,
            exclude_ambiguous: true,
        }
    }
}

pub fn generate_password(opts: &PasswordOptions) -> Result<String, String> {
    let mut charset = String::new();
    let upper = if opts.exclude_ambiguous { "ABCDEFGHJKLMNPQRSTUVWXYZ" } else { "ABCDEFGHIJKLMNOPQRSTUVWXYZ" };
    let lower = if opts.exclude_ambiguous { "abcdefghijkmnopqrstuvwxyz" } else { "abcdefghijklmnopqrstuvwxyz" };
    let nums = if opts.exclude_ambiguous { "23456789" } else { "0123456789" };
    let syms = "!@#$%^&*()-_=+[]{};:,.<>?";

    if opts.uppercase { charset.push_str(upper); }
    if opts.lowercase { charset.push_str(lower); }
    if opts.numbers { charset.push_str(nums); }
    if opts.symbols { charset.push_str(syms); }

    if charset.is_empty() || opts.length == 0 {
        return Err("Invalid password options".to_string());
    }

    let chars: Vec<char> = charset.chars().collect();
    let mut out = String::with_capacity(opts.length);
    for _ in 0..opts.length {
        if let Some(&c) = chars.choose(&mut OsRng) {
            out.push(c);
        }
    }
    Ok(out)
}

pub fn estimate_strength(pw: &str) -> &'static str {
    let len = pw.len();
    let has_upper = pw.chars().any(|c| c.is_ascii_uppercase());
    let has_lower = pw.chars().any(|c| c.is_ascii_lowercase());
    let has_num = pw.chars().any(|c| c.is_ascii_digit());
    let has_sym = pw.chars().any(|c| !c.is_alphanumeric());
    let classes = [has_upper, has_lower, has_num, has_sym].iter().filter(|&&b| b).count();

    if len >= 16 && classes >= 3 {
        "Strong"
    } else if len >= 12 && classes >= 2 {
        "Moderate"
    } else {
        "Weak"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordAnalysis {
    pub length: usize,
    pub has_uppercase: bool,
    pub has_lowercase: bool,
    pub has_numbers: bool,
    pub has_symbols: bool,
    pub estimated_entropy_bits: f64,
    pub strength: String,
    pub warnings: Vec<String>,
}

/// Local-only analysis. This deliberately does not claim crack-time certainty
/// and never performs a network breach lookup.
pub fn analyze_password(pw: &str) -> PasswordAnalysis {
    let has_uppercase = pw.chars().any(|c| c.is_ascii_uppercase());
    let has_lowercase = pw.chars().any(|c| c.is_ascii_lowercase());
    let has_numbers = pw.chars().any(|c| c.is_ascii_digit());
    let has_symbols = pw.chars().any(|c| !c.is_alphanumeric());
    let alphabet = [
        (has_uppercase, 26usize),
        (has_lowercase, 26usize),
        (has_numbers, 10usize),
        (has_symbols, 33usize),
    ].into_iter().filter_map(|(on, size)| on.then_some(size)).sum::<usize>();
    let entropy = if alphabet > 1 { (pw.chars().count() as f64) * (alphabet as f64).log2() } else { 0.0 };
    let mut warnings = Vec::new();
    let lower = pw.to_ascii_lowercase();
    if pw.chars().count() < 12 { warnings.push("Use at least 12 characters.".into()); }
    if lower.chars().collect::<Vec<_>>().windows(3).any(|w| w[0] == w[1] && w[1] == w[2]) { warnings.push("Avoid repeated characters.".into()); }
    if lower.contains("password") || lower.contains("qwerty") || lower.contains("1234") { warnings.push("Contains a common password pattern.".into()); }
    PasswordAnalysis {
        length: pw.chars().count(), has_uppercase, has_lowercase, has_numbers, has_symbols,
        estimated_entropy_bits: entropy, strength: estimate_strength(pw).into(), warnings,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultEntrySummary {
    pub id: String,
    pub title: String,
    pub origin: String,
    pub username: String,
    pub notes: String,
    pub favorite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultEntry {
    pub id: String,
    pub title: String,
    pub origin: String,
    pub username: String,
    pub password: String,
    pub notes: String,
    pub favorite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedVaultBlob {
    pub salt: [u8; 16],
    pub nonce: [u8; 12],
    pub ciphertext: Vec<u8>,
}

pub struct Vault {
    key: Option<[u8; 32]>,
    entries: Vec<VaultEntry>,
}

impl Default for Vault {
    fn default() -> Self {
        Self::new()
    }
}

impl Vault {
    pub fn new() -> Self {
        Self {
            key: None,
            entries: Vec::new(),
        }
    }

    pub fn is_unlocked(&self) -> bool {
        self.key.is_some()
    }

    pub fn lock(&mut self) {
        if let Some(mut k) = self.key.take() {
            k.zeroize();
        }
        self.entries.clear();
    }

    pub fn derive_key(master_password: &str, salt: &[u8; 16]) -> Result<[u8; 32], String> {
        let mut key = [0u8; 32];
        Argon2::default()
            .hash_password_into(master_password.as_bytes(), salt, &mut key)
            .map_err(|e| format!("Key derivation failed: {e}"))?;
        Ok(key)
    }

    pub fn unlock_new(&mut self, master_password: &str) -> Result<(), String> {
        let mut salt = [0u8; 16];
        OsRng.fill_bytes(&mut salt);
        let key = Self::derive_key(master_password, &salt)?;
        self.key = Some(key);
        Ok(())
    }

    pub fn encrypt_blob(&self, master_password: &str) -> Result<EncryptedVaultBlob, String> {
        let mut salt = [0u8; 16];
        OsRng.fill_bytes(&mut salt);
        let mut key = Self::derive_key(master_password, &salt)?;
        let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| format!("Cipher error: {e}"))?;
        key.zeroize();

        let mut nonce_bytes = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        let plaintext = serde_json::to_vec(&self.entries).map_err(|e| e.to_string())?;
        let ciphertext = cipher
            .encrypt(nonce, plaintext.as_ref())
            .map_err(|_| "Encryption failed".to_string())?;

        Ok(EncryptedVaultBlob {
            salt,
            nonce: nonce_bytes,
            ciphertext,
        })
    }

    pub fn unlock_from_blob(&mut self, master_password: &str, blob: &EncryptedVaultBlob) -> Result<(), String> {
        let key = Self::derive_key(master_password, &blob.salt)?;
        let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| format!("Cipher error: {e}"))?;
        let nonce = Nonce::from_slice(&blob.nonce);
        let plaintext = cipher
            .decrypt(nonce, blob.ciphertext.as_ref())
            .map_err(|_| "Invalid master password or corrupted vault".to_string())?;
        let entries: Vec<VaultEntry> = serde_json::from_slice(&plaintext).map_err(|e| e.to_string())?;
        self.key = Some(key);
        self.entries = entries;
        Ok(())
    }

    pub fn add_entry(&mut self, entry: VaultEntry) -> Result<(), String> {
        if !self.is_unlocked() {
            return Err("Vault is locked".to_string());
        }
        self.entries.push(entry);
        Ok(())
    }

    /// Returns entry metadata without plaintext passwords.
    pub fn list_entries(&self) -> Result<Vec<VaultEntrySummary>, String> {
        if !self.is_unlocked() {
            return Err("Vault is locked".to_string());
        }
        Ok(self
            .entries
            .iter()
            .map(|e| VaultEntrySummary {
                id: e.id.clone(),
                title: e.title.clone(),
                origin: e.origin.clone(),
                username: e.username.clone(),
                notes: e.notes.clone(),
                favorite: e.favorite,
            })
            .collect())
    }

    pub fn update_entry(&mut self, updated: VaultEntry) -> Result<(), String> {
        if !self.is_unlocked() {
            return Err("Vault is locked".to_string());
        }
        let Some(existing) = self.entries.iter_mut().find(|e| e.id == updated.id) else {
            return Err("Vault entry not found".to_string());
        };
        *existing = updated;
        Ok(())
    }

    pub fn delete_entry(&mut self, id: &str) -> Result<bool, String> {
        if !self.is_unlocked() {
            return Err("Vault is locked".to_string());
        }
        let before = self.entries.len();
        self.entries.retain(|e| e.id != id);
        Ok(self.entries.len() != before)
    }

    /// Returns groups of entry IDs that share an identical password (without exposing the password).
    pub fn find_reused_passwords(&self) -> Result<Vec<Vec<String>>, String> {
        if !self.is_unlocked() {
            return Err("Vault is locked".to_string());
        }
        let mut by_pw: std::collections::HashMap<&str, Vec<String>> = std::collections::HashMap::new();
        for e in &self.entries {
            if !e.password.is_empty() {
                by_pw.entry(e.password.as_str()).or_default().push(e.id.clone());
            }
        }
        Ok(by_pw.into_values().filter(|ids| ids.len() > 1).collect())
    }

    /// Strict origin-matched lookup for user-approved autofill.
    pub fn match_origin(&self, page_url: &str) -> Vec<&VaultEntry> {
        if !self.is_unlocked() {
            return Vec::new();
        }
        let Ok(parsed) = Url::parse(page_url) else {
            return Vec::new();
        };
        let target_origin = parsed.origin().ascii_serialization();
        self.entries
            .iter()
            .filter(|e| {
                Url::parse(&e.origin)
                    .map(|u| u.origin().ascii_serialization() == target_origin)
                    .unwrap_or(false)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_generation_and_strength() {
        let pw = generate_password(&PasswordOptions::default()).unwrap();
        assert_eq!(pw.len(), 20);
        assert_eq!(estimate_strength(&pw), "Strong");
        assert_eq!(estimate_strength("abc"), "Weak");
        assert!(analyze_password("Correct-Horse-77!").estimated_entropy_bits > 60.0);
        assert!(!analyze_password("password123").warnings.is_empty());
    }

    #[test]
    fn test_vault_encrypt_decrypt_and_wrong_password() {
        let mut vault = Vault::new();
        vault.unlock_new("correct-horse-battery-staple").unwrap();
        vault
            .add_entry(VaultEntry {
                id: "1".into(),
                title: "Example".into(),
                origin: "https://example.com/login".into(),
                username: "alice".into(),
                password: "secret".into(),
                notes: "".into(),
                favorite: true,
            })
            .unwrap();

        let blob = vault.encrypt_blob("correct-horse-battery-staple").unwrap();
        vault.lock();
        assert!(!vault.is_unlocked());

        assert!(vault.unlock_from_blob("wrong-password", &blob).is_err());
        vault.unlock_from_blob("correct-horse-battery-staple", &blob).unwrap();
        assert_eq!(vault.match_origin("https://example.com/account").len(), 1);
        assert_eq!(vault.match_origin("https://evil.com/login").len(), 0);
    }
}
