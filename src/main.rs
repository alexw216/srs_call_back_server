use actix_web::{web, App, HttpServer, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use md5::{Md5, Digest};
use std::time::{SystemTime, UNIX_EPOCH};
use log::{info, warn};
use env_logger;
use env_logger::Env;

const SALT: &str = "Put your salt string here";

#[derive(Debug, Serialize, Deserialize)]
struct CallbackRequest {
    action: String,
    client_id: String,
    ip: String,
    vhost: String,
    app: String,
    stream: String,
    param: String,
    server_id: String,
    stream_url: String,
    stream_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct TokenRequest {
    expire: u64,
    stream: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct TokenResponse {
    token: String,
    expire: u64,
    time: u64,
}

#[derive(Debug, Serialize, Deserialize)]
struct CallbackResponse {
    code: i32,
    msg: String,
}

fn generate_md5_token(time: u64, stream: &str, expire: u64) -> String {
    let mut hasher = Md5::new();
    let data = format!("{}{}{}{}", time, stream, expire, SALT);
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}


async fn handle_on_publish(info: web::Json<CallbackRequest>) -> impl Responder {
    info!("Handling on_publish callback: {:?}", info);

    // Remove leading '?' from param
    let param_str = info.param.trim_start_matches('?');

    // Extract token, time, and expire from param
    let params: Vec<&str> = param_str.split('&').collect();
    let token = params.iter().find(|&&p| p.starts_with("token=")).unwrap_or(&"").replace("token=", "");
    let time = params.iter().find(|&&p| p.starts_with("time=")).unwrap_or(&"").replace("time=", "").parse::<u64>().unwrap_or(0);
    let expire = params.iter().find(|&&p| p.starts_with("expire=")).unwrap_or(&"").replace("expire=", "").parse::<u64>().unwrap_or(0);

    println!("time:{}", time);
    println!("stream:{}", info.stream);
    println!("expire:{}", expire);

    // Generate expected token
    let expected_token = generate_md5_token(time, &info.stream, expire);

    println!("expected token: {}", expected_token);
    if token == expected_token {
        info!("Token is valid");
        let response = CallbackResponse {
            code: 0,
            msg: "OK".to_string(),
        };
        HttpResponse::Ok().json(response)
    } else {
        warn!("Token is invalid");
        let response = CallbackResponse {
            code: 1,
            msg: "Invalid token".to_string(),
        };
        HttpResponse::Forbidden().json(response)
    }
}

async fn handle_on_play(info: web::Json<CallbackRequest>) -> impl Responder {
    info!("Handling on_play callback: {:?}", info);

    // Remove leading '?' from param
    let param_str = info.param.trim_start_matches('?');

    // Extract token, time, and expire from param
    let params: Vec<&str> = param_str.split('&').collect();
    let token = params.iter().find(|&&p| p.starts_with("token=")).unwrap_or(&"").replace("token=", "");
    let time = params.iter().find(|&&p| p.starts_with("time=")).unwrap_or(&"").replace("time=", "").parse::<u64>().unwrap_or(0);
    let expire = params.iter().find(|&&p| p.starts_with("expire=")).unwrap_or(&"").replace("expire=", "").parse::<u64>().unwrap_or(0);

    println!("time:{}", time);
    println!("stream:{}", info.stream);
    println!("expire:{}", expire);

    let current_time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();

    if expire < current_time {
        warn!("Token is invalid");
        let response = CallbackResponse {
            code: 1,
            msg: "Invalid token".to_string(),
        };
        return HttpResponse::Forbidden().json(response);
    }

    // Generate expected token
    let expected_token = generate_md5_token(time, &info.stream, expire);

    println!("expected token: {}", expected_token);
    if token == expected_token {
        info!("Token is valid");
        let response = CallbackResponse {
            code: 0,
            msg: "OK".to_string(),
        };
        HttpResponse::Ok().json(response)
    } else {
        warn!("Token is invalid");
        let response = CallbackResponse {
            code: 1,
            msg: "Invalid token".to_string(),
        };
        HttpResponse::Forbidden().json(response)
    }
}


async fn generate_token(info: web::Query<TokenRequest>) -> impl Responder {
    let current_time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    let expire = current_time + info.expire; // Token valid for the specified duration
    let token = generate_md5_token(current_time, &info.stream, expire);

    let response = TokenResponse {
        token,
        expire,
        time: current_time,
    };

    HttpResponse::Ok().json(response)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init(); 
    HttpServer::new(|| {
        App::new()
            .route("/api/v1/streams", web::post().to(handle_on_publish))
            .route("/api/v1/sessions", web::post().to(handle_on_play))
            .route("/api/v1/generate_token", web::get().to(generate_token))
    })
    .bind("0.0.0.0:8081")?
    .run()
    .await
}

