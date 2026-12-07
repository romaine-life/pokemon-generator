//! The page the generator serves, built into the binary.

/// The page: a template the server fills with share-card tags.
pub const INDEX: &str = include_str!("../web/static/index.html");

/// One of the page's files under /static/, and its content type.
pub fn file(name: &str) -> Option<(&'static [u8], &'static str)> {
    match name {
        "app.js" => Some((
            include_bytes!("../web/static/app.js"),
            "text/javascript; charset=utf-8",
        )),
        "style.css" => Some((
            include_bytes!("../web/static/style.css"),
            "text/css; charset=utf-8",
        )),
        "favicon.svg" => Some((include_bytes!("../web/static/favicon.svg"), "image/svg+xml")),
        _ => None,
    }
}
