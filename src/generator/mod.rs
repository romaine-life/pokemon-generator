//! Invents creatures. Everything about one comes from its seed, so a seed is a permanent
//! address for it: the same seed (and type lock) always gives the same creature.

mod archetypes;
mod canvas;
mod color;
mod png;
mod rng;
mod sprite;
#[cfg(test)]
mod tests;
mod text;
mod types;

use serde::{Serialize, Serializer};

use archetypes::{ARCHETYPES, Archetype};
pub use color::Sprite;
use color::render_sprite;
use rng::{Rng, clamp};
use sprite::SpriteSpec;
use types::{ElemType, TYPES, type_by_id};

/// Names the generator. Changing what a seed produces is a new version.
pub const VERSION: &str = "1";

/// Picks a creature. `seed` is any text; `type_lock`, when set, locks the primary type;
/// `stage`, when set (1 to 3), picks a stage of the evolution line instead of the seed's own
/// pick.
#[derive(Clone, Debug, Default)]
pub struct Options {
    pub seed: String,
    pub type_lock: String,
    pub stage: i64,
}

/// A passive trait a creature can have.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Ability {
    pub name: &'static str,
    pub description: &'static str,
    #[serde(skip_serializing_if = "is_false")]
    pub hidden: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct TypeRef {
    pub id: &'static str,
    pub name: &'static str,
    pub color: &'static str,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Stat {
    pub id: &'static str,
    pub name: &'static str,
    pub value: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Move {
    pub name: String,
    pub r#type: TypeRef,
    /// Physical, Special or Status.
    pub category: &'static str,
    #[serde(skip_serializing_if = "is_zero")]
    pub power: i64,
    pub accuracy: i64,
    pub pp: i64,
    pub description: String,
}

/// One stage of the line, with its sprite for the evolution strip.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Evolution {
    pub stage: i64,
    pub name: String,
    pub number: i64,
    /// How the previous stage becomes this one.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub how: String,
    pub sprite: Sprite,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Monster {
    pub version: &'static str,
    pub seed: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub type_lock: String,
    pub number: i64,
    pub name: String,
    pub category: String,
    pub types: Vec<TypeRef>,
    pub body_plan: &'static str,
    pub stage: i64,
    pub stages: i64,
    pub legendary: bool,
    pub shiny: bool,
    #[serde(rename = "heightM", serialize_with = "number")]
    pub height_m: f64,
    #[serde(rename = "weightKg", serialize_with = "number")]
    pub weight_kg: f64,
    pub abilities: Vec<Ability>,
    pub stats: Vec<Stat>,
    pub total: i64,
    pub moves: Vec<Move>,
    pub entry: String,
    pub sprite: Sprite,
    pub evolution: Vec<Evolution>,
}

fn is_false(b: &bool) -> bool {
    !b
}

fn is_zero(n: &i64) -> bool {
    *n == 0
}

/// A whole number of meters or kilograms is written without a fraction (`2`, not `2.0`), as
/// the API always has.
fn number<S: Serializer>(v: &f64, s: S) -> Result<S::Ok, S::Error> {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        s.serialize_i64(*v as i64)
    } else {
        s.serialize_f64(*v)
    }
}

/// What every stage of an evolution line shares.
pub(crate) struct Family {
    key: String,
    arch: &'static Archetype,
    primary: &'static ElemType,
    secondary: Option<&'static ElemType>,
    stages: i64,
    legendary: bool,
    shiny: bool,
    number: i64,
    prefix: &'static str,
    link: &'static str,
    stat_weight: [f64; 6],
    abilities: Vec<Ability>,
    levels: [i64; 3],
}

/// Makes seeds that differ only in case or surrounding space the same seed: lower case, runs
/// of space as one, at most 64 bytes.
pub fn normalize_seed(seed: &str) -> String {
    let lower: String = seed.chars().flat_map(char::to_lowercase).collect();
    let mut seed = lower.split_whitespace().collect::<Vec<_>>().join(" ");
    if seed.len() > 64 {
        let mut end = 64;
        while !seed.is_char_boundary(end) {
            end -= 1;
        }
        seed.truncate(end);
    }
    seed
}

/// Whether `id` names a type ("" means no lock).
pub fn valid_type(id: &str) -> bool {
    id.is_empty() || type_by_id(id).is_some()
}

/// The eighteen types in order.
pub fn types() -> Vec<TypeRef> {
    TYPES.iter().map(type_ref).collect()
}

pub(crate) fn type_ref(t: &ElemType) -> TypeRef {
    TypeRef {
        id: t.id,
        name: t.name,
        color: t.color,
    }
}

fn new_family(seed: &str, lock: &str) -> Family {
    let key = format!("v{VERSION}|{seed}|{lock}");
    let mut g = Rng::new(&["family", &key]);
    let legendary = g.chance(0.03);
    let shiny = Rng::new(&["shiny", &key]).chance(1.0 / 64.0);

    // The body plan, leaning toward ones that suit a locked type.
    let weights: Vec<f64> = ARCHETYPES
        .iter()
        .map(|a| {
            a.affinity
                .iter()
                .fold(1.0, |w, t| if *t == lock { w + 1.5 } else { w })
        })
        .collect();
    let arch = &ARCHETYPES[g.weighted(&weights)];

    let primary = match type_by_id(lock) {
        Some(t) => t,
        None => {
            let tw: Vec<f64> = TYPES
                .iter()
                .map(|t| {
                    arch.affinity
                        .iter()
                        .fold(1.0, |w, a| if *a == t.id { w + 2.5 } else { w })
                })
                .collect();
            &TYPES[g.weighted(&tw)]
        }
    };
    let dual = if legendary { 0.7 } else { 0.4 };
    let mut secondary = None;
    if g.chance(dual) {
        if arch.id == "avian" && primary.id != "flying" && g.chance(0.6) {
            secondary = type_by_id("flying");
        } else {
            let mut second = g.pick(&TYPES);
            while second.id == primary.id {
                second = g.pick(&TYPES);
            }
            secondary = Some(second);
        }
    }

    let stages = if legendary {
        1
    } else {
        1 + g.weighted(&[15.0, 30.0, 55.0]) as i64
    };
    let number = g.intn(1, 9999 - stages);
    let prefix = *g.pick(primary.prefixes);
    let link = *g.pick(&["a", "o", "i", "e", "u", "a", "o"]);
    let levels = [0, g.intn(14, 26), g.intn(32, 44)];

    let mut stat_weight = [0.0; 6];
    for (i, w) in arch.stats.iter().enumerate() {
        stat_weight[i] = w * g.float(0.65, 1.4);
    }
    let mut abilities = vec![*g.pick(primary.abilities)];
    if let Some(second) = secondary
        && g.chance(0.6)
    {
        abilities.push(*g.pick(second.abilities));
    } else if g.chance(0.5) {
        loop {
            let a = *g.pick(primary.abilities);
            if a.name != abilities[0].name {
                abilities.push(a);
                break;
            }
        }
    }
    let mut hidden = *g.pick(HIDDEN_ABILITIES);
    hidden.hidden = true;
    abilities.push(hidden);
    Family {
        key,
        arch,
        primary,
        secondary,
        stages,
        legendary,
        shiny,
        number,
        prefix,
        link,
        stat_weight,
        abilities,
        levels,
    }
}

impl Family {
    /// A stage's size: first, middle or final.
    fn tier(&self, stage: i64) -> usize {
        if self.legendary {
            2
        } else if self.stages == 1 {
            1
        } else if self.stages == 2 {
            [0, 2][(stage - 1) as usize]
        } else {
            (stage - 1) as usize
        }
    }

    fn spec(&self, stage: i64) -> SpriteSpec {
        SpriteSpec {
            family: self.key.clone(),
            arch: self.arch,
            primary: self.primary,
            secondary: self.secondary,
            tier: self.tier(stage),
            legendary: self.legendary,
            shiny: self.shiny,
        }
    }

    fn name(&self, stage: i64) -> String {
        let mut g = Rng::new(&["name", &self.key, &stage.to_string()]);
        let ending = g.pick(self.arch.endings[self.tier(stage)]);
        join_name(self.prefix, self.link, ending)
    }
}

/// Joins a type fragment and a body ending into one pronounceable name.
fn join_name(prefix: &str, link: &str, ending: &str) -> String {
    let is_vowel = |r: u8| b"aeiouy".contains(&r);
    let (last, first) = (prefix.as_bytes()[prefix.len() - 1], ending.as_bytes()[0]);
    let mut prefix = prefix.to_string();
    let mut ending = ending;
    if is_vowel(last) && is_vowel(first) {
        ending = &ending[1..];
    } else if !is_vowel(last) && !is_vowel(first) && last != first {
        prefix.push_str(link);
    } else if last == first {
        ending = &ending[1..];
    }
    let mut name = prefix + ending;
    name.truncate(12);
    let mut chars = name.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().chain(chars).collect(),
        None => name,
    }
}

/// Makes the creature the options pick.
pub fn generate(o: &Options) -> Monster {
    let seed = normalize_seed(&o.seed);
    let f = new_family(&seed, &o.type_lock);
    let mut stage = o.stage;
    if stage < 1 || stage > f.stages {
        stage = 1 + Rng::new(&["stage", &f.key]).intn(0, f.stages - 1);
    }
    let mut g = Rng::new(&["stage", &f.key, &stage.to_string()]);
    let tier = f.tier(stage);
    let size = [0.45, 0.75, 1.0][tier];

    let mut types = vec![type_ref(f.primary)];
    if let Some(second) = f.secondary {
        types.push(type_ref(second));
    }
    let mut category = format!("{} {}", g.pick(f.primary.category), g.pick(f.arch.nouns));
    if f.legendary {
        let word = g.pick(&["Eternal", "Primordial", "Sovereign", "Celestial", "Mythic"]);
        category = format!("{word} {}", g.pick(f.arch.nouns));
    }
    let mut height_m = (f.arch.height * size * g.float(0.75, 1.3) * 10.0).round() / 10.0;
    let mut weight_kg =
        (f.arch.weight * size * size * size * g.float(0.6, 1.4) * 10.0).round() / 10.0;
    if f.legendary {
        height_m = (height_m * 1.8 * 10.0).round() / 10.0;
        weight_kg = (weight_kg * 4.0 * 10.0).round() / 10.0;
    }
    let height_m = height_m.max(0.1);
    let weight_kg = weight_kg.max(0.1);

    let name = f.name(stage);
    let (stats, total) = stats(&f, &mut g, tier);
    let moves = text::moves(&f, &mut g, tier, &stats);
    let entry = text::entry(&f, &mut g, &name, stage);
    let sprite = render_sprite(&f.spec(stage));

    let mut evolution = Vec::new();
    for st in 1..=f.stages {
        let mut how = String::new();
        if st > 1 {
            how = format!("Lv. {}", f.levels[(st - 1) as usize]);
            if Rng::new(&["how", &f.key, &st.to_string()]).chance(0.2) {
                how = Rng::new(&["item", &f.key, &st.to_string()])
                    .pick(&evolution_items(f.primary))
                    .clone();
            }
        }
        evolution.push(Evolution {
            stage: st,
            name: f.name(st),
            number: f.number + st - 1,
            how,
            sprite: if st == stage {
                sprite.clone()
            } else {
                render_sprite(&f.spec(st))
            },
        });
    }

    Monster {
        version: VERSION,
        seed,
        type_lock: o.type_lock.clone(),
        number: f.number + stage - 1,
        name,
        category,
        types,
        body_plan: f.arch.id,
        stage,
        stages: f.stages,
        legendary: f.legendary,
        shiny: f.shiny,
        height_m,
        weight_kg,
        abilities: f.abilities.clone(),
        stats,
        total,
        moves,
        entry,
        sprite,
        evolution,
    }
}

const STAT_NAMES: [[&str; 2]; 6] = [
    ["hp", "HP"],
    ["atk", "Attack"],
    ["def", "Defense"],
    ["spa", "Sp. Atk"],
    ["spd", "Sp. Def"],
    ["spe", "Speed"],
];

fn stats(f: &Family, g: &mut Rng, tier: usize) -> (Vec<Stat>, i64) {
    let total = if f.legendary {
        g.float(580.0, 690.0)
    } else if f.stages == 1 {
        g.float(430.0, 500.0)
    } else {
        // All three are drawn, whichever the tier takes, as they always have been.
        let by_tier = [
            g.float(280.0, 330.0),
            g.float(390.0, 445.0),
            g.float(490.0, 550.0),
        ];
        by_tier[tier]
    };
    let sum = f.stat_weight.iter().fold(0.0, |a, w| a + w);
    let mut out = Vec::with_capacity(6);
    let mut got = 0;
    for (i, w) in f.stat_weight.iter().enumerate() {
        let v = clamp(total * w / sum * g.float(0.92, 1.08), 5.0, 255.0).round() as i64;
        out.push(Stat {
            id: STAT_NAMES[i][0],
            name: STAT_NAMES[i][1],
            value: v,
        });
        got += v;
    }
    (out, got)
}

fn evolution_items(t: &ElemType) -> Vec<String> {
    vec![
        format!("{} Stone", t.move_words[0]),
        "Moon Shard".to_string(),
        "Friendship".to_string(),
        "Trade".to_string(),
        "Level up at night".to_string(),
        format!("{} Charm", t.name),
    ]
}

const HIDDEN_ABILITIES: &[Ability] = &[
    ab(
        "Late Bloomer",
        "Its stats rise a little each turn it stays in battle.",
    ),
    ab(
        "Curious Nose",
        "Sniffs out the opponent's held item when it enters battle.",
    ),
    ab("Lucky Charm", "Its moves land critical hits more often."),
    ab(
        "Stage Fright",
        "Speed rises sharply when it's the last one standing.",
    ),
    ab("Snack Pouch", "Eats its berry earlier than usual."),
    ab(
        "Mirror Coat",
        "Bounces back the first status move used on it.",
    ),
    ab("Thick Skull", "Takes no recoil and can't be confused."),
    ab("Moonwalker", "Raises evasion each time it switches in."),
];

const fn ab(name: &'static str, description: &'static str) -> Ability {
    Ability {
        name,
        description,
        hidden: false,
    }
}
