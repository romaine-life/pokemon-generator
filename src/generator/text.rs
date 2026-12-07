//! Moves and dex entries.

use super::rng::{Rng, clamp};
use super::types::{ElemType, TYPES, type_by_id};
use super::{Family, Move, Stat, type_ref};

const PHYSICAL_WORDS: &[&str] = &[
    "Fang", "Claw", "Rush", "Slam", "Kick", "Lash", "Crash", "Bite", "Strike", "Tackle", "Fist",
    "Charge",
];
const SPECIAL_WORDS: &[&str] = &[
    "Beam", "Burst", "Wave", "Pulse", "Storm", "Spiral", "Orb", "Ray", "Cannon", "Breath", "Nova",
    "Blast",
];
const STATUS_WORDS: &[&str] = &[
    "Dance", "Veil", "Shroud", "Song", "Glare", "Ward", "Focus", "Mist", "Howl", "Lullaby",
    "Trick", "Bloom",
];

const PHYSICAL_EFFECTS: &[&str] = &[
    "May make the target flinch.",
    "A high critical-hit ratio.",
    "Hits two times in a row.",
    "Always goes first.",
    "The user takes a little recoil.",
    "Lowers the target's Defense.",
];
const SPECIAL_EFFECTS: &[&str] = &[
    "May lower the target's Sp. Def.",
    "Hits all opponents.",
    "Charges on the first turn, strikes on the second.",
    "Never misses.",
    "Heals the user by half the damage dealt.",
    "May confuse the target.",
];
const STATUS_EFFECTS: &[&str] = &[
    "Sharply raises the user's Attack.",
    "Raises the user's Sp. Atk and Speed.",
    "Lowers the target's accuracy.",
    "Puts the target to sleep.",
    "Protects the user from moves this turn.",
    "Restores half the user's max HP.",
    "Raises Defense and Sp. Def.",
];

pub(crate) fn moves(f: &Family, g: &mut Rng, tier: usize, st: &[Stat]) -> Vec<Move> {
    // Physical or special, leaning on whichever attack stat is higher.
    let mut physical = 0.5;
    let (atk, spa) = (st[1].value, st[3].value);
    if atk + spa > 0 {
        physical = clamp(atk as f64 / (atk + spa) as f64 * 1.4 - 0.2, 0.15, 0.85);
    }
    let normal = type_by_id("normal").expect("the normal type");
    let mut move_types = [f.primary, f.primary, normal];
    if let Some(second) = f.secondary {
        move_types[2] = second;
    } else if g.chance(0.5) {
        move_types[2] = g.pick(&TYPES);
    }
    let mut used = Vec::new();
    let mut out = Vec::new();
    for (i, t) in move_types.into_iter().enumerate() {
        let category = if g.chance(physical) {
            "Physical"
        } else {
            "Special"
        };
        out.push(attack(g, t, category, tier as i64, i as i64, &mut used));
    }
    out.push(status(g, f.primary, &mut used));
    out
}

fn attack(
    g: &mut Rng,
    t: &'static ElemType,
    category: &'static str,
    tier: i64,
    slot: i64,
    used: &mut Vec<String>,
) -> Move {
    let (words, effects) = if category == "Physical" {
        (PHYSICAL_WORDS, PHYSICAL_EFFECTS)
    } else {
        (SPECIAL_WORDS, SPECIAL_EFFECTS)
    };
    let name = unique_name(g, t, words, used);
    // 40 to 120.
    let power = 5 * g.intn(8 + tier * 2 + slot, (14 + tier * 4 + slot * 2).min(24));
    let accuracy = accuracy(g, power);
    let description = if g.chance(0.6) {
        g.pick(effects).to_string()
    } else {
        format!("A {} attack.", describe_power(power).to_lowercase())
    };
    Move {
        name,
        r#type: type_ref(t),
        category,
        power,
        accuracy,
        pp: pp(power),
        description,
    }
}

fn status(g: &mut Rng, t: &'static ElemType, used: &mut Vec<String>) -> Move {
    let name = unique_name(g, t, STATUS_WORDS, used);
    let pp = 5 * g.intn(2, 6);
    let description = g.pick(STATUS_EFFECTS).to_string();
    Move {
        name,
        r#type: type_ref(t),
        category: "Status",
        power: 0,
        accuracy: 100,
        pp,
        description,
    }
}

fn unique_name(g: &mut Rng, t: &ElemType, words: &[&str], used: &mut Vec<String>) -> String {
    loop {
        let first = g.pick(t.move_words);
        let name = format!("{first} {}", g.pick(words));
        if !used.contains(&name) {
            used.push(name.clone());
            return name;
        }
    }
}

fn accuracy(g: &mut Rng, power: i64) -> i64 {
    if power >= 100 {
        return 5 * g.intn(14, 18);
    }
    5 * g.intn(18, 20)
}

fn pp(power: i64) -> i64 {
    match power {
        100.. => 5,
        80.. => 10,
        60.. => 15,
        _ => 25,
    }
}

fn describe_power(power: i64) -> &'static str {
    match power {
        110.. => "Devastating",
        90.. => "Powerful",
        60.. => "Solid",
        _ => "Quick, light",
    }
}

const OPENINGS: &[&str] = &[
    "It lives %s.",
    "It is usually found %s.",
    "Wild ones gather %s.",
    "Travelers spot it %s.",
];
const QUIRKS: &[&str] = &[
    "Its %s are softer than they look.",
    "It is very proud of its %s and cleans them constantly.",
    "Researchers still argue about what its %s are for.",
    "Its %s glow faintly when it is happy.",
    "Children in nearby towns trade drawings of its %s.",
    "It shows off its %s to impress others of its kind.",
];
const STAGE_LINES: [&[&str]; 3] = [
    &[
        "It is curious about everything and easily startled.",
        "It sticks close to its parents until it learns to forage.",
        "It tumbles over its own feet when it gets excited.",
    ],
    &[
        "It has grown bold and likes to test its strength.",
        "It wanders far from home to find stronger rivals.",
        "Its temper is short, but it is fiercely loyal.",
    ],
    &[
        "It is calm and wise, and it rarely needs to fight.",
        "Just its presence is enough to make rivals back down.",
        "It watches over the young ones in its territory.",
    ],
];
const LEGEND_LINES: &[&str] = &[
    "Legends say it shaped the land long before people lived there.",
    "Only a handful of people claim to have seen it, and none agree on what it looked like.",
    "Old songs say it wakes once every thousand years.",
];

pub(crate) fn entry(f: &Family, g: &mut Rng, name: &str, stage: i64) -> String {
    let opening = g.pick(OPENINGS);
    let mut b = opening.replacen("%s", g.pick(f.primary.habitats), 1);
    b.push(' ');
    let mut behavior = *g.pick(f.primary.behaviors);
    if let Some(second) = f.secondary
        && g.chance(0.5)
    {
        behavior = g.pick(second.behaviors);
    }
    b.push_str(&format!("{name} {behavior}."));
    b.push(' ');
    if f.legendary {
        b.push_str(g.pick(LEGEND_LINES));
    } else if g.chance(0.5) {
        let quirk = g.pick(QUIRKS);
        b.push_str(&quirk.replacen("%s", g.pick(f.arch.parts), 1));
    } else {
        let mut line = stage;
        if f.stages == 2 && stage == 2 {
            line = 3;
        }
        if f.stages == 1 {
            line = 2;
        }
        b.push_str(g.pick(STAGE_LINES[(line - 1) as usize]));
    }
    b
}
