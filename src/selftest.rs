//! `--self-test`: the built image serves its own files and each route answers as the page
//! expects (the web-app suite's image check).

use serde::Deserialize;

use crate::server::{self, Config};

pub async fn run(version: &str) -> Result<(), String> {
    let r = server::router(Config {
        public_url: "https://example.test".to_string(),
        version: version.to_string(),
        log: server::no_log(),
    });

    let checks: [(&str, &str, &[u8]); 8] = [
        ("/healthz", "application/json", br#""status":"ok""#),
        ("/", "text/html", b"/static/app.js"),
        (
            "/?seed=self-test",
            "text/html",
            b"/sprite.png?scale=8&amp;v=",
        ),
        ("/static/app.js", "text/javascript", b"drawSprite"),
        ("/static/style.css", "text/css", b".card"),
        ("/static/favicon.svg", "image/svg+xml", b"<svg"),
        ("/api/types", "application/json", br#""id":"dragon""#),
        ("/sprite.png?seed=self-test", "image/png", b"\x89PNG"),
    ];
    for (path, ctype, contains) in checks {
        let (status, headers, body) = server::get_path(&r, path).await;
        if status != 200 {
            return Err(format!("GET {path}: status {}", status.as_u16()));
        }
        let ct = headers
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if !ct.starts_with(ctype) {
            return Err(format!("GET {path}: content type {ct:?}, want {ctype}"));
        }
        if !body.windows(contains.len()).any(|w| w == contains) {
            return Err(format!(
                "GET {path}: body lacks {:?}",
                String::from_utf8_lossy(contains)
            ));
        }
    }

    #[derive(Deserialize)]
    struct TypeId {
        id: String,
    }
    #[derive(Deserialize)]
    struct Pixels {
        pixels: Vec<usize>,
    }
    #[derive(Deserialize)]
    struct Monster {
        name: String,
        types: Vec<TypeId>,
        sprite: Pixels,
    }
    let (_, _, body) = server::get_path(&r, "/api/monster?seed=self-test&type=fire").await;
    let m: Monster = serde_json::from_slice(&body).map_err(|e| format!("decode monster: {e}"))?;
    if m.name.is_empty()
        || m.types.first().is_none_or(|t| t.id != "fire")
        || m.sprite.pixels.len() != 40 * 40
    {
        return Err(format!(
            "monster for seed self-test is incomplete: {}",
            m.name
        ));
    }
    Ok(())
}
