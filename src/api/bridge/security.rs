use aes_gcm::aead::{generic_array::GenericArray, Aead};
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use hex;
use sha2::{Digest, Sha256};

use crate::config;

fn derive_key_from_string(key_str: &str) -> [u8; 32] {
    let mut hasher = Sha256::default();
    hasher.update(key_str.as_bytes());
    hasher.finalize().into()
}

fn derive_nonce_from_tgid(tgid: i64) -> [u8; 12] {
    let mut hasher = Sha256::default();
    hasher.update(tgid.to_be_bytes());
    let hash = hasher.finalize();
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&hash[..12]);
    nonce
}

pub fn encrypt_tgid(tgid: i64) -> Option<String> {
    let key_bytes = derive_key_from_string(config::SECRET_KEY);
    let key = GenericArray::from_slice(&key_bytes);
    let cipher = Aes256Gcm::new(key);

    let nonce_bytes = derive_nonce_from_tgid(tgid);
    let nonce = Nonce::from_slice(&nonce_bytes);

    match cipher.encrypt(nonce, tgid.to_be_bytes().as_ref()) {
        Ok(encrypted) => Some(hex::encode(encrypted)),
        Err(e) => {
            eprintln!("Error during encryption: {}", e);
            None
        }
    }
}

// pub fn decrypt_tgid(encrypted_hex: &str, tgid: i64) -> Option<i64> {
//     let key_bytes = derive_key_from_string("SECRET_KEY");
//     let key = GenericArray::from_slice(&key_bytes);
//     let cipher = Aes256Gcm::new(key);

//     let nonce_bytes = derive_nonce_from_tgid(tgid);
//     let nonce = Nonce::from_slice(&nonce_bytes);

//     let encrypted_bytes = match hex::decode(encrypted_hex) {
//         Ok(bytes) => bytes,
//         Err(e) => {
//             eprintln!("Error decoding hex string: {}", e);
//             return None;
//         }
//     };

//     match cipher.decrypt(nonce, encrypted_bytes.as_ref()) {
//         Ok(decrypted_bytes) => {
//             let tgid = i64::from_be_bytes(decrypted_bytes.try_into().unwrap());
//             Some(tgid)
//         }
//         Err(e) => {
//             eprintln!("Error during decryption: {}", e);
//             None
//         }
//     }
// }
