use anyhow::Result;
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};

/// The single account this server knows about. Both the name and the
/// password are kept as Argon2 hashes, and both are checked on every
/// attempt so a wrong name costs the same as a wrong password.
pub struct Credentials {
    name_hash: String,
    password_hash: String,
}

impl Credentials {
    pub fn new(name: &str, password: &str) -> Result<Self> {
        Ok(Self {
            name_hash: hash(name)?,
            password_hash: hash(password)?,
        })
    }

    pub fn verify(&self, name: &str, password: &str) -> bool {
        let name_ok = matches_hash(&self.name_hash, name);
        let password_ok = matches_hash(&self.password_hash, password);
        name_ok & password_ok
    }
}

fn hash(secret: &str) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(secret.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|err| anyhow::anyhow!("could not hash credential: {err}"))
}

fn matches_hash(stored: &str, supplied: &str) -> bool {
    match PasswordHash::new(stored) {
        Ok(parsed) => Argon2::default()
            .verify_password(supplied.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}
