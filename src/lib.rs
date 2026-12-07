//! pokemon-generator serves https://pokemon-generator.romaine.life: a page that invents a new
//! creature from any seed, its JSON API and its sprite images.
//!
//! [`generator`] is public: pokosmari takes it at a pinned tag to make its creatures, so a
//! change here reaches that game only when it takes the new tag up.

pub mod generator;
pub mod selftest;
pub mod server;
mod web;

use serde::Serialize;

/// JSON as the API has always written it: `<`, `>` and `&` written as `<`, `>` and
/// `&`, and U+2028 and U+2029 escaped, so an answer is safe to put in a page. These
/// characters only ever appear inside strings, so replacing them in the text is exact.
pub fn go_json<T: Serialize>(v: &T) -> String {
    let s = serde_json::to_string(v).expect("the API's types always serialize");
    if !s.contains(['<', '>', '&', '\u{2028}', '\u{2029}']) {
        return s;
    }
    let mut out = String::with_capacity(s.len() + 16);
    for c in s.chars() {
        match c {
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c => out.push(c),
        }
    }
    out
}
