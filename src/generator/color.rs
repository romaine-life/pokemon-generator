//! Palette, shading and outlines.

use serde::Serialize;

use super::canvas::{Canvas, Cell, GRID_H, GRID_W, MATERIALS, Material};
use super::rng::clamp;
use super::sprite::{Genome, SpriteSpec, draw_creature};
use super::types::ElemType;

/// A creature's pixel art: `pixels` holds `width * height` palette indexes, row by row, and
/// index 0 is transparent.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Sprite {
    pub width: usize,
    pub height: usize,
    /// `#rrggbb` or `#rrggbbaa`.
    pub palette: Vec<String>,
    pub pixels: Vec<usize>,
}

/// The translucent shadow under a creature.
pub(crate) const SHADOW_COLOR: &str = "#0000002e";

#[derive(Clone, Copy, Default)]
pub(crate) struct Hsl {
    pub h: f64,
    pub s: f64,
    pub l: f64,
}

fn hsl(h: f64, s: f64, l: f64) -> Hsl {
    Hsl { h, s, l }
}

impl Hsl {
    fn lighter(self, d: f64) -> Hsl {
        hsl(self.h, self.s, clamp(self.l + d, 0.0, 0.97))
    }

    fn hex(self) -> String {
        let mut h = self.h % 360.0;
        if h < 0.0 {
            h += 360.0;
        }
        let (s, l) = (clamp(self.s, 0.0, 1.0), clamp(self.l, 0.0, 1.0));
        let ch = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let x = ch * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = l - ch / 2.0;
        let (r, g, b) = if h < 60.0 {
            (ch, x, 0.0)
        } else if h < 120.0 {
            (x, ch, 0.0)
        } else if h < 180.0 {
            (0.0, ch, x)
        } else if h < 240.0 {
            (0.0, x, ch)
        } else if h < 300.0 {
            (x, 0.0, ch)
        } else {
            (ch, 0.0, x)
        };
        let to = |v: f64| ((v + m) * 255.0).round() as i64;
        format!("#{:02x}{:02x}{:02x}", to(r), to(g), to(b))
    }
}

/// The base color of each material.
type Palette = [Hsl; MATERIALS];

fn type_color(ge: &Genome, name: &str, t: &ElemType) -> Hsl {
    hsl(
        ge.f(&format!("{name}H"), t.hue[0], t.hue[1]),
        ge.f(&format!("{name}S"), t.sat[0], t.sat[1]),
        ge.f(&format!("{name}L"), t.light[0], t.light[1]),
    )
}

fn make_palette(sp: &SpriteSpec) -> Palette {
    let ge = Genome { key: &sp.family };
    let mut body = type_color(&ge, "body", sp.primary);
    let mut accent = if let Some(second) = sp.secondary {
        type_color(&ge, "accent", second)
    } else if ge.chance("ivory", 0.4) {
        hsl(ge.f("ivoryH", 35.0, 55.0), 0.45, 0.82)
    } else {
        hsl(
            body.h + ge.f("accentShift", 150.0, 210.0),
            clamp(body.s + 0.1, 0.4, 0.9),
            ge.f("accentL", 0.45, 0.65),
        )
    };
    if sp.shiny {
        let shift = ge.f("shinyShift", 100.0, 260.0);
        body.h += shift;
        accent.h += shift;
        body.s = clamp(body.s + 0.15, 0.3, 1.0);
    }
    let mut belly = body.lighter(0.22);
    if ge.chance("cream", 0.6) {
        belly = hsl(ge.f("creamH", 30.0, 55.0), 0.45, 0.86);
    }
    let mut pattern = body.lighter(-0.18);
    if ge.chance("accentPattern", 0.5) {
        pattern = accent;
    }
    let tip = match sp.primary.tail_tip {
        "flame" => hsl(ge.f("flameH", 28.0, 45.0), 1.0, 0.56),
        "bolt" => hsl(52.0, 1.0, 0.55),
        "leaf" => hsl(ge.f("leafH", 95.0, 130.0), 0.6, 0.42),
        "crystal" => hsl(190.0, 0.75, 0.8),
        _ => accent,
    };
    let mut pal = [Hsl::default(); MATERIALS];
    pal[Material::Body as usize] = body;
    pal[Material::Belly as usize] = belly;
    pal[Material::Accent as usize] = accent;
    pal[Material::Pattern as usize] = pattern;
    pal[Material::Wing as usize] = hsl(body.h, body.s * 0.7, clamp(body.l + 0.25, 0.0, 0.9));
    pal[Material::EyeWhite as usize] = hsl(0.0, 0.0, 0.97);
    pal[Material::Pupil as usize] = hsl(body.h, 0.35, 0.1);
    pal[Material::Shine as usize] = hsl(0.0, 0.0, 1.0);
    pal[Material::Mouth as usize] = hsl(350.0, 0.45, 0.28);
    pal[Material::Cheek as usize] = hsl(ge.f("cheekH", 340.0, 365.0), 0.8, 0.68);
    pal[Material::Tip as usize] = tip;
    pal[Material::Aura as usize] = accent.lighter(0.15);
    pal
}

fn solid(c: Cell) -> bool {
    c.mat != Material::Empty && !c.mat.glow()
}

fn touches(cv: &Canvas, x: i64, y: i64, matches: impl Fn(Cell) -> bool) -> bool {
    matches(cv.at(x - 1, y))
        || matches(cv.at(x + 1, y))
        || matches(cv.at(x, y - 1))
        || matches(cv.at(x, y + 1))
}

/// Turns the drawn canvas into a sprite: each part is lit along its top edge and shaded along
/// its bottom, and the creature and its parts are outlined.
fn colorize(cv: &Canvas, pal: &Palette) -> Sprite {
    let body = pal[Material::Body as usize];
    let outline = hsl(body.h, body.s * 0.6, 0.13).hex();
    let inner = hsl(body.h, body.s * 0.5, 0.24).hex();
    // The empty string is index 0, the transparent color "#00000000".
    let mut seen: Vec<String> = vec![String::new()];
    let mut sp = Sprite {
        width: GRID_W,
        height: GRID_H,
        palette: vec!["#00000000".to_string()],
        pixels: vec![0; GRID_W * GRID_H],
    };
    for y in 0..GRID_H as i64 {
        for x in 0..GRID_W as i64 {
            let c = cv.at(x, y);
            let mut hex = String::new();
            if c.mat == Material::Shadow {
                hex = SHADOW_COLOR.to_string();
            } else if c.mat == Material::Aura && !touches(cv, x, y, solid) {
                hex = pal[Material::Aura as usize].hex() + "cc";
            } else if c.mat == Material::Empty || c.mat == Material::Aura {
                if touches(cv, x, y, solid) {
                    hex = outline.clone();
                }
            } else if c.mat.flat() {
                hex = pal[c.mat as usize].hex();
            } else if touches(cv, x, y, |n| solid(n) && n.z > c.z && !n.mat.flat()) {
                // An edge against a part in front of this one is drawn as a line.
                hex = inner.clone();
            } else {
                let base = pal[c.mat as usize];
                let (above, below) = (cv.at(x, y - 1), cv.at(x, y + 1));
                hex = if !solid(above) || above.z != c.z {
                    base.lighter(0.1).hex()
                } else if !solid(below)
                    || below.z != c.z
                    || (x + y) % 2 == 0 && solid(cv.at(x, y + 2)) && cv.at(x, y + 2).z != c.z
                {
                    base.lighter(-0.13).hex()
                } else {
                    base.hex()
                };
            }
            let i = match seen.iter().position(|h| *h == hex) {
                Some(i) => i,
                None => {
                    seen.push(hex.clone());
                    sp.palette.push(hex);
                    seen.len() - 1
                }
            };
            sp.pixels[y as usize * GRID_W + x as usize] = i;
        }
    }
    sp
}

/// Draws the creature, shrinking it until it fits the grid.
pub(crate) fn render_sprite(sp: &SpriteSpec) -> Sprite {
    let mut k = 1.0;
    let mut cv = draw_creature(sp, k);
    for _ in 1..8 {
        if !cv.clipped {
            break;
        }
        k *= 0.92;
        cv = draw_creature(sp, k);
    }
    colorize(&cv, &make_palette(sp))
}
