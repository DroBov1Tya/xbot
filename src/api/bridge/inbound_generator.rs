use rand::{seq::{IndexedRandom, IteratorRandom, SliceRandom}, thread_rng, Rng};
use qrcode::{QrCode, Version, EcLevel};
use base64::{engine::general_purpose, Engine};
use std::collections::HashMap;

#[derive(Debug)]
pub struct InboundData {
    pub client_id: String,
    pub hostname: String,
    pub port: String,
    pub network: String,
    pub security: String,
    pub public_key: String,
    pub fingerprint: String,
    pub short_ids: Vec<String>,
    pub remark: String,
    pub email: String,
}

async fn create_config(inbound_data: InboundData) -> Result<(String, String), String> {
    let mut rng = rand::rng();
    
    let client_id = &inbound_data.client_id;
    let ip = &inbound_data.hostname;
    let port = &inbound_data.port;
    let network = &inbound_data.network;
    let security = &inbound_data.security;
    let pbk = &inbound_data.public_key;
    let fp = &inbound_data.fingerprint;
    let sni = "yahoo.com";
    let sid = inbound_data.short_ids.choose(&mut rng).unwrap();
    let remark = &inbound_data.remark;
    let client = &inbound_data.email;

    let config = format!(
        "vless://{}@{}:{}/?type={}&security={}&pbk={}&fp={}&sni={}&sid={}#{}-{}",
        client_id, ip, port, network, security, pbk, fp, sni, sid, remark, client
    );

    // Генерация QR-кода
    let code = QrCode::new(config.as_bytes()).unwrap();
    let image = code.render::<char>().dark_color('#').light_color(' ').build();
    
    let qr_filename = format!("./qr_code/{}.txt", client);
    std::fs::write(&qr_filename, &image).map_err(|e| format!("Failed to save QR: {}", e))?;

    // Сохранение QR в base64
    let qr_data = general_purpose::STANDARD.encode(image);

    Ok((config, qr_data))
}

async fn random_short_ids() -> Vec<String> {
    let mut rng = rand::rng();
    let lengths = vec![2, 4, 6, 8, 10, 12, 14, 16];
    
    let seq = "0123456789abcdef";
    
    let short_ids: Vec<String> = lengths.into_iter().map(|len| {
        (0..len)
            .map(|_| seq.chars().choose(&mut rng).unwrap())
            .collect()
    }).collect();

    short_ids
}

async fn string_generator(type_: &str, length: usize) -> Option<String> {
    if length == 0 {
        return None; // Защита от неправильной длины
    }

    let charset = match type_ {
        "letter" => "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ",
        "letdigest" => "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
        _ => return None,
    };

    let mut rng = thread_rng();
    let charset: Vec<char> = charset.chars().collect(); // Преобразуем строку в вектор символов

    // Генерируем строку случайных символов
    let generated_string: String = (0..length)
        .map(|_| *charset.choose(&mut rng).unwrap()) // Выбираем случайный символ из charset
        .collect();

    Some(generated_string)
}

async fn voucher_generator() -> String {
    string_generator("letdigest", 10).await.unwrap_or_else(|| "default_voucher".to_string())
}