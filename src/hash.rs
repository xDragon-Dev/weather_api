use argon2::{Argon2, PasswordVerifier, password_hash::PasswordHasher};
use rand::Rng;
use sha2::{Digest, Sha256};

pub async fn pass_hash(password: String) -> Result<String, argon2::password_hash::Error> {
    tokio::task::spawn_blocking(move || {
        let hash = Argon2::default()
            .hash_password(password.as_bytes())?
            .to_string();
        Ok(hash)
    })
    .await
    .unwrap()
}

pub async fn verify_password(
    password: String,
    hash: String,
) -> Result<(), argon2::password_hash::Error> {
    tokio::task::spawn_blocking(move || {
        Argon2::default().verify_password(password.as_bytes(), hash.as_str())
    })
    .await
    .unwrap()
}

pub fn generate_api_key_pair() -> (String, String) {
    let mut random_bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut random_bytes);

    let plain_key = hex::encode(random_bytes);

    let mut hasher = Sha256::new();
    hasher.update(plain_key.as_bytes());
    let key_hash = hex::encode(hasher.finalize());

    (plain_key, key_hash)
}
