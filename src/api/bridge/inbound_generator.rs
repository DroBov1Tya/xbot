use base64::{engine::general_purpose, Engine};
use image::Luma;
use qrcode::QrCode;
use rand::rngs::StdRng;
use rand::seq::{IndexedRandom, IteratorRandom};
use rand::Rng;
use rand::SeedableRng;
use reqwest::header::{HeaderMap, HeaderValue};
use reqwest::Client;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::error::Error;
use std::io::Cursor;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tracing::{error, info};
use uuid::Uuid;

#[derive(Debug)]
pub struct _InboundData {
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

async fn xray_login(
    client: Arc<Client>,
    username: String,
    password: String,
    webpath: String,
) -> Result<HeaderMap, Box<dyn Error + Send + Sync>> {
    let auth_data = json!({
        "username": username,
        "password": password
    });

    let response = match client
        .post(webpath)
        .json(&auth_data)
        .timeout(Duration::from_secs(5))
        .send()
        .await
    {
        Ok(resp) => resp,
        Err(e) => {
            return Err(format!("🔴 Ошибка при отправке запроса: {}", e).into());
        }
    };

    if !response.status().is_success() {
        return Err(format!("🔴 Сервер вернул статус: {}", response.status()).into());
    }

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
    client: Arc<Client>,
    auth_headers: HeaderMap,
    webpath: &str,
) -> Result<HashMap<String, String>, Box<dyn Error + Send + Sync>> {
    // for (key, value) in auth_headers.iter() {
    //     println!("Header: {:?} = {:?}", key, value);
    // }

    let keygen_response = client.post(webpath).headers(auth_headers).send().await;

    let keygen_response = match keygen_response {
        Ok(response) => response,
        Err(e) => {
            return Err(format!("🔴 Ошибка при отправке запроса: {}", e).into());
        }
    };

    let response_text = keygen_response.text().await?;

    let json_response: Value = serde_json::from_str(&response_text)?;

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

pub async fn create_config(
    hostname: String,
    country: String,
    config_ttl: i64,
    webpath: String,
    username: String,
    password: String,
) -> Result<(String, String), Box<dyn Error + Send + Sync>> {
    let client = match Client::builder().build() {
        Ok(c) => Arc::new(c),
        Err(e) => {
            eprintln!("❌ Не удалось создать HTTP-клиент: {}", e);
            return Err(Box::new(e));
        }
    };

    let auth_headers = xray_login(
        client.clone(),
        username,
        password,
        format!("{}/login", webpath.clone()),
    )
    .await
    .unwrap();

    let rng = Arc::new(Mutex::new(StdRng::from_rng(&mut rand::rng())));

    let remark = string_generator("letter", 8, rng.clone()).await.unwrap();
    let email = string_generator("letter", 8, rng.clone()).await.unwrap();
    let short_ids = random_short_ids(rng.clone()).await;

    let keys = fetch_keys(
        client.clone(),
        auth_headers.clone(),
        &format!("{}/server/getNewX25519Cert", &webpath),
    )
    .await
    .unwrap();

    let client_id = Uuid::new_v4().to_string();
    let port = rand::rng().random_range(1000..65535);
    let network = "tcp".to_string();
    let security = "reality".to_string();
    let pbk = keys["publicKey"].clone();
    let fp = "random".to_string();
    let sni = "web.telegram.org".to_string();
    let sid = short_ids.choose(&mut *rng.lock().await).unwrap();
    let client = format!("{}_{}", email.clone(), country.clone());

    let config = format!(
        "vless://{}@{}:{}/?type={}&security={}&pbk={}&fp={}&sni={}&sid={}#{}-{}",
        client_id, hostname, port, network, security, pbk, fp, sni, sid, remark, client
    );

    let code = QrCode::new(config.as_bytes())?;
    let image = code.render::<Luma<u8>>().build();
    let mut buf = Vec::new();
    image.write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png)?;

    let qr_data = general_purpose::STANDARD.encode(&buf);

    let settings = serde_json::to_string(&json!({
        "clients": [
            {
                "id": client_id,
                "email": format!("{}_{}",email.clone(), country.clone()),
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
    }))?;

    let stream_settings = serde_json::to_string(&json!({
        "network": network,
        "security": security,
        "realitySettings": {
            "dest": "web.telegram.org:443",
            "serverNames": ["web.telegram.org"],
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
    }))?;

    let sniffing = serde_json::to_string(&json!({
        "enabled": true,
        "destOverride": ["http", "tls", "quic", "fakedns"],
        "metadataOnly": false,
        "routeOnly": false
    }))?;

    let data = &json!({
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

    let _ = create_inbound(webpath, auth_headers, data).await;

    Ok((config, qr_data))
}

async fn random_short_ids(rng: Arc<Mutex<StdRng>>) -> Vec<String> {
    let mut rng = rng.lock().await;
    let lengths = vec![2, 4, 6, 8, 10, 12, 14, 16];

    let seq = "0123456789abcdef";

    let short_ids: Vec<String> = lengths
        .into_iter()
        .map(|len| {
            (0..len)
                .map(|_| seq.chars().choose(&mut *rng).unwrap())
                .collect()
        })
        .collect();

    short_ids
}

async fn string_generator(type_: &str, length: usize, rng: Arc<Mutex<StdRng>>) -> Option<String> {
    if length == 0 {
        return None;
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

pub async fn voucher_generator() -> Result<String, Box<dyn Error + Send + Sync>> {
    let rng = Arc::new(Mutex::new(StdRng::from_rng(&mut rand::rng())));
    match string_generator("letdigest", 10, rng).await {
        Some(code) => Ok(code),
        None => Err("Не удалось сгенерировать код ваучера".into()),
    }
}

async fn create_inbound(webpath: String, auth_headers: HeaderMap, data: &Value) {
    let client = Client::new();

    let _response = match client
        .post(&format!("{}/{}", webpath, "panel/api/inbounds/add"))
        .headers(auth_headers)
        .json(&data)
        .timeout(Duration::from_secs(5))
        .send()
        .await
    {
        Ok(response) => {
            info!("✅ Действие: Создание inbound на впн сервере, Результат: запрос прошёл, статус: {}", response.status());
        }
        Err(e) => {
            error!(
                "❌ Действие: Создание inbound на впн сервере, Результат: Ошибка запроса: {:?}",
                e
            );
        }
    };
}
