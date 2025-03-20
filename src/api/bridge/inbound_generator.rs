use base64::{engine::general_purpose, Engine};
use qrcode::{QrCode, EcLevel, Version};
use rand::rngs::ThreadRng;
use rand::seq::{IndexedRandom, IteratorRandom};
use rand::{seq::SliceRandom, rng, Rng};
use reqwest::header::{HeaderMap, HeaderValue};
use serde_json::{json, Value};
use tokio::sync::Mutex;
use tracing::{info, error};
use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::sync::Arc;
use reqwest::Client;
use uuid::Uuid;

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

async fn xray_login(username: String, password: String, webpath: String) -> Result<HeaderMap, Box<dyn Error + Send + Sync>> {
    let client = Client::new();

    let auth_data = json!({
        "username": username,
        "password": password
    });

    let response = client
        .post(&format!("{}/login", webpath))
        .json(&auth_data)
        .send()
        .await?;

    let headers = response.headers();
    let mut header_map = HeaderMap::new();

    if let Some(cookie) = headers.get("set-cookie") {
        header_map.insert("Cookie", cookie.clone());
    }

    header_map.insert("Accept", HeaderValue::from_static("application/json"));
    header_map.insert("Content-Type", HeaderValue::from_static("application/json"));

    Ok(header_map)
}

async fn fetch_keys(
    auth_headers: HeaderMap,
    webpath: &str
) -> Result<HashMap<String, String>, Box<dyn std::error::Error>> {
    let client = Client::new();

    let keygen_response = client
        .post(webpath)
        .headers(auth_headers)
        .send()
        .await?;

    let json_response: Value = keygen_response.json().await?;

    if let Some(obj) = json_response.get("obj").and_then(Value::as_object) {
        let keys: HashMap<String, String> = obj
            .iter()
            .map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string()))
            .collect();
        Ok(keys)
    } else {
        Err("Field 'obj' not found or is not an object.".into())
    }
}


pub async fn create_config(hostname: String, config_ttl: i64, webpath: String, username: String, password: String) -> Result<(String, String), Box<dyn Error + Send + Sync>> {
    let mut rng = rng();

    // Получаем заголовки с куками после логина
    let auth_headers = xray_login(username, password, webpath.clone()).await.unwrap();

    // Шаг 1: Генерация случайных данных
    let rng = Arc::new(Mutex::new(rand::rng()));

    // Генерация случайных данных
    let remark = string_generator("letter", 8, rng.clone()).await.unwrap();
    let email = string_generator("letter", 8, rng.clone()).await.unwrap();
    let short_ids = random_short_ids(rng.clone()).await;

    let keys = fetch_keys(auth_headers.clone(), &webpath).await.unwrap();

    // Генерация уникальных идентификаторов и других данных
    let client_id = Uuid::new_v4().to_string();
    let port = rand::rng().random_range(1000..65535);
    let network = "tcp".to_string();
    let security = "reality".to_string();
    let pbk = keys["publicKey"].clone();
    let fp = "random".to_string();
    let sni = "yahoo.com".to_string();
    let sid = short_ids.choose(&mut *rng.lock().await).unwrap();
    let client = email.clone();

    // Формирование конфигурации
    let config = format!(
        "vless://{}@{}:{}/?type={}&security={}&pbk={}&fp={}&sni={}&sid={}#{}-{}",
        client_id, hostname, port, network, security, pbk, fp, sni, sid, remark, client
    );

    // Генерация QR-кода
    let code = QrCode::new(config.as_bytes())?;
    let image = code.render::<char>().dark_color('#').light_color(' ').build();

    let image_bytes = image.into_bytes();

    // Закодировать полученные байты в base64 с использованием general_purpose
    let qr_data = general_purpose::STANDARD.encode(image_bytes);

    // Формируем и отправляем данные на сервер
    let settings = json!({
        "clients": [
            {
                "id": client_id,
                "email": email,
                "limitIp": 0,
                "totalGB": 0,
                "expiryTime": config_ttl,
                "enable": true,
                "tgId": "",
                "subId": short_ids.choose(&mut *rng.lock().await).unwrap(),
                "reset": 0
            }
        ],
        "decryption": "none",
        "fallbacks": []
    });

    let stream_settings = json!({
        "network": network,
        "security": security,
        "realitySettings": {
            "dest": "yahoo.com:443",
            "serverNames": ["yahoo.com", "www.yahoo.com"],
            "privateKey": keys["privateKey"],
            "shortIds": short_ids,
            "settings": {
                "fingerprint": fp,
                "publicKey": pbk,
                "spiderX": "/"
            }
        },
        "tcpSettings": {
            "acceptProxyProtocol": false,
            "header": {
                "type": "none"
            }
        }
    });

    let sniffing = json!({
        "enabled": true,
        "destOverride": ["http", "tls", "quic", "fakedns"],
        "metadataOnly": false,
        "routeOnly": false
    });

    let data = json!({
        "up": 0,
        "down": 0,
        "total": 0,
        "remark": remark,
        "enable": true,
        "expiryTime": 0,
        "listen": "",
        "port": port,
        "protocol": "vless",
        "settings": settings,
        "streamSettings": stream_settings,
        "sniffing": sniffing
    });

    let client = Client::new();

    let response = client
        .post(&format!("{}/{}", webpath, "add_inbound"))
        .headers(auth_headers)
        .json(&data)
        .send()
        .await?;

    // Логирование статуса ответа
    println!("Запрос добавления inbound завершён с кодом: {}", response.status());

    // Проверка на ошибки
    response.error_for_status_ref()?;

    Ok((config, qr_data))
}

async fn random_short_ids(rng: Arc<Mutex<ThreadRng>>) -> Vec<String> {
    let mut rng = rng.lock().await;
    let lengths = vec![2, 4, 6, 8, 10, 12, 14, 16];

    let seq = "0123456789abcdef";

    let short_ids: Vec<String> = lengths
        .into_iter()
        .map(|len| {
            (0..len)
                .map(|_| seq.chars().choose(&mut *rng).unwrap()) // Здесь `&mut *rng` исправляет ошибку
                .collect()
        })
        .collect();

    short_ids
}

async fn string_generator(type_: &str, length: usize, rng: Arc<Mutex<ThreadRng>>) -> Option<String> {
    if length == 0 {
        return None; // Защита от неправильной длины
    }

    let charset = match type_ {
        "letter" => "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ",
        "letdigest" => "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
        _ => return None,
    };

    let mut rng = rng.lock().await; // Потокобезопасный доступ
    let charset: Vec<char> = charset.chars().collect();

    let generated_string: String = (0..length)
        .map(|_| *charset.choose(&mut rng).unwrap())
        .collect();

    Some(generated_string)
}

// async fn voucher_generator() -> String {
//     string_generator("letdigest", 10)
//         .await
//         .unwrap_or_else(|| "default_voucher".to_string())
// }
