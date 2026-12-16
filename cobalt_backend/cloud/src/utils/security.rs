use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use rand::{rngs::OsRng, RngCore};
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM, NONCE_LEN};

pub fn hash_password(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| e.to_string())?;
    Ok(hash.to_string())
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, String> {
    if hash.is_empty() {
        return Ok(false);
    }
    let parsed_hash = PasswordHash::new(hash).map_err(|e| e.to_string())?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok())
}

pub fn validate_username(raw: &str) -> Result<String, String> {
    let username = raw.trim();
    if username.len() < 3 || username.len() > 32 {
        return Err("Username must be between 3 and 32 characters".into());
    }
    if !username
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err("Username may only contain letters, numbers, '_' and '-'".into());
    }
    Ok(username.to_string())
}

pub fn validate_password(password: &str) -> Result<(), String> {
    if password.len() < 6 {
        return Err("Password must be at least 6 characters long".into());
    }
    if password.len() > 128 {
        return Err("Password must be at most 128 characters long".into());
    }
    Ok(())
}

/// Encrypts `plaintext` with AES-256-GCM, returning `[nonce (12 bytes) | ciphertext + tag]`.
pub fn encrypt_bytes(key: &[u8; 32], plaintext: &[u8]) -> Result<Vec<u8>, String> {
    let unbound = UnboundKey::new(&AES_256_GCM, key).map_err(|_| "Invalid encryption key")?;
    let sealing_key = LessSafeKey::new(unbound);

    let mut nonce_bytes = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);

    let mut in_out = plaintext.to_vec();
    sealing_key
        .seal_in_place_append_tag(nonce, Aad::empty(), &mut in_out)
        .map_err(|_| "Encryption failed".to_string())?;

    let mut result = Vec::with_capacity(NONCE_LEN + in_out.len());
    result.extend_from_slice(&nonce_bytes);
    result.extend_from_slice(&in_out);
    Ok(result)
}

/// Decrypts data produced by `encrypt_bytes` (`[nonce (12 bytes) | ciphertext + tag]`).
pub fn decrypt_bytes(key: &[u8; 32], data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < NONCE_LEN {
        return Err("Ciphertext too short".into());
    }
    let unbound = UnboundKey::new(&AES_256_GCM, key).map_err(|_| "Invalid encryption key")?;
    let opening_key = LessSafeKey::new(unbound);

    let (nonce_bytes, ciphertext) = data.split_at(NONCE_LEN);
    let nonce = Nonce::try_assume_unique_for_key(nonce_bytes).map_err(|_| "Invalid nonce")?;

    let mut in_out = ciphertext.to_vec();
    let plaintext = opening_key
        .open_in_place(nonce, Aad::empty(), &mut in_out)
        .map_err(|_| "Decryption failed".to_string())?;
    Ok(plaintext.to_vec())
}

pub fn generate_reset_token() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    let mut hex = String::with_capacity(64);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{:02x}", b);
    }
    hex
}

pub fn hash_token(token: &str) -> String {
    blake3::hash(token.as_bytes()).to_hex().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn username_validation_blocks_traversal_and_bad_lengths() {
        assert_eq!(validate_username("  alice_01  ").unwrap(), "alice_01");
        assert!(validate_username("ab").is_err());
        assert!(validate_username("../admin").is_err());
        assert!(validate_username("foo/bar").is_err());
        assert!(validate_username("foo\\bar").is_err());
        assert!(validate_username("bad name").is_err());
    }

    #[test]
    fn password_validation_and_hash_roundtrip() {
        assert!(validate_password("12345").is_err());
        assert!(validate_password("secret1").is_ok());

        let hash = hash_password("secret1").unwrap();
        assert!(verify_password("secret1", &hash).unwrap());
        assert!(!verify_password("wrong", &hash).unwrap());
        assert!(!verify_password("anything", "").unwrap());
    }

    #[test]
    fn encrypt_decrypt_roundtrip_and_tamper_detection() {
        let key = [7u8; 32];
        let pt = b"hello cobalt vault";
        let ct = encrypt_bytes(&key, pt).unwrap();
        assert_ne!(&ct[NONCE_LEN..], pt);
        assert_eq!(decrypt_bytes(&key, &ct).unwrap(), pt);

        let mut tampered = ct.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0xff;
        assert!(decrypt_bytes(&key, &tampered).is_err());
    }

    #[test]
    fn reset_token_hashing_is_deterministic_and_unique() {
        let t1 = generate_reset_token();
        let t2 = generate_reset_token();
        assert_eq!(t1.len(), 64);
        assert_ne!(t1, t2);
        assert_eq!(hash_token(&t1), hash_token(&t1));
        assert_ne!(hash_token(&t1), hash_token(&t2));
    }
}
