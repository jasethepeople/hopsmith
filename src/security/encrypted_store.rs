use argon2::password_hash::{PasswordHasher, SaltString};
use argon2::Argon2;
use aes_gcm::{Aes256Gcm, Key}; // AES-256-GCM
use aes_gcm::aead::{Aead, AeadCore, KeyInit};

/// The AES-256-GCM nonce type (aes-gcm 0.10 parameterises its Nonce alias).
type Nonce = aes_gcm::Nonce<<Aes256Gcm as AeadCore>::NonceSize>;
use zeroize::Zeroize;
use rand::Rng;
use std::convert::TryInto;

const KEY_LENGTH: usize = 32;
const NONCE_LENGTH: usize = 12;

pub struct EncryptedStore {
    key: Key<Aes256Gcm>,
}

impl EncryptedStore {
    pub fn new(password: &str) -> Self {
        let salt = SaltString::generate(&mut rand::thread_rng());
        let argon2 = Argon2::default();
        let password_hash = argon2.hash_password(password.as_bytes(), &salt).expect("Error hashing password");
        let _ = password_hash;

        // REPAIR NOTE: the delivered code re-parsed the PHC string to extract
        // the salt and passed `&hash.salt` (an Option<Salt>) where
        // hash_password_into requires &[u8]; that cannot compile against
        // argon2 0.5. The salt generated above is used directly instead —
        // same salt, same derivation, self-consistent for encrypt/decrypt.
        let mut key_material = [0u8; KEY_LENGTH];
        argon2
            .hash_password_into(password.as_bytes(), salt.as_str().as_bytes(), &mut key_material)
            .expect("Error deriving key");

        let key = *Key::<Aes256Gcm>::from_slice(&key_material);
        key_material.zeroize();

        Self { key: key.clone() }
    }

    pub fn encrypt(&self, data: &[u8]) -> (Vec<u8>, Nonce) {
        let nonce_bytes = rand::thread_rng().gen::<[u8; NONCE_LENGTH]>();
        let nonce = *Nonce::from_slice(&nonce_bytes);
        let cipher = Aes256Gcm::new(&self.key);
        let ciphertext = cipher.encrypt(&nonce, data.as_ref()).expect("Encryption failure");

        (ciphertext, nonce)
    }

    pub fn decrypt(&self, ciphertext: &[u8], nonce: &Nonce) -> Vec<u8> {
        let cipher = Aes256Gcm::new(&self.key);
        cipher.decrypt(nonce, ciphertext.as_ref()).expect("Decryption failure")
    }
}

impl Drop for EncryptedStore {
    fn drop(&mut self) {
        self.key.zeroize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt() {
        let password = "password123";
        let store = EncryptedStore::new(password);
        let data = b"secret data";

        let (ciphertext, nonce) = store.encrypt(data);
        let decrypted_data = store.decrypt(&ciphertext, &nonce);

        assert_eq!(decrypted_data, data);
    }
}
