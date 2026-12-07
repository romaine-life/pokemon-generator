//! pokemon-generator serves https://pokemon-generator.romaine.life.
//!
//! Environment:
//!
//! - `PORT`: the listen port (8080)
//! - `PUBLIC_URL`: the site's origin, for share-card links
//!   (https://pokemon-generator.romaine.life)
//!
//! `--self-test` checks the built image's routes and exits (the web-app suite's image check).

use pokemon_generator::{selftest, server};

/// The release, stamped by the image build.
fn version() -> &'static str {
    option_env!("APP_VERSION")
        .filter(|v| !v.is_empty())
        .unwrap_or("dev")
}

fn env(name: &str, fallback: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| fallback.to_string())
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let self_test = match args.as_slice() {
        [] => false,
        [a] if a == "--self-test" || a == "-self-test" => true,
        _ => {
            eprintln!("usage: pokemon-generator [--self-test]");
            std::process::exit(2);
        }
    };
    if self_test {
        if let Err(e) = selftest::run(version()).await {
            eprintln!("pokemon-generator self-test failed: {e}");
            std::process::exit(1);
        }
        println!("pokemon-generator self-test passed");
        return;
    }
    let log = server::stdout_log();
    if let Err(e) = run(log.clone()).await {
        log(
            logline::Level::Error,
            "pokemon-generator stopped",
            &[("err", &e)],
        );
        std::process::exit(1);
    }
}

async fn run(log: server::Log) -> Result<(), String> {
    let addr = format!(":{}", env("PORT", "8080"));
    let r = server::router(server::Config {
        public_url: env("PUBLIC_URL", "https://pokemon-generator.romaine.life"),
        version: version().to_string(),
        log: log.clone(),
    });
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0{addr}"))
        .await
        .map_err(|e| format!("listen tcp {addr}: {e}"))?;
    log(
        logline::Level::Info,
        "listening",
        &[("addr", &addr), ("version", &version())],
    );
    // A rollout's SIGTERM: finish what's in flight, then exit.
    axum::serve(listener, r)
        .with_graceful_shutdown(shutdown())
        .await
        .map_err(|e| e.to_string())
}

async fn shutdown() {
    let interrupt = tokio::signal::ctrl_c();
    #[cfg(unix)]
    {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("a SIGTERM handler");
        tokio::select! {
            _ = interrupt => {}
            _ = term.recv() => {}
        }
    }
    #[cfg(not(unix))]
    let _ = interrupt.await;
}
