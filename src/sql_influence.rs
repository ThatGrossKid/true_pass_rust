use mysql::*;
use mysql::prelude::*;
use std::env;
use dotenvy::dotenv;
use urlencoding::encode;
use aes::Aes128;
use aes::cipher::{BlockCipherDecrypt, KeyInit, Array};

#[derive(Debug, PartialEq, Eq)]

pub struct PWEntry {
    entry_id: i32,
    pub website: String,
    pub username: String,
    pub password: Vec<u8>,
}

pub fn connect_to_database() -> std::result::Result<Vec<PWEntry>, Box<dyn std::error::Error>> {
    dotenv().ok();
    let db_host = env::var("DB_HOST").unwrap();
    let db_passkey = env::var("DB_PASSKEY").unwrap();
    let db_user = env::var("DB_USER").unwrap();
    let db_name = env::var("DB_NAME").unwrap();
    let db_port = env::var("DB_PORT").unwrap();
    let encoded_password = encode(&db_passkey);
    let url = format!(
        "mysql://{}:{}@{}:{}/{}",
        db_user, encoded_password, db_host, db_port, db_name
    );

    println!("{}", url);
    let pool = Pool::new(url.as_str())?;
    let mut conn = pool.get_conn()?;

    let entries = conn.query_map(
        "SELECT * FROM password_table",
        |(entry_id, website, username, password)| PWEntry { entry_id, website, username, password },
    )?;

    //for entry in &select_statement {
    //    let plaintext = mysql_aes_decrypt(&entry.password, secret_key.as_bytes());
    //    let password = String::from_utf8(plaintext).unwrap();
    //    println!("{} {} {}", entry.website, entry.username, password);
    //}
    //println!("Yay!");

    Ok(entries)
}

fn mysql_fold_key(key_str: &[u8]) -> [u8; 16] {
    let mut real_key = [0u8; 16];
    for (i, &b) in key_str.iter().enumerate() {
        real_key[i % 16] ^= b;
    }
    real_key
}

pub fn mysql_aes_decrypt(ciphertext: &[u8], key_str: &[u8]) -> Vec<u8> {
    let key_bytes = mysql_fold_key(key_str);
    let key_array = Array::<u8, _>::from(key_bytes);
    let cipher = Aes128::new(&key_array);

    let mut plaintext = Vec::with_capacity(ciphertext.len());
    for chunk in ciphertext.chunks(16) {
        let mut block: Array<u8, _> = Array::try_from(chunk).expect("chunk is not 16 bytes");
        cipher.decrypt_block(&mut block);
        plaintext.extend_from_slice(&block);
    }

    // MySQL uses PKCS7-style padding — strip it
    if let Some(&pad_len) = plaintext.last() {
        let pad_len = pad_len as usize;
        if pad_len > 0 && pad_len <= 16 && pad_len <= plaintext.len() {
            plaintext.truncate(plaintext.len() - pad_len);
        }
    }

    plaintext
}