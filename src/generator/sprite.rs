//! The sprite: a 40×40 grid drawn from shapes per body plan.

use std::f64::consts::PI;

use super::archetypes::Archetype;
use super::canvas::{Canvas, MID_X, Material as M, Pt, pt};
use super::rng::Rng;
use super::types::ElemType;

/// Gives each named trait of a family one fixed value, whatever order the traits are read
/// in, so every stage of an evolution line reads the same body and they look related.
pub(crate) struct Genome<'a> {
    pub key: &'a str,
}

impl Genome<'_> {
    pub fn f(&self, name: &str, lo: f64, hi: f64) -> f64 {
        Rng::new(&[self.key, name]).float(lo, hi)
    }
    pub fn n(&self, name: &str, count: i64) -> i64 {
        Rng::new(&[self.key, name]).intn(0, count - 1)
    }
    pub fn chance(&self, name: &str, p: f64) -> bool {
        Rng::new(&[self.key, name]).chance(p)
    }
    pub fn weighted(&self, name: &str, w: &[f64]) -> usize {
        Rng::new(&[self.key, name]).weighted(w)
    }
}

pub(crate) struct SpriteSpec {
    pub family: String,
    pub arch: &'static Archetype,
    pub primary: &'static ElemType,
    pub secondary: Option<&'static ElemType>,
    /// 0 first stage, 1 middle, 2 final.
    pub tier: usize,
    pub legendary: bool,
    pub shiny: bool,
}

type Test = Box<dyn Fn(f64, f64) -> bool>;

/// Where the drawn body's parts landed, for the parts drawn on top of them.
struct Anatomy {
    // The face goes here.
    head_x: f64,
    head_y: f64,
    head_rx: f64,
    head_ry: f64,
    body_y: f64,
    body_rx: f64,
    body_ry: f64,
    ground: f64,
    body_z: i32,
    belly: Test,
}

const EAR_STYLES: [&str; 8] = [
    "none", "pointy", "round", "long", "horns", "antennae", "crest", "unicorn",
];

fn ear_weights(arch: &str) -> &'static [f64] {
    match arch {
        "biped" => &[1.0, 3.0, 2.0, 1.5, 2.0, 0.5, 1.0, 0.7],
        "quadruped" => &[0.5, 4.0, 2.0, 1.5, 2.0, 0.0, 0.5, 0.8],
        "serpent" => &[2.0, 0.5, 0.0, 0.0, 2.0, 0.5, 3.0, 1.0],
        "avian" => &[1.0, 0.5, 0.0, 0.0, 0.5, 0.0, 6.0, 0.0],
        "blob" => &[3.0, 0.5, 1.0, 0.5, 0.5, 2.5, 0.5, 0.5],
        "insect" => &[0.5, 0.0, 0.0, 0.0, 1.0, 7.0, 0.0, 1.0],
        "aquatic" => &[3.0, 1.0, 0.0, 0.0, 0.5, 1.0, 3.0, 1.0],
        "golem" => &[3.0, 0.5, 0.0, 0.0, 2.0, 0.5, 1.5, 1.0],
        "spirit" => &[2.5, 2.0, 0.5, 0.5, 1.0, 0.5, 2.0, 0.5],
        _ => &[],
    }
}

fn tail_chance(arch: &str) -> f64 {
    match arch {
        "biped" => 0.6,
        "quadruped" => 0.9,
        "serpent" => 0.7,
        "avian" => 0.35,
        "blob" => 0.1,
        "insect" => 0.35,
        "golem" => 0.15,
        _ => 0.0,
    }
}

const TIER_SCALE: [f64; 3] = [0.66, 0.84, 1.0];

/// Draws the creature at overall scale k into a fresh canvas.
pub(crate) fn draw_creature(sp: &SpriteSpec, k: f64) -> Canvas {
    let ge = Genome { key: &sp.family };
    let mut canvas = Canvas::new();
    let cv = &mut canvas;
    let s = k * TIER_SCALE[sp.tier];
    // First stages are big-headed.
    let head_scale = 1.0 + (1.0 - TIER_SCALE[sp.tier]) * 0.9;

    let ground = if sp.arch.floats { 34.5 } else { 37.5 };

    // The shadow on the ground, behind everything.
    cv.part();
    let shadow_rx = ge.f("shadow", 7.0, 11.0) * s;
    if sp.arch.floats {
        cv.ellipse(MID_X, 38.0, shadow_rx * 0.7, 0.9, M::Shadow);
    } else {
        cv.ellipse(MID_X, ground + 0.3, shadow_rx, 1.1, M::Shadow);
    }

    if sp.legendary {
        cv.part();
        let r = ge.f("aura", 13.0, 16.0) * k;
        let cy = ground - r - 2.0;
        let mut a = 0.0;
        while a < 2.0 * PI {
            if (a * 6.0 / PI) as i64 % 2 != 0 {
                let mut t = r - 0.6;
                while t <= r + 0.6 {
                    let (x, y) = (MID_X + a.cos() * t, cy + a.sin() * t * 1.05);
                    cv.set(x as i64, y as i64, M::Aura);
                    t += 0.3;
                }
            }
            a += 0.03;
        }
    }

    let an = match sp.arch.id {
        "quadruped" => draw_quadruped(cv, &ge, sp, s, head_scale, ground),
        "serpent" => draw_serpent(cv, &ge, sp, s, head_scale, ground),
        "avian" => draw_avian(cv, &ge, sp, s, head_scale, ground),
        "blob" => draw_blob(cv, &ge, sp, s, ground),
        "insect" => draw_insect(cv, &ge, sp, s, head_scale, ground),
        "aquatic" => draw_aquatic(cv, &ge, s, ground),
        "golem" => draw_golem(cv, &ge, sp, s, head_scale, ground),
        "spirit" => draw_spirit(cv, &ge, s, ground),
        _ => draw_biped(cv, &ge, sp, s, head_scale, ground),
    };

    if ge.chance("hasBelly", 0.75) {
        let z = an.body_z;
        let belly = &an.belly;
        cv.paint(|px, py, c| belly(px, py) && c.z == z, M::Belly, &[M::Body]);
    }
    draw_pattern(cv, &ge, &an);
    draw_headgear(cv, &ge, sp, s, &an);
    draw_face(cv, &ge, sp, &an);
    canvas
}

/// Curls a tail out of the body's right side, behind it, ending in the primary type's
/// decoration. Call it before drawing the body.
#[allow(clippy::too_many_arguments)]
fn draw_tail(
    cv: &mut Canvas,
    ge: &Genome,
    sp: &SpriteSpec,
    s: f64,
    root_x: f64,
    root_y: f64,
    body_rx: f64,
) {
    if !ge.chance("tail", tail_chance(sp.arch.id)) {
        return;
    }
    cv.part();
    let length = ge.f("tailLen", 5.0, 10.0) * s;
    let r = ge.f("tailR", 1.0, 2.0) * s;
    let curl = ge.f("tailCurl", 0.4, 1.3);
    let p0 = pt(root_x, root_y);
    let p1 = pt(MID_X + body_rx + length * 0.45, root_y - length * 0.15);
    let p2 = pt(MID_X + body_rx + length * 0.6, root_y - length * curl);
    cv.capsule(p0.x, p0.y, p1.x, p1.y, r, M::Body);
    cv.capsule(p1.x, p1.y, p2.x, p2.y, r * 0.8, M::Body);
    draw_tip(cv, ge, sp.primary.tail_tip, p2, s);
}

fn draw_tip(cv: &mut Canvas, ge: &Genome, style: &str, p: Pt, s: f64) {
    cv.part();
    let sz = (ge.f("tipSize", 1.6, 2.6) * s).max(1.2);
    match style {
        "flame" => {
            cv.ellipse(p.x, p.y - sz * 0.3, sz, sz * 1.1, M::Tip);
            cv.tri(
                pt(p.x - sz, p.y - sz * 0.4),
                pt(p.x + sz, p.y - sz * 0.4),
                pt(p.x + sz * 0.2, p.y - sz * 2.8),
                M::Tip,
            );
        }
        "bolt" => {
            cv.capsule(p.x, p.y, p.x + sz * 1.2, p.y - sz * 1.1, 0.7, M::Tip);
            cv.capsule(
                p.x + sz * 1.2,
                p.y - sz * 1.1,
                p.x + sz * 0.2,
                p.y - sz * 1.6,
                0.7,
                M::Tip,
            );
            cv.capsule(
                p.x + sz * 0.2,
                p.y - sz * 1.6,
                p.x + sz * 1.6,
                p.y - sz * 3.0,
                0.7,
                M::Tip,
            );
        }
        "leaf" | "feather" => {
            cv.ellipse(p.x + sz * 0.3, p.y - sz * 1.2, sz * 0.9, sz * 1.7, M::Tip)
        }
        "fin" | "spade" | "stinger" => cv.tri(
            pt(p.x - sz, p.y),
            pt(p.x + sz, p.y),
            pt(p.x, p.y - sz * 2.4),
            M::Tip,
        ),
        "crystal" => {
            cv.tri(
                pt(p.x - sz, p.y - sz),
                pt(p.x + sz, p.y - sz),
                pt(p.x, p.y - sz * 3.0),
                M::Tip,
            );
            cv.tri(
                pt(p.x - sz, p.y - sz),
                pt(p.x + sz, p.y - sz),
                pt(p.x, p.y + sz * 0.5),
                M::Tip,
            );
        }
        "star" => {
            cv.capsule(p.x - sz, p.y - sz, p.x + sz, p.y - sz, 0.6, M::Tip);
            cv.capsule(p.x, p.y - sz * 2.0, p.x, p.y, 0.6, M::Tip);
        }
        "club" | "orb" | "drip" => cv.ellipse(p.x, p.y - sz * 0.5, sz * 1.1, sz * 1.1, M::Tip),
        // tuft, wisp
        _ => cv.ellipse(p.x, p.y - sz * 0.4, sz, sz * 1.2, M::Tip),
    }
}

fn ellipse_test(cx: f64, cy: f64, rx: f64, ry: f64) -> impl Fn(f64, f64) -> bool + Copy {
    move |px, py| {
        let (dx, dy) = ((px - cx) / rx, (py - cy) / ry);
        dx * dx + dy * dy <= 1.0
    }
}

fn draw_biped(cv: &mut Canvas, ge: &Genome, sp: &SpriteSpec, s: f64, hs: f64, g: f64) -> Anatomy {
    let leg_h = ge.f("legH", 2.5, 6.0) * s;
    let leg_r = (ge.f("legR", 1.3, 2.3) * s).max(1.0);
    let body_rx = ge.f("bodyRx", 5.0, 8.0) * s;
    let body_ry = ge.f("bodyRy", 4.5, 7.0) * s;
    let body_y = g - leg_h - body_ry * 0.8;
    let head_r = ge.f("headR", 4.8, 7.0) * s * hs;
    let head_rx = head_r * ge.f("headW", 1.0, 1.25);
    let head_y = body_y - body_ry * 0.7 - head_r * 0.6;

    draw_tail(
        cv,
        ge,
        sp,
        s,
        MID_X + body_rx * 0.5,
        body_y + body_ry * 0.4,
        body_rx,
    );
    cv.part();
    cv.capsule_sym(
        body_rx * 0.45,
        body_y,
        body_rx * 0.55,
        g - leg_r,
        leg_r,
        M::Body,
    );
    cv.ellipse_sym(
        body_rx * 0.6,
        g - leg_r * 0.6,
        leg_r * 1.4,
        leg_r * 0.8,
        M::Body,
    );
    let body_z = cv.part();
    cv.ellipse(MID_X, body_y, body_rx, body_ry, M::Body);
    cv.part();
    let shoulder_y = body_y - body_ry * 0.4;
    let arm_r = (ge.f("armR", 1.0, 1.9) * s).max(0.8);
    let hand_dx = body_rx + ge.f("reach", 1.5, 4.0) * s;
    let hand_y = shoulder_y + ge.f("armDrop", 1.5, 6.0) * s;
    cv.capsule_sym(body_rx * 0.7, shoulder_y, hand_dx, hand_y, arm_r, M::Body);
    if ge.chance("claws", 0.4) {
        cv.dot((MID_X + hand_dx) as i64, (hand_y + arm_r) as i64, M::Accent);
    }
    cv.part();
    cv.ellipse(MID_X, head_y, head_rx, head_r, M::Body);
    Anatomy {
        head_x: MID_X,
        head_y,
        head_rx,
        head_ry: head_r,
        body_y,
        body_rx,
        body_ry,
        ground: g,
        body_z,
        belly: Box::new(ellipse_test(
            MID_X,
            body_y + body_ry * 0.2,
            body_rx * 0.62,
            body_ry * 0.7,
        )),
    }
}

fn draw_quadruped(
    cv: &mut Canvas,
    ge: &Genome,
    sp: &SpriteSpec,
    s: f64,
    hs: f64,
    g: f64,
) -> Anatomy {
    let leg_h = ge.f("legH", 3.0, 6.5) * s;
    let leg_r = (ge.f("legR", 1.3, 2.4) * s).max(1.0);
    let body_rx = ge.f("bodyRx", 7.5, 11.0) * s;
    let body_ry = ge.f("bodyRy", 4.5, 7.0) * s;
    let body_y = g - leg_h - body_ry * 0.7;
    let head_r = ge.f("headR", 4.5, 6.5) * s * hs;
    let head_rx = head_r * ge.f("headW", 1.05, 1.35);
    let head_y = body_y - body_ry * 0.55 - head_r * 0.35;

    draw_tail(cv, ge, sp, s, MID_X + body_rx * 0.6, body_y, body_rx);
    cv.part();
    cv.capsule_sym(
        body_rx * 0.3,
        body_y,
        body_rx * 0.3,
        g - leg_r * 0.5,
        leg_r * 0.9,
        M::Body,
    );
    let body_z = cv.part();
    cv.ellipse(MID_X, body_y, body_rx, body_ry, M::Body);
    cv.part();
    cv.capsule_sym(
        body_rx * 0.72,
        body_y,
        body_rx * 0.75,
        g - leg_r * 0.6,
        leg_r,
        M::Body,
    );
    cv.ellipse_sym(
        body_rx * 0.78,
        g - leg_r * 0.5,
        leg_r * 1.3,
        leg_r * 0.7,
        M::Body,
    );
    if ge.chance("mane", 0.35) {
        cv.part();
        cv.ellipse(
            MID_X,
            head_y + head_r * 0.2,
            head_rx * 1.35,
            head_r * 1.3,
            M::Accent,
        );
    }
    cv.part();
    cv.ellipse(MID_X, head_y, head_rx, head_r, M::Body);
    if ge.chance("snout", 0.6) {
        cv.ellipse(
            MID_X,
            head_y + head_r * 0.55,
            head_rx * 0.45,
            head_r * 0.38,
            M::Belly,
        );
    }
    Anatomy {
        head_x: MID_X,
        head_y,
        head_rx,
        head_ry: head_r,
        body_y,
        body_rx,
        body_ry,
        ground: g,
        body_z,
        belly: Box::new(ellipse_test(
            MID_X,
            body_y + body_ry * 0.5,
            body_rx * 0.5,
            body_ry * 0.6,
        )),
    }
}

fn draw_serpent(cv: &mut Canvas, ge: &Genome, sp: &SpriteSpec, s: f64, hs: f64, g: f64) -> Anatomy {
    let coil_rx = ge.f("coilRx", 9.0, 12.5) * s;
    let coil_ry = ge.f("coilRy", 2.6, 3.6) * s;
    let coils = 2 + ge.n("coils", 2);
    draw_tail(
        cv,
        ge,
        sp,
        s,
        MID_X + coil_rx * 0.7,
        g - coil_ry,
        coil_rx * 0.8,
    );
    let mut body_z = 0;
    let mut y = g - coil_ry;
    let mut rx = coil_rx;
    for i in 0..coils {
        let z = cv.part();
        if i == 0 {
            body_z = z;
        }
        cv.ellipse(MID_X, y, rx, coil_ry, M::Body);
        y -= coil_ry * 1.5;
        rx *= 0.78;
    }
    let neck_r = (ge.f("neckR", 1.8, 3.0) * s).max(1.2);
    let head_r = ge.f("headR", 4.0, 5.5) * s * hs;
    let head_rx = head_r * ge.f("headW", 1.15, 1.5);
    let head_y = y - ge.f("neck", 2.0, 6.0) * s - head_r * 0.5;
    cv.part();
    cv.capsule(MID_X, y + coil_ry, MID_X, head_y, neck_r, M::Body);
    if ge.chance("hood", 0.4) {
        cv.part();
        cv.ellipse(
            MID_X,
            head_y + head_r * 0.6,
            head_rx * 1.5,
            head_r * 1.4,
            M::Accent,
        );
    }
    cv.part();
    cv.ellipse(MID_X, head_y, head_rx, head_r, M::Body);
    Anatomy {
        head_x: MID_X,
        head_y,
        head_rx,
        head_ry: head_r,
        body_y: g - coil_ry,
        body_rx: coil_rx,
        body_ry: coil_ry,
        ground: g,
        body_z,
        belly: Box::new(ellipse_test(
            MID_X,
            g - coil_ry * 0.4,
            coil_rx * 0.7,
            coil_ry * 0.6,
        )),
    }
}

fn draw_avian(cv: &mut Canvas, ge: &Genome, sp: &SpriteSpec, s: f64, hs: f64, g: f64) -> Anatomy {
    let leg_h = ge.f("legH", 2.5, 4.5) * s;
    let body_rx = ge.f("bodyRx", 5.5, 8.0) * s;
    let body_ry = ge.f("bodyRy", 6.0, 8.5) * s;
    let body_y = g - leg_h - body_ry;
    let head_r = ge.f("headR", 4.0, 5.5) * s * hs;
    let head_y = body_y - body_ry * 0.8 - head_r * 0.5;
    let span = ge.f("span", 5.0, 10.0) * s;
    let lift = ge.f("lift", -2.0, 6.0) * s;

    draw_tail(
        cv,
        ge,
        sp,
        s,
        MID_X + body_rx * 0.4,
        body_y + body_ry * 0.6,
        body_rx,
    );
    // Wings spread behind the body.
    cv.part();
    let sh = pt(body_rx * 0.4, body_y - body_ry * 0.35);
    let tip = pt(body_rx + span, body_y - body_ry * 0.35 - lift);
    let low = pt(body_rx + span * 0.55, body_y + body_ry * 0.55);
    cv.tri_sym(sh, tip, low, M::Body);
    cv.tri_sym(sh, low, pt(body_rx * 0.4, body_y + body_ry * 0.5), M::Body);
    let feathers = 2 + ge.n("feathers", 3);
    for i in 0..feathers {
        let t = (i + 1) as f64 / (feathers + 1) as f64;
        let bx = low.x + (tip.x - low.x) * t;
        let by = low.y + (tip.y - low.y) * t;
        cv.tri_sym(
            pt(bx - 1.2, by - 1.0),
            pt(bx + 1.2, by - 1.0),
            pt(bx + 0.4, by + 2.0 * s),
            M::Wing,
        );
    }
    cv.part();
    cv.capsule_sym(
        body_rx * 0.35,
        body_y + body_ry * 0.8,
        body_rx * 0.35,
        g - 0.8,
        (0.7 * s).max(0.6),
        M::Accent,
    );
    cv.capsule_sym(
        body_rx * 0.35,
        g - 0.6,
        body_rx * 0.35 + 1.6 * s,
        g - 0.6,
        0.6,
        M::Accent,
    );
    let body_z = cv.part();
    cv.ellipse(MID_X, body_y, body_rx, body_ry, M::Body);
    cv.part();
    cv.ellipse(MID_X, head_y, head_r * 1.05, head_r, M::Body);
    // The beak, below the eyes.
    cv.part();
    let bl = (ge.f("beak", 1.5, 3.2) * s).max(1.2);
    let by = head_y + head_r * 0.25;
    cv.tri(
        pt(MID_X - bl * 0.7, by),
        pt(MID_X + bl * 0.7, by),
        pt(MID_X, by + bl * 1.4),
        M::Accent,
    );
    Anatomy {
        head_x: MID_X,
        head_y: head_y - head_r * 0.15,
        head_rx: head_r * 1.05,
        head_ry: head_r,
        body_y,
        body_rx,
        body_ry,
        ground: g,
        body_z,
        belly: Box::new(ellipse_test(
            MID_X,
            body_y + body_ry * 0.25,
            body_rx * 0.6,
            body_ry * 0.6,
        )),
    }
}

fn draw_blob(cv: &mut Canvas, ge: &Genome, sp: &SpriteSpec, s: f64, g: f64) -> Anatomy {
    let rx = ge.f("bodyRx", 8.0, 12.5) * s;
    let ry = ge.f("bodyRy", 7.0, 10.5) * s;
    let cy = g - ry;
    draw_tail(cv, ge, sp, s, MID_X + rx * 0.6, cy, rx);
    if ge.chance("nubs", 0.6) {
        cv.part();
        cv.ellipse_sym(
            rx * 0.95,
            cy + ry * 0.2,
            1.8 * s + 0.6,
            1.4 * s + 0.6,
            M::Body,
        );
    }
    let body_z = cv.part();
    cv.ellipse(MID_X, cy, rx, ry, M::Body);
    // A flat bottom where it sits.
    cv.ellipse(MID_X, g - ry * 0.25, rx * 0.95, ry * 0.3, M::Body);
    if ge.chance("drips", 0.45) {
        let n = 1 + ge.n("dripN", 2);
        for i in 0..n {
            let dx = rx * (0.3 + 0.25 * i as f64);
            cv.ellipse_sym(dx, g + 0.2, 1.1, 1.3, M::Body);
        }
    }
    Anatomy {
        head_x: MID_X,
        head_y: cy - ry * 0.15,
        head_rx: rx * 0.8,
        head_ry: ry * 0.6,
        body_y: cy,
        body_rx: rx,
        body_ry: ry,
        ground: g,
        body_z,
        belly: Box::new(ellipse_test(MID_X, cy + ry * 0.55, rx * 0.6, ry * 0.4)),
    }
}

fn draw_insect(cv: &mut Canvas, ge: &Genome, sp: &SpriteSpec, s: f64, hs: f64, g: f64) -> Anatomy {
    let ab_rx = ge.f("abRx", 5.5, 8.5) * s;
    let ab_ry = ge.f("abRy", 4.5, 7.0) * s;
    let ab_y = g - ab_ry - 0.5;
    let th_r = ge.f("thR", 3.2, 4.8) * s;
    let th_y = ab_y - ab_ry * 0.75 - th_r * 0.4;
    let head_r = ge.f("headR", 3.5, 5.0) * s * hs;
    let head_rx = head_r * ge.f("headW", 1.1, 1.4);
    let head_y = th_y - th_r * 0.7 - head_r * 0.6;

    if ge.chance("wings", 0.6) || sp.tier == 2 {
        cv.part();
        let wl = ge.f("wingLen", 6.0, 11.0) * s;
        cv.ellipse_sym(
            th_r + wl * 0.45,
            th_y - wl * 0.35,
            wl * 0.55,
            wl * 0.32,
            M::Wing,
        );
        if ge.chance("wings2", 0.5) {
            cv.ellipse_sym(
                th_r + wl * 0.3,
                th_y + wl * 0.25,
                wl * 0.38,
                wl * 0.24,
                M::Wing,
            );
        }
    }
    draw_tail(
        cv,
        ge,
        sp,
        s,
        MID_X + ab_rx * 0.4,
        ab_y + ab_ry * 0.5,
        ab_rx * 0.6,
    );
    cv.part();
    let leg_r = (0.65 * s).max(0.55);
    for i in 0..3 {
        let fy = th_y - th_r * 0.2 + i as f64 * th_r * 0.55;
        let out = th_r + ge.f("legOut", 2.5, 5.0) * s;
        cv.capsule_sym(th_r * 0.6, fy, out, fy + 1.5 * s, leg_r, M::Body);
        cv.capsule_sym(
            out,
            fy + 1.5 * s,
            out + 0.5,
            g - 0.8 - (2 - i) as f64 * 0.4,
            leg_r,
            M::Body,
        );
    }
    let body_z = cv.part();
    cv.ellipse(MID_X, ab_y, ab_rx, ab_ry, M::Body);
    cv.part();
    cv.ellipse(MID_X, th_y, th_r * 1.1, th_r, M::Body);
    cv.part();
    cv.ellipse(MID_X, head_y, head_rx, head_r, M::Body);
    if ge.chance("mandibles", 0.4) {
        cv.part();
        cv.capsule_sym(
            head_rx * 0.35,
            head_y + head_r * 0.8,
            head_rx * 0.1,
            head_y + head_r * 1.3,
            0.6,
            M::Accent,
        );
    }
    let abdomen = ellipse_test(MID_X, ab_y, ab_rx, ab_ry);
    Anatomy {
        head_x: MID_X,
        head_y,
        head_rx,
        head_ry: head_r,
        body_y: ab_y,
        body_rx: ab_rx,
        body_ry: ab_ry,
        ground: g,
        body_z,
        belly: Box::new(move |px, py| py as i64 % 3 == 0 && abdomen(px, py)),
    }
}

fn draw_aquatic(cv: &mut Canvas, ge: &Genome, s: f64, g: f64) -> Anatomy {
    let rx = ge.f("bodyRx", 6.0, 9.5) * s;
    let ry = ge.f("bodyRy", 7.0, 10.0) * s;
    let cy = g - ry - 1.5;
    let fin_l = ge.f("finL", 3.5, 7.0) * s;
    cv.part();
    // The tail fin, below.
    cv.tri_sym(
        pt(0.0, cy + ry * 0.7),
        pt(fin_l * 0.9, g + 0.3),
        pt(fin_l * 0.2, g - 0.6),
        M::Wing,
    );
    // The dorsal fin, above.
    cv.tri(
        pt(MID_X - fin_l * 0.35, cy - ry * 0.7),
        pt(MID_X + fin_l * 0.35, cy - ry * 0.7),
        pt(
            MID_X + fin_l * 0.15 * ge.f("dorsalLean", -1.0, 1.0),
            cy - ry - fin_l * 0.9,
        ),
        M::Wing,
    );
    let body_z = cv.part();
    cv.ellipse(MID_X, cy, rx, ry, M::Body);
    cv.part();
    // Side fins.
    cv.tri_sym(
        pt(rx * 0.8, cy - ry * 0.05),
        pt(rx * 0.8, cy + ry * 0.4),
        pt(rx + fin_l, cy + ry * 0.5 - ge.f("finLift", 0.0, 4.0) * s),
        M::Wing,
    );
    if ge.chance("whiskers", 0.35) {
        cv.part();
        cv.capsule_sym(
            rx * 0.35,
            cy + ry * 0.25,
            rx * 0.9,
            cy + ry * 0.5,
            0.55,
            M::Accent,
        );
    }
    Anatomy {
        head_x: MID_X,
        head_y: cy - ry * 0.25,
        head_rx: rx * 0.9,
        head_ry: ry * 0.5,
        body_y: cy,
        body_rx: rx,
        body_ry: ry,
        ground: g,
        body_z,
        belly: Box::new(ellipse_test(MID_X, cy + ry * 0.55, rx * 0.6, ry * 0.45)),
    }
}

fn draw_golem(cv: &mut Canvas, ge: &Genome, sp: &SpriteSpec, s: f64, hs: f64, g: f64) -> Anatomy {
    let leg_h = ge.f("legH", 2.0, 4.0) * s;
    let body_w = ge.f("bodyW", 6.5, 9.5) * s;
    let body_h = ge.f("bodyH", 9.0, 13.0) * s;
    let top = g - leg_h - body_h;
    let head_r = ge.f("headR", 3.2, 4.5) * s * hs;
    let head_y = top - head_r * 0.6;
    let fist = ge.f("fist", 2.5, 4.0) * s;

    draw_tail(
        cv,
        ge,
        sp,
        s,
        MID_X + body_w * 0.6,
        top + body_h * 0.6,
        body_w,
    );
    cv.part();
    cv.capsule_sym(
        body_w * 0.5,
        top + body_h,
        body_w * 0.55,
        g - 1.2 * s,
        (1.8 * s).max(1.2),
        M::Body,
    );
    cv.ellipse_sym(body_w * 0.6, g - 1.0, 2.4 * s + 0.4, 1.2 * s + 0.4, M::Body);
    let body_z = cv.part();
    // A rounded block: a rectangle with ellipse ends.
    cv.fill(
        |px, py| {
            let dx = (px - MID_X).abs() / body_w;
            let dy = (py - (top + body_h / 2.0)).abs() / (body_h / 2.0);
            pow4(dx) + pow4(dy) <= 1.0
        },
        MID_X - body_w,
        top,
        MID_X + body_w,
        top + body_h,
        M::Body,
    );
    cv.part();
    cv.capsule_sym(
        body_w * 0.85,
        top + body_h * 0.2,
        body_w + fist * 0.6,
        top + body_h * 0.6,
        (1.6 * s).max(1.0),
        M::Body,
    );
    cv.ellipse_sym(
        body_w + fist * 0.7,
        top + body_h * 0.75,
        fist,
        fist * 0.95,
        M::Body,
    );
    cv.part();
    cv.ellipse(MID_X, head_y, head_r * 1.15, head_r, M::Body);
    Anatomy {
        head_x: MID_X,
        head_y,
        head_rx: head_r * 1.15,
        head_ry: head_r,
        body_y: top + body_h / 2.0,
        body_rx: body_w,
        body_ry: body_h / 2.0,
        ground: g,
        body_z,
        belly: Box::new(move |px, py| {
            (px - MID_X).abs() < body_w * 0.45 && py > top + body_h * 0.3 && py < top + body_h * 0.8
        }),
    }
}

/// x⁴ by squaring twice, the steps math.Pow takes for it, so a shape's edge lands on the
/// same cells it always has.
fn pow4(x: f64) -> f64 {
    let x2 = x * x;
    x2 * x2
}

fn draw_spirit(cv: &mut Canvas, ge: &Genome, s: f64, g: f64) -> Anatomy {
    let r = ge.f("bodyR", 6.0, 9.0) * s;
    let cy = g - r - ge.f("wisp", 6.0, 10.0) * s;
    let wisp_x = ge.f("wispCurl", -4.0, 4.0) * s;
    let body_z = cv.part();
    // A teardrop: the round head and a wisp tapering down from it.
    cv.ellipse(MID_X, cy, r * ge.f("bodyW", 0.95, 1.15), r, M::Body);
    cv.tri(
        pt(MID_X - r * 0.85, cy + r * 0.3),
        pt(MID_X + r * 0.85, cy + r * 0.3),
        pt(MID_X + wisp_x, g),
        M::Body,
    );
    cv.part();
    let arm_r = (1.1 * s).max(0.8);
    cv.capsule_sym(
        r * 0.8,
        cy + r * 0.4,
        r + ge.f("reach", 1.5, 4.0) * s,
        cy + r * 0.6 + ge.f("armDrop", -3.0, 2.0) * s,
        arm_r,
        M::Body,
    );
    Anatomy {
        head_x: MID_X,
        head_y: cy,
        head_rx: r,
        head_ry: r * 0.9,
        body_y: cy,
        body_rx: r,
        body_ry: r,
        ground: g,
        body_z,
        belly: Box::new(ellipse_test(MID_X, cy + r * 0.6, r * 0.55, r * 0.45)),
    }
}

/// Puts ears, horns, antennae or a crest on top of the head. Later stages grow them longer.
fn draw_headgear(cv: &mut Canvas, ge: &Genome, sp: &SpriteSpec, s: f64, an: &Anatomy) {
    let mut style = EAR_STYLES[ge.weighted("ears", ear_weights(sp.arch.id))];
    if sp.legendary && style == "none" {
        style = "crest";
    }
    let top = an.head_y - an.head_ry;
    let rx = an.head_rx;
    let grow = 1.0 + 0.25 * sp.tier as f64;
    let length = ge.f("earLen", 3.0, 6.5) * s * grow;
    let lean = ge.f("earLean", -1.0, 3.0) * s;
    cv.part();
    match style {
        "pointy" => {
            cv.tri_sym(
                pt(rx * 0.25, top + an.head_ry * 0.3),
                pt(rx * 0.85, top + an.head_ry * 0.55),
                pt(rx * 0.6 + lean, top - length),
                M::Body,
            );
            if ge.chance("innerEar", 0.6) {
                cv.tri_sym(
                    pt(rx * 0.42, top + an.head_ry * 0.2),
                    pt(rx * 0.72, top + an.head_ry * 0.32),
                    pt(rx * 0.6 + lean * 0.85, top - length * 0.6),
                    M::Belly,
                );
            }
        }
        "round" => {
            let r = (ge.f("earR", 1.8, 3.2) * s * grow).max(1.2);
            cv.ellipse_sym(rx * 0.7, top + r * 0.4, r, r, M::Body);
        }
        "long" => cv.capsule_sym(
            rx * 0.35,
            top + 1.5,
            rx * 0.45 + lean,
            top - length * 1.4,
            (1.4 * s).max(1.0),
            M::Body,
        ),
        "horns" => cv.tri_sym(
            pt(rx * 0.25, top + 1.8),
            pt(rx * 0.6, top + 1.8),
            pt(rx * 0.55 + lean * 1.3, top - length),
            M::Accent,
        ),
        "antennae" => {
            let tx = rx * 0.5 + lean * 1.2;
            cv.capsule_sym(rx * 0.2, top + 1.0, tx, top - length, 0.55, M::Body);
            cv.ellipse_sym(tx, top - length, 1.3, 1.3, M::Accent);
        }
        "crest" => {
            let n = 1 + ge.n("crestN", 3);
            for i in 0..n {
                let dx = i as f64 * 1.6 * s;
                let l = length * (1.0 - 0.2 * i as f64);
                cv.tri_sym(
                    pt(dx - 1.3, top + 1.5),
                    pt(dx + 1.3, top + 1.5),
                    pt(dx + lean * 0.3 * i as f64, top - l),
                    M::Accent,
                );
            }
        }
        "unicorn" => cv.tri(
            pt(MID_X - 1.3, top + 1.2),
            pt(MID_X + 1.3, top + 1.2),
            pt(MID_X, top - length * 1.2),
            M::Accent,
        ),
        _ => {}
    }
    // Final stages and legendaries grow spikes along the shoulders.
    if (sp.tier == 2 || sp.legendary) && ge.chance("spikes", 0.5) && !sp.arch.floats {
        cv.part();
        for i in 0..2 {
            let dx = an.body_rx * (0.45 + 0.25 * i as f64);
            let y = an.body_y - an.body_ry * (0.85 - 0.25 * i as f64);
            cv.tri_sym(
                pt(dx - 1.2, y + 1.0),
                pt(dx + 1.2, y + 1.0),
                pt(dx + 0.8, y - 2.5 * s),
                M::Accent,
            );
        }
    }
}

fn draw_pattern(cv: &mut Canvas, ge: &Genome, an: &Anatomy) {
    match ["none", "none", "spots", "stripes", "mask", "socks"][ge.n("pattern", 6) as usize] {
        "spots" => {
            let n = 1 + ge.n("spotN", 3);
            for i in 0..n {
                let letter = char::from(b'a' + i as u8);
                let dx = ge.f(&format!("spotX{letter}"), 1.0, an.body_rx * 0.8);
                let y = an.body_y
                    + ge.f(
                        &format!("spotY{letter}"),
                        -an.body_ry * 0.6,
                        an.body_ry * 0.6,
                    );
                let r = ge.f(&format!("spotR{letter}"), 0.8, 1.6);
                let left = ellipse_test(MID_X + dx, y, r, r);
                let right = ellipse_test(MID_X - dx, y, r, r);
                cv.paint(|px, py, _| left(px, py), M::Pattern, &[M::Body]);
                cv.paint(|px, py, _| right(px, py), M::Pattern, &[M::Body]);
            }
        }
        "stripes" => {
            let period = 3 + ge.n("stripeP", 2);
            cv.paint(
                |_, py, _| py as i64 % period == 0 && (py - an.body_y).abs() < an.body_ry * 0.8,
                M::Pattern,
                &[M::Body],
            );
        }
        "mask" => cv.paint(
            |px, py, _| (py - an.head_y).abs() < 1.6 && (px - an.head_x).abs() < an.head_rx,
            M::Pattern,
            &[M::Body],
        ),
        "socks" => cv.paint(|_, py, _| py > an.ground - 2.2, M::Pattern, &[M::Body]),
        _ => {}
    }
}

fn draw_face(cv: &mut Canvas, ge: &Genome, sp: &SpriteSpec, an: &Anatomy) {
    let size: i64 = if sp.tier == 0 || an.head_rx > 6.5 {
        3
    } else {
        2
    };
    // ex is the left eye's outer column; its inner column stays left of 19 so the two eyes
    // never meet in the middle.
    let ex = ((MID_X - an.head_rx * ge.f("eyeSpread", 0.32, 0.5) - size as f64 / 2.0).round()
        as i64)
        .min(18 - size);
    let ey = (an.head_y + an.head_ry * ge.f("eyeY", -0.15, 0.12)).round() as i64;
    let mut style = ["round", "round", "dot", "fierce", "sleepy"][ge.n("eyes", 5) as usize];
    if sp.tier == 0 && style == "fierce" {
        style = "round";
    }
    // x runs inward from the outer edge of the left eye; dot mirrors it to the right eye.
    match style {
        "dot" => {
            for dy in 0..size {
                for dx in 0..size - 1 {
                    cv.dot(ex + dx, ey + dy, M::Pupil);
                }
            }
            cv.dot(ex, ey, M::Shine);
        }
        "sleepy" => {
            for dx in -1..size {
                cv.dot(ex + dx, ey + 1, M::Pupil);
            }
        }
        _ => {
            for dy in 0..=size {
                for dx in 0..size {
                    cv.dot(ex + dx, ey + dy, M::EyeWhite);
                }
            }
            for dy in 1..=size {
                cv.dot(ex + size - 1, ey + dy, M::Pupil);
                if size == 3 {
                    cv.dot(ex + size - 2, ey + dy, M::Pupil);
                }
            }
            cv.dot(ex + size - 1, ey + 1, M::Shine);
            if style == "fierce" {
                cv.dot(ex + size - 1, ey, M::Pupil);
                cv.dot(ex + size - 2, ey, M::Pupil);
            }
        }
    }
    // A bird's beak is its mouth.
    let my = if sp.arch.id == "avian" {
        -1
    } else {
        ey + size + 1
    };
    if my > 0 {
        match ["smile", "line", "fang", "open", "none"][ge.n("mouth", 5) as usize] {
            "smile" => {
                cv.dot(19, my, M::Mouth);
                cv.dot(18, my - 1, M::Mouth);
            }
            "line" => cv.dot(19, my, M::Mouth),
            "fang" => {
                cv.dot(19, my, M::Mouth);
                cv.dot(18, my, M::Mouth);
                if cv.at(18, my + 1).mat != M::Empty {
                    cv.c[(my + 1) as usize][18].mat = M::EyeWhite;
                }
            }
            "open" => {
                cv.dot(19, my, M::Mouth);
                cv.dot(19, my + 1, M::Cheek);
            }
            _ => {}
        }
    }
    if ge.chance("cheeks", 0.3) || sp.primary.id == "electric" || sp.primary.id == "fairy" {
        cv.dot(ex - 1, ey + size + 1, M::Cheek);
        cv.dot(ex, ey + size + 1, M::Cheek);
    }
}
