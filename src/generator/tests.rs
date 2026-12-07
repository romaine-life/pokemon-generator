use std::collections::HashSet;

use sha2::Digest;

use super::color::SHADOW_COLOR;
use super::*;

fn opts(seed: &str) -> Options {
    Options {
        seed: seed.to_string(),
        ..Default::default()
    }
}

fn json(m: &Monster) -> String {
    serde_json::to_string(m).unwrap()
}

#[test]
fn same_seed_same_creature() {
    let a = json(&generate(&opts("Nelson")));
    let b = json(&generate(&opts("  nelson  ")));
    assert_eq!(
        a, b,
        "seeds differing only in case and spacing gave different creatures"
    );
    let c = json(&generate(&opts("nelson2")));
    assert_ne!(a, c, "different seeds gave the same creature");
}

/// What a seed gives is its address: shared links and pokosmari's roster name creatures by
/// seed, so these stay as they are within a generator version.
#[test]
fn known_creatures() {
    for (o, name, number, pixels) in [
        (
            opts("nelson"),
            "Pixabit",
            6226,
            "eba6b47532e8029d0c8f40aea00ce40287092acf80e38199bd1c83e1a0332506",
        ),
        (
            Options {
                seed: "Pikachu".to_string(),
                type_lock: "water".to_string(),
                stage: 1,
            },
            "Hydretweet",
            7604,
            "f13d3b7269a175aa264fe99d10bde3a70ba5da6968602accd786075bc519b4f3",
        ),
        // A legendary, with its aura.
        (
            opts("well formed 9"),
            "Breezecondor",
            8930,
            "c2cc03703a0f46578c745da27554c101dad4e2877a9cfc4a5fe7f022a879cc43",
        ),
        // A shiny.
        (
            opts("well formed 23"),
            "Jabugolem",
            2332,
            "4665282c5fad443bcfd87f10a36f3f0fa52b3f97ed547538fdcf930a9ac9cedc",
        ),
    ] {
        let m = generate(&o);
        let got = format!(
            "{:x}",
            sha2::Sha256::digest(format!("{:?}", m.sprite.pixels))
        );
        assert_eq!(
            (m.name.as_str(), m.number, got.as_str()),
            (name, number, pixels),
            "{o:?}"
        );
    }
}

#[test]
fn type_lock() {
    for ty in types() {
        for i in 0..20 {
            let m = generate(&Options {
                seed: format!("lock {i}"),
                type_lock: ty.id.to_string(),
                stage: 0,
            });
            assert_eq!(m.types[0].id, ty.id, "type {} locked", ty.id);
            assert!(
                m.types.len() != 2 || m.types[1].id != ty.id,
                "seed {i}: both types are {}",
                ty.id
            );
        }
    }
    assert!(!valid_type("plasma") && valid_type("") && valid_type("fire"));
}

#[test]
fn stage_pick() {
    for i in 0..200 {
        let seed = format!("stage {i}");
        let m = generate(&opts(&seed));
        assert!(
            m.stage >= 1 && m.stage <= m.stages && m.evolution.len() as i64 == m.stages,
            "{seed}: stage {} of {} with {} evolutions",
            m.stage,
            m.stages,
            m.evolution.len()
        );
        for st in 1..=m.stages {
            let e = generate(&Options {
                seed: seed.clone(),
                stage: st,
                ..Default::default()
            });
            let line = &m.evolution[(st - 1) as usize];
            assert!(
                e.stage == st && e.name == line.name && e.number == line.number,
                "{seed} stage {st}: got {} #{}, the line says {} #{}",
                e.name,
                e.number,
                line.name,
                line.number
            );
        }
    }
}

/// Every creature is complete, readable and fits its sprite grid.
#[test]
fn creatures_are_well_formed() {
    let (mut legendaries, mut shinies) = (0, 0);
    let mut plans = HashSet::new();
    for i in 0..2000 {
        let m = generate(&opts(&format!("well formed {i}")));
        let at = format!("seed {:?} ({})", m.seed, m.name);
        plans.insert(m.body_plan);
        legendaries += m.legendary as i32;
        shinies += m.shiny as i32;

        let n = m.name.len();
        assert!(
            (3..=12).contains(&n)
                && m.name.starts_with(|c: char| c.is_uppercase())
                && m.name.chars().all(char::is_alphabetic),
            "{at}: bad name"
        );
        assert!(
            (1..=9999).contains(&m.number)
                && !m.category.is_empty()
                && !m.entry.is_empty()
                && m.height_m > 0.0
                && m.weight_kg > 0.0,
            "{at}: missing facts"
        );
        assert_eq!(m.stats.len(), 6, "{at}");
        let mut sum = 0;
        for s in &m.stats {
            assert!(
                (5..=255).contains(&s.value),
                "{at}: {} is {}",
                s.name,
                s.value
            );
            sum += s.value;
        }
        assert!(
            sum == m.total && (240..=720).contains(&m.total),
            "{at}: total {}, stats sum to {sum}",
            m.total
        );
        assert_eq!(m.moves.len(), 4, "{at}");
        let mut names = HashSet::new();
        for mv in &m.moves {
            assert!(
                names.insert(mv.name.clone()),
                "{at}: move {} twice",
                mv.name
            );
            assert!(
                (mv.category == "Status") == (mv.power == 0)
                    && mv.power <= 120
                    && (70..=100).contains(&mv.accuracy)
                    && mv.pp >= 5,
                "{at}: bad move {mv:?}"
            );
        }
        let hidden = m.abilities.iter().filter(|a| a.hidden).count();
        assert!(
            hidden == 1 && m.abilities.len() >= 2,
            "{at}: abilities {:?}",
            m.abilities
        );
        check_sprite(&at, &m.sprite);
    }
    assert_eq!(plans.len(), ARCHETYPES.len(), "body plans in 2000 seeds");
    // 3% legendary and 1 in 64 shiny: well inside these bounds over 2000 seeds.
    assert!(
        (20..=110).contains(&legendaries) && (10..=70).contains(&shinies),
        "{legendaries} legendaries and {shinies} shinies in 2000 seeds"
    );
}

fn check_sprite(at: &str, s: &Sprite) {
    assert!(
        s.width == canvas::GRID_W
            && s.height == canvas::GRID_H
            && s.pixels.len() == s.width * s.height
            && s.palette[0] == "#00000000",
        "{at}: sprite shape {}x{}, {} pixels",
        s.width,
        s.height,
        s.pixels.len()
    );
    let mut solid = 0;
    for (i, &p) in s.pixels.iter().enumerate() {
        assert!(
            p < s.palette.len(),
            "{at}: pixel {i} names color {p} of {}",
            s.palette.len()
        );
        if p == 0 || s.palette[p] == SHADOW_COLOR {
            continue;
        }
        solid += 1;
        let (x, y) = (i % s.width, i / s.width);
        assert!(
            x != 0 && y != 0 && x != s.width - 1,
            "{at}: drawn at the grid's edge ({x},{y}): the creature didn't fit"
        );
    }
    assert!(solid >= 80, "{at}: only {solid} pixels drawn");
}

#[test]
fn joins_names() {
    for (prefix, link, ending, want) in [
        ("embr", "a", "pup", "Embrapup"),
        ("aqu", "o", "eel", "Aquel"),
        ("volt", "i", "tot", "Voltot"),
        ("zap", "o", "it", "Zapit"),
        ("thunderstormy", "o", "king", "Thunderstorm"),
    ] {
        assert_eq!(
            join_name(prefix, link, ending),
            want,
            "{prefix} {link} {ending}"
        );
    }
}

#[test]
fn normalizes_seeds() {
    assert_eq!(normalize_seed("  Ash\t KETCHUM \n"), "ash ketchum");
    let long = "é".repeat(40);
    let got = normalize_seed(&long);
    assert!(got.len() <= 64 && long.starts_with(&got) && got.len() == 64);
}

#[test]
fn draws_a_png() {
    let m = generate(&opts("nelson"));
    let png = m.sprite.png(2).unwrap();
    assert!(png.starts_with(b"\x89PNG"));
    assert_eq!(m.sprite.rgba(2).len(), 80 * 80 * 4);
}

/// PREVIEW_OUT=sheet.png cargo test preview_sheet -- --ignored draws a contact sheet of 54
/// creatures, for looking at a sprite change; PREVIEW_LINES=1 draws evolution lines, one
/// family's stages side by side, instead of one creature per seed.
#[test]
#[ignore = "writes a picture to look at; set PREVIEW_OUT"]
fn preview_sheet() {
    let out = std::env::var("PREVIEW_OUT").expect("PREVIEW_OUT names the PNG to write");
    let lines = std::env::var_os("PREVIEW_LINES").is_some();
    const COLS: usize = 9;
    const ROWS: usize = 6;
    const SCALE: usize = 4;
    let cell = canvas::GRID_W * SCALE;
    let (w, h) = (COLS * cell, ROWS * cell);
    let mut sheet = [0xf4u8, 0xf1, 0xe8, 0xff].repeat(w * h);
    for i in 0..COLS * ROWS {
        let o = if lines {
            Options {
                seed: format!("line {}", i / 3),
                stage: (i % 3 + 1) as i64,
                ..Default::default()
            }
        } else {
            opts(&format!("preview {i}"))
        };
        let m = generate(&o);
        let px = m.sprite.rgba(SCALE);
        let (x0, y0) = ((i % COLS) * cell, (i / COLS) * cell);
        for y in 0..cell {
            for x in 0..cell {
                let src = &px[(y * cell + x) * 4..][..4];
                let dst = &mut sheet[((y0 + y) * w + x0 + x) * 4..][..4];
                // Over the paper: the source's alpha blends it in.
                let a = src[3] as u32;
                for c in 0..3 {
                    dst[c] = ((src[c] as u32 * a + dst[c] as u32 * (255 - a)) / 255) as u8;
                }
            }
        }
        println!(
            "{:<10} {:<12} {:<9} {}/{}",
            o.seed, m.name, m.body_plan, m.stage, m.stages
        );
    }
    let file = std::fs::File::create(out).unwrap();
    let mut enc = ::png::Encoder::new(file, w as u32, h as u32);
    enc.set_color(::png::ColorType::Rgba);
    enc.set_depth(::png::BitDepth::Eight);
    enc.write_header()
        .unwrap()
        .write_image_data(&sheet)
        .unwrap();
}
