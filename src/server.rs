//! The generator's page, its JSON API and sprite images.

use std::sync::Arc;
use std::time::Instant;

use axum::Router;
use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde::Serialize;

use crate::generator::{self, Options};
use crate::{go_json, web};

/// What the server needs from its environment.
pub struct Config {
    /// The site's origin, for share-card links.
    pub public_url: String,
    /// The release this build is.
    pub version: String,
    /// The service's log: stdout, which the cluster keeps. None in tests that don't read it.
    pub log: Log,
}

/// Where each request's line goes.
pub type Log = Arc<dyn Fn(logline::Level, &str, &[(&str, &dyn std::fmt::Display)]) + Send + Sync>;

/// A log on stdout, one line each, in the house's format.
pub fn stdout_log() -> Log {
    Arc::new(|level, msg, fields| {
        use std::io::Write;
        let line = logline::format(
            chrono::Local::now().fixed_offset(),
            std::process::id(),
            level,
            msg,
            fields,
        ) + "\n";
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(line.as_bytes());
        let _ = out.flush();
    })
}

/// A log that keeps nothing.
pub fn no_log() -> Log {
    Arc::new(|_, _, _| {})
}

/// The site's handler.
pub fn router(c: Config) -> Router {
    let c = Arc::new(c);
    Router::new()
        .route("/healthz", get(health))
        .route("/api/monster", get(monster))
        .route("/api/types", get(types))
        .route("/sprite.png", get(sprite))
        .route("/", get(page))
        .route("/static/{file}", get(static_file))
        .fallback(not_found)
        .layer(middleware::from_fn_with_state(c.clone(), logged))
        .with_state(c)
}

type Shared = State<Arc<Config>>;

/// The query's first value for each name, as the page sends them.
struct Query(Vec<(String, String)>);

impl Query {
    fn of(req: &Request) -> Query {
        let raw = req.uri().query().unwrap_or("");
        Query(
            form_urlencoded::parse(raw.as_bytes())
                .map(|(k, v)| (k.into_owned(), v.into_owned()))
                .collect(),
        )
    }

    fn get(&self, name: &str) -> &str {
        self.0
            .iter()
            .find(|(k, _)| k == name)
            .map_or("", |(_, v)| v.as_str())
    }
}

async fn health(State(c): Shared) -> Response {
    #[derive(Serialize)]
    struct Health<'a> {
        generator: &'a str,
        status: &'a str,
        version: &'a str,
    }
    json(
        StatusCode::OK,
        &Health {
            generator: generator::VERSION,
            status: "ok",
            version: &c.version,
        },
    )
}

/// Reads a creature's address from the query. A missing seed gets a fresh random one, which
/// the response names so the page can link to it.
fn options(q: &Query) -> Result<(Options, bool), String> {
    let mut o = Options {
        seed: generator::normalize_seed(q.get("seed")),
        type_lock: q.get("type").to_string(),
        stage: 0,
    };
    if !generator::valid_type(&o.type_lock) {
        return Err(format!("unknown type {}", go_quote(&o.type_lock)));
    }
    let st = q.get("stage");
    if !st.is_empty() {
        match st.parse::<i64>() {
            Ok(n) if (1..=3).contains(&n) => o.stage = n,
            _ => return Err("stage must be 1, 2 or 3".to_string()),
        }
    }
    let random = o.seed.is_empty();
    if random {
        o.seed = random_seed();
    }
    Ok((o, random))
}

async fn monster(State(c): Shared, req: Request) -> Response {
    let q = Query::of(&req);
    let (o, random) = match options(&q) {
        Ok(v) => v,
        Err(e) => {
            #[derive(Serialize)]
            struct Error {
                error: String,
            }
            return json(StatusCode::BAD_REQUEST, &Error { error: e });
        }
    };
    let mut res = json(StatusCode::OK, &generator::generate(&o));
    cacheable(&mut res, &c, &q, !random);
    res
}

async fn types(State(c): Shared, req: Request) -> Response {
    let q = Query::of(&req);
    let mut res = json(StatusCode::OK, &generator::types());
    cacheable(&mut res, &c, &q, true);
    res
}

async fn sprite(State(c): Shared, req: Request) -> Response {
    let q = Query::of(&req);
    let (o, random) = match options(&q) {
        Ok(v) => v,
        Err(e) => return text(StatusCode::BAD_REQUEST, &e),
    };
    let mut scale = 8;
    let v = q.get("scale");
    if !v.is_empty() {
        match v.parse::<usize>() {
            Ok(n) if (1..=16).contains(&n) => scale = n,
            _ => return text(StatusCode::BAD_REQUEST, "scale must be 1 to 16"),
        }
    }
    let m = generator::generate(&o);
    let Ok(png) = m.sprite.png(scale) else {
        return text(
            StatusCode::INTERNAL_SERVER_ERROR,
            "couldn't draw the sprite",
        );
    };
    let mut res = (StatusCode::OK, png).into_response();
    cacheable(&mut res, &c, &q, !random);
    let h = res.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static("image/png"));
    if !q.get("download").is_empty() {
        let disposition = format!(
            "attachment; filename={}",
            go_quote(&format!("{}.png", m.name))
        );
        if let Ok(v) = HeaderValue::from_str(&disposition) {
            h.insert(header::CONTENT_DISPOSITION, v);
        }
    }
    res
}

/// The app. A link to one creature carries its name and sprite in the share-card tags, so a
/// pasted link previews the creature.
async fn page(State(c): Shared, req: Request) -> Response {
    let mut title = "Pokémon Generator".to_string();
    let mut description = "Invent a brand-new Pokémon: its sprite, types, stats, moves and evolutions. Type any word to find its creature.".to_string();
    let mut image = format!("{}/sprite.png?seed=pokemon-generator&scale=8", c.public_url);
    let mut url = format!("{}/", c.public_url);
    let q = Query::of(&req);
    if !q.get("seed").is_empty()
        && let Ok((o, _)) = options(&q)
    {
        let m = generator::generate(&o);
        // The link's query, its keys in order as the Go server's url.Values wrote them.
        let mut link = vec![("seed", m.seed.clone())];
        if o.stage != 0 {
            link.push(("stage", o.stage.to_string()));
        }
        if !o.type_lock.is_empty() {
            link.push(("type", o.type_lock.clone()));
        }
        let link = link
            .iter()
            .map(|(k, v)| format!("{k}={}", query_escape(v)))
            .collect::<Vec<_>>()
            .join("&");
        title = format!("{} · #{:04} · Pokémon Generator", m.name, m.number);
        description = format!("The {} Pokémon. {}", m.category, m.entry);
        image = format!(
            "{}/sprite.png?scale=8&v={}&{link}",
            c.public_url,
            query_escape(&c.version)
        );
        url = format!("{}/?{link}", c.public_url);
    }
    let html = web::INDEX
        .replace("{{.Title}}", &escape_html(&title))
        .replace("{{.Description}}", &escape_html(&description))
        .replace("{{.Image}}", &escape_html(&image))
        .replace("{{.URL}}", &escape_html(&url))
        .replace("{{.Version}}", &escape_html(&c.version));
    let mut res = html.into_response();
    let h = res.headers_mut();
    h.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/html; charset=utf-8"),
    );
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    res
}

/// The page's files, revalidated on each load so a release shows at once.
async fn static_file(axum::extract::Path(file): axum::extract::Path<String>) -> Response {
    let Some((body, ctype)) = web::file(&file) else {
        return not_found().await;
    };
    let mut res = body.into_response();
    let h = res.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(ctype));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    res
}

async fn not_found() -> Response {
    text(StatusCode::NOT_FOUND, "404 page not found")
}

/// Marks a response that its address fully determines: the same seed always gives the same
/// creature within a release. The page puts the release in each address it asks for (v=), so
/// a new release is a new address and those answers can be kept for a day; an address
/// without it may change at the next release, so it is kept for an hour.
fn cacheable(res: &mut Response, c: &Config, q: &Query, ok: bool) {
    let v = if !ok {
        "no-store"
    } else if q.get("v") == c.version {
        "public, max-age=86400"
    } else {
        "public, max-age=3600"
    };
    res.headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static(v));
}

fn json<T: Serialize>(status: StatusCode, v: &T) -> Response {
    let mut res = (status, go_json(v) + "\n").into_response();
    res.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    res
}

fn text(status: StatusCode, msg: &str) -> Response {
    let mut res = (status, format!("{msg}\n")).into_response();
    let h = res.headers_mut();
    h.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    res
}

/// Writes one line per request, except health checks.
async fn logged(State(c): Shared, req: Request, next: Next) -> Response {
    let start = Instant::now();
    let method = req.method().to_string();
    let path = req.uri().path().to_string();
    let query = req.uri().query().unwrap_or("").to_string();
    let res = next.run(req).await;
    if path != "/healthz" {
        let status = res.status().as_u16();
        let ms = start.elapsed().as_millis();
        (c.log)(
            logline::Level::Info,
            "request",
            &[
                ("method", &method),
                ("path", &path),
                ("query", &query),
                ("status", &status),
                ("ms", &ms),
            ],
        );
    }
    res
}

/// A short seed that is easy to read aloud: consonant-vowel pairs and a number, like
/// "tavoki42".
fn random_seed() -> String {
    const CONSONANTS: &[u8] = b"bdfgjklmnprstvz";
    const VOWELS: &[u8] = b"aeiou";
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).expect("the system's random source");
    let mut out = String::with_capacity(8);
    for i in 0..3 {
        out.push(CONSONANTS[b[i * 2] as usize % CONSONANTS.len()] as char);
        out.push(VOWELS[b[i * 2 + 1] as usize % VOWELS.len()] as char);
    }
    out + &(b[6] as u32 % 90 + 10).to_string()
}

/// Text for an HTML attribute or element, escaped as the page's template always escaped it.
fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\0' => out.push('\u{fffd}'),
            '"' => out.push_str("&#34;"),
            '&' => out.push_str("&amp;"),
            '\'' => out.push_str("&#39;"),
            '+' => out.push_str("&#43;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
    }
    out
}

/// A query value: letters, digits and -_.~ as they are, a space as +, the rest %XX.
fn query_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            b => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// A double-quoted string with backslash escapes, for messages and the download's file name.
fn go_quote(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_default()
}

/// The body of a response from a router, for the self-test and the tests.
pub async fn read(res: Response) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let (parts, body) = res.into_parts();
    let bytes = axum::body::to_bytes(body, usize::MAX)
        .await
        .unwrap_or_default();
    (parts.status, parts.headers, bytes.to_vec())
}

/// One GET through the router, without a network.
pub async fn get_path(r: &Router, path: &str) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    use tower::ServiceExt;
    let req = axum::http::Request::get(path).body(Body::empty()).unwrap();
    let res = r.clone().oneshot(req).await.unwrap();
    read(res).await
}

#[cfg(test)]
mod tests;
