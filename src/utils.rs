use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};

use anyhow::{Context, Result, anyhow};

pub fn hash_password(password: String) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let res = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| anyhow!(e.to_string()))
        .context("failed to generate hash password")?;
    Ok(res.to_string())
}

pub fn verify_password(password: impl AsRef<str>, hashed: impl AsRef<str>) -> Result<bool> {
    let password = password.as_ref();
    let hashed = hashed.as_ref();
    let parsed_hash = PasswordHash::new(hashed).map_err(|e| anyhow!(e.to_string()))?;
    let is_valid = Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok();
    Ok(is_valid)
}
