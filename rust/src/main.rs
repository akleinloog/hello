/*
Copyright © 2025 Arnoud Kleinloog

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
*/

use actix_web::{web, App, HttpRequest, HttpResponse, HttpServer};
use clap::{Parser, Subcommand};
use log::{info, error};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Parser)]
#[command(name = "hello-rust")]
#[command(about = "A simple HTTP Server in Rust", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Starts the HTTP Server
    Serve {
        /// Port number for the main server
        #[arg(short, long, default_value = "80", env = "PORT")]
        port: u16,

        /// Greeting text
        #[arg(short, long, default_value = "Hello", env = "GREETING")]
        greeting: String,
    },
    /// Gets a hello from the HTTP Server
    Get {
        /// Port number to connect to
        #[arg(short, long, default_value = "80")]
        port: u16,
    },
}

#[derive(Clone)]
struct AppState {
    request_nr: Arc<AtomicU64>,
    hostname: String,
    greeting: String,
    is_alive: Arc<AtomicBool>,
    is_ready: Arc<AtomicBool>,
}

async fn hello(req: HttpRequest, state: web::Data<AppState>) -> HttpResponse {
    let counter = state.request_nr.fetch_add(1, Ordering::SeqCst) + 1;
    let path = req.path();
    let method = req.method();

    let message = format!(
        "Rust {} {} from {} on {} .{}\n",
        state.greeting,
        counter,
        state.hostname,
        method,
        path
    );

    info!("{}", message.trim());
    HttpResponse::Ok()
        .content_type("text/plain")
        .body(message)
}

async fn alive_check(state: web::Data<AppState>) -> HttpResponse {
    if state.is_alive.load(Ordering::SeqCst) {
        info!("Liveness Check: Alive on {}", state.hostname);
        HttpResponse::Ok().finish()
    } else {
        info!("Liveness Check: Not Alive on {}", state.hostname);
        HttpResponse::Conflict().finish()
    }
}

async fn ready_check(state: web::Data<AppState>) -> HttpResponse {
    if state.is_ready.load(Ordering::SeqCst) {
        info!("Readiness Check: Ready on {}", state.hostname);
        HttpResponse::Ok().finish()
    } else {
        info!("Readiness Check: Not Ready on {}", state.hostname);
        HttpResponse::Conflict().finish()
    }
}

async fn toggle_alive(state: web::Data<AppState>) -> HttpResponse {
    info!("Toggle Liveness Check on {}", state.hostname);
    state.is_alive.fetch_xor(true, Ordering::SeqCst);
    HttpResponse::Ok().finish()
}

async fn toggle_ready(state: web::Data<AppState>) -> HttpResponse {
    info!("Toggle Readiness Check on {}", state.hostname);
    state.is_ready.fetch_xor(true, Ordering::SeqCst);
    HttpResponse::Ok().finish()
}

#[actix_web::main]
async fn serve(port: u16, greeting: String) -> std::io::Result<()> {
    env_logger::init();

    let hostname = hostname::get()
        .unwrap_or_else(|_| std::ffi::OsString::from("unknown"))
        .to_string_lossy()
        .to_string();

    info!("Starting {} Server on {} port {}", greeting, hostname, port);

    let state = web::Data::new(AppState {
        request_nr: Arc::new(AtomicU64::new(0)),
        hostname: hostname.clone(),
        greeting: greeting.clone(),
        is_alive: Arc::new(AtomicBool::new(true)),
        is_ready: Arc::new(AtomicBool::new(true)),
    });

    let state_clone = state.clone();

    // Start the main server
    let main_server = HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .route("/", web::get().to(hello))
            .route("/{tail:.*}", web::to(hello))
    })
    .bind(("0.0.0.0", port))?
    .run();

    // Start the health check server
    let health_server = HttpServer::new(move || {
        App::new()
            .app_data(state_clone.clone())
            .route("/alive", web::get().to(alive_check))
            .route("/ready", web::get().to(ready_check))
            .route("/toggleAlive", web::get().to(toggle_alive))
            .route("/toggleReady", web::get().to(toggle_ready))
    })
    .bind(("0.0.0.0", 8080))?
    .run();

    // Run both servers concurrently
    tokio::try_join!(main_server, health_server)?;

    Ok(())
}

fn get(port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let url = format!("http://localhost:{}", port);
    let response = reqwest::blocking::get(&url)?;
    let body = response.text()?;

    // Print up to 5 lines
    for (i, line) in body.lines().enumerate() {
        if i >= 5 {
            break;
        }
        println!("{}", line);
    }

    Ok(())
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Serve { port, greeting } => {
            if let Err(e) = serve(port, greeting) {
                error!("Server error: {}", e);
                std::process::exit(1);
            }
        }
        Commands::Get { port } => {
            if let Err(e) = get(port) {
                error!("Error getting response: {}", e);
                std::process::exit(1);
            }
        }
    }
}
