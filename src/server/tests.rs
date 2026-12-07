use std::sync::{Arc, Mutex};

use super::*;

fn test_router(log: Log) -> Router {
    router(Config {
        public_url: "https://pg.test".to_string(),
        version: "test".to_string(),
        log,
    })
}

async fn get(path: &str) -> (StatusCode, axum::http::HeaderMap, String) {
    let (s, h, b) = get_path(&test_router(no_log()), path).await;
    (s, h, String::from_utf8_lossy(&b).into_owned())
}

fn header<'a>(h: &'a axum::http::HeaderMap, name: &str) -> &'a str {
    h.get(name).and_then(|v| v.to_str().ok()).unwrap_or("")
}

#[tokio::test]
async fn monster_by_seed_is_cacheable() {
    let (status, h, body) = get("/api/monster?seed=Pikachu&type=water&stage=1&v=test").await;
    assert_eq!(status, 200);
    assert_eq!(header(&h, "cache-control"), "public, max-age=86400");
    // Without this release's version the answer may change at the next release.
    for v in ["", "&v=older"] {
        let (_, h, _) = get(&format!("/api/monster?seed=Pikachu{v}")).await;
        assert_eq!(
            header(&h, "cache-control"),
            "public, max-age=3600",
            "v={v:?}"
        );
    }
    let m: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(m["seed"], "pikachu");
    assert_eq!(m["typeLock"], "water");
    assert_eq!(m["stage"], 1);
}

#[tokio::test]
async fn random_monster_names_its_seed() {
    let (status, h, body) = get("/api/monster").await;
    assert_eq!(status, 200);
    assert_eq!(header(&h, "cache-control"), "no-store");
    let m: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        m["seed"].as_str().unwrap().len(),
        8,
        "random seed {}",
        m["seed"]
    );
}

#[tokio::test]
async fn bad_addresses_are_refused() {
    for path in [
        "/api/monster?type=plasma",
        "/api/monster?seed=a&stage=4",
        "/api/monster?seed=a&stage=two",
        "/sprite.png?seed=a&scale=99",
    ] {
        let (status, _, body) = get(path).await;
        assert!(
            status == 400 && !body.is_empty(),
            "{path}: status {status}, body {body:?}"
        );
    }
    let (status, _, _) = get("/nope").await;
    assert_eq!(status, 404);
    let (status, _, _) = get("/static/index.html.bak").await;
    assert_eq!(status, 404);
}

#[tokio::test]
async fn shared_link_previews_the_creature() {
    let (_, _, body) = get("/?seed=Nelson&stage=1").await;
    for want in [
        r#"<meta property="og:image" content="https://pg.test/sprite.png?scale=8&amp;v=test&amp;seed=nelson&amp;stage=1">"#,
        r#"<meta property="og:url" content="https://pg.test/?seed=nelson&amp;stage=1">"#,
        "· Pokémon Generator</title>",
        r#"<body data-version="test">"#,
    ] {
        assert!(body.contains(want), "page lacks {want}");
    }
    // A seed with characters the page must escape.
    let (_, _, body) = get("/?seed=a%2Bb%3Cc%22&type=fire").await;
    assert!(
        body.contains(r#"content="https://pg.test/?seed=a%2Bb%3Cc%22&amp;type=fire">"#),
        "escaped link: {body}"
    );
}

#[tokio::test]
async fn sprite_download() {
    let (status, h, _) = get("/sprite.png?seed=nelson&scale=2&download=1").await;
    assert_eq!(status, 200);
    assert_eq!(header(&h, "content-type"), "image/png");
    let cd = header(&h, "content-disposition");
    assert!(
        cd.starts_with("attachment; filename=\"") && cd.ends_with(".png\""),
        "disposition {cd:?}"
    );
}

#[tokio::test]
async fn static_files_have_their_types() {
    for (path, ctype) in [
        ("/static/app.js", "text/javascript; charset=utf-8"),
        ("/static/style.css", "text/css; charset=utf-8"),
        ("/static/favicon.svg", "image/svg+xml"),
    ] {
        let (status, h, _) = get(path).await;
        assert_eq!(status, 200, "{path}");
        assert_eq!(header(&h, "content-type"), ctype, "{path}");
        assert_eq!(header(&h, "cache-control"), "no-cache", "{path}");
    }
}

/// Each request but a health check is one standard line on the log.
#[tokio::test]
async fn requests_are_logged() {
    let lines = Arc::new(Mutex::new(Vec::new()));
    let kept = lines.clone();
    let log: Log = Arc::new(move |level, msg, fields| {
        let line = logline::format(
            chrono::Local::now().fixed_offset(),
            std::process::id(),
            level,
            msg,
            fields,
        );
        kept.lock().unwrap().push(line);
    });
    let r = test_router(log);
    for path in [
        "/healthz",
        "/api/monster?seed=nelson&type=fire",
        "/api/types",
    ] {
        get_path(&r, path).await;
    }
    let want = [
        [
            ("method", "GET"),
            ("path", "/api/monster"),
            ("query", "seed=nelson&type=fire"),
            ("status", "200"),
        ],
        [
            ("method", "GET"),
            ("path", "/api/types"),
            ("query", ""),
            ("status", "200"),
        ],
    ];
    let lines = lines.lock().unwrap();
    assert_eq!(lines.len(), want.len(), "health checks unlogged: {lines:?}");
    for (line, want) in lines.iter().zip(want) {
        let e = logline::parse(line)
            .unwrap_or_else(|err| panic!("not the standard line ({err}): {line:?}"));
        assert!(
            e.level == logline::Level::Info && e.message == "request",
            "{line:?}"
        );
        let field = |k: &str| {
            e.fields
                .iter()
                .find(|(key, _)| key == k)
                .map(|(_, v)| v.as_str())
        };
        assert!(field("ms").is_some_and(|v| !v.is_empty()), "{line:?}");
        for (k, v) in want {
            assert_eq!(field(k), Some(v), "{line:?}: {k}");
        }
    }
}

#[tokio::test]
async fn health_answers() {
    let (status, h, body) = get("/healthz").await;
    assert_eq!(status, 200);
    assert_eq!(header(&h, "content-type"), "application/json");
    assert_eq!(
        body,
        "{\"generator\":\"1\",\"status\":\"ok\",\"version\":\"test\"}\n"
    );
}

#[tokio::test]
async fn self_test_passes() {
    crate::selftest::run("test").await.unwrap();
}
