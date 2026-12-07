//! The nine body plans.

/// A body plan: how the sprite is built, what its name sounds like, and how its stats lean.
pub(crate) struct Archetype {
    pub id: &'static str,
    /// Name endings by size: index 0 for a first stage, 2 for a final one.
    pub endings: [&'static [&'static str]; 3],
    /// The second word of the category.
    pub nouns: &'static [&'static str],
    /// Stat weights: HP, Attack, Defense, Sp. Atk, Sp. Def, Speed.
    pub stats: [f64; 6],
    /// Types this body plan suits, picked more often with it.
    pub affinity: &'static [&'static str],
    /// Meters at full size.
    pub height: f64,
    /// Kilograms at full size.
    pub weight: f64,
    pub floats: bool,
    /// Body parts the dex entry can mention, all plural.
    pub parts: &'static [&'static str],
}

pub(crate) static ARCHETYPES: [Archetype; 9] = [
    Archetype {
        id: "biped",
        endings: [
            &["kin", "tot", "pip", "imp", "let", "bit"],
            &["chap", "ling", "kid", "scout", "nik", "o"],
            &["lord", "king", "champ", "titan", "mancer", "ius"],
        ],
        nouns: &["Imp", "Scout", "Sprite", "Knight", "Rascal", "Monarch"],
        stats: [1.0, 1.1, 1.0, 1.1, 1.0, 1.0],
        affinity: &["fighting", "psychic", "fire", "fairy", "dark", "normal"],
        height: 1.5,
        weight: 55.0,
        floats: false,
        parts: &["hands", "arms", "eyes"],
    },
    Archetype {
        id: "quadruped",
        endings: [
            &["pup", "kit", "cub", "fawn", "paw", "nip"],
            &["hound", "lynx", "stag", "boar", "pard", "ox"],
            &["fang", "mane", "horn", "beast", "thane", "ram"],
        ],
        nouns: &["Pup", "Hound", "Fawn", "Beast", "Mane", "Prowler"],
        stats: [1.0, 1.2, 1.0, 0.9, 0.9, 1.2],
        affinity: &[
            "fire", "ground", "normal", "electric", "dark", "ice", "grass",
        ],
        height: 1.4,
        weight: 90.0,
        floats: false,
        parts: &["paws", "whiskers", "legs"],
    },
    Archetype {
        id: "serpent",
        endings: [
            &["sss", "ling", "worm", "eel", "coil", "nake"],
            &["asp", "viper", "coil", "adder", "slith", "ra"],
            &["boa", "wyrm", "hydra", "naga", "coatl", "basilisk"],
        ],
        nouns: &["Coil", "Serpent", "Viper", "Eel", "Wyrm", "Slither"],
        stats: [1.0, 1.1, 0.9, 1.1, 0.9, 1.1],
        affinity: &["poison", "dragon", "water", "ground", "dark"],
        height: 3.5,
        weight: 70.0,
        floats: false,
        parts: &["coils", "scales", "fangs"],
    },
    Archetype {
        id: "avian",
        endings: [
            &["chick", "peep", "tweet", "fledge", "wren", "it"],
            &["wing", "hawk", "crow", "jay", "swift", "lark"],
            &["talon", "condor", "raptor", "aerie", "phoenix", "gale"],
        ],
        nouns: &["Chick", "Songbird", "Raptor", "Wing", "Talon", "Plume"],
        stats: [0.9, 1.05, 0.85, 1.0, 0.9, 1.4],
        affinity: &[
            "flying", "flying", "flying", "fire", "ice", "electric", "psychic",
        ],
        height: 1.2,
        weight: 30.0,
        floats: false,
        parts: &["wings", "feathers", "talons"],
    },
    Archetype {
        id: "blob",
        endings: [
            &["blob", "drop", "glop", "bean", "mochi", "puff"],
            &["goo", "jelly", "mound", "squish", "lump", "plop"],
            &["gloop", "slurm", "colossus", "mass", "ooze", "dome"],
        ],
        nouns: &["Blob", "Jelly", "Goo", "Puff", "Squish", "Dumpling"],
        stats: [1.5, 0.8, 1.1, 1.0, 1.2, 0.6],
        affinity: &["poison", "water", "fairy", "normal", "psychic", "ice"],
        height: 0.9,
        weight: 40.0,
        floats: false,
        parts: &["bubbles", "squishy sides", "drips"],
    },
    Archetype {
        id: "insect",
        endings: [
            &["grub", "mite", "pupa", "nit", "larv", "bug"],
            &["beetle", "mantis", "moth", "tick", "cada", "chafer"],
            &["scarab", "hornet", "moth", "carapax", "queen", "pede"],
        ],
        nouns: &["Grub", "Beetle", "Moth", "Mantis", "Hornet", "Scarab"],
        stats: [0.8, 1.2, 1.1, 0.9, 0.9, 1.2],
        affinity: &["bug", "bug", "bug", "poison", "steel", "flying", "grass"],
        height: 1.0,
        weight: 25.0,
        floats: false,
        parts: &["antennae", "wings", "legs"],
    },
    Archetype {
        id: "aquatic",
        endings: [
            &["fry", "guppy", "minnow", "fin", "squid", "kelp"],
            &["fin", "carp", "ray", "gill", "pike", "tuna"],
            &["leviathan", "shark", "marlin", "kraken", "orca", "maw"],
        ],
        nouns: &["Minnow", "Fin", "Reef", "Gill", "Deep Sea", "Lagoon"],
        stats: [1.1, 1.0, 1.0, 1.05, 1.0, 1.1],
        affinity: &[
            "water", "water", "water", "ice", "dark", "electric", "poison",
        ],
        height: 1.6,
        weight: 60.0,
        floats: false,
        parts: &["fins", "scales", "gills"],
    },
    Archetype {
        id: "golem",
        endings: [
            &["bit", "chip", "brick", "nugget", "pebb", "lump"],
            &["block", "golem", "tote", "lith", "cairn", "ward"],
            &[
                "colossus", "monolith", "bastion", "fortress", "titan", "ogre",
            ],
        ],
        nouns: &[
            "Brick", "Golem", "Monolith", "Bastion", "Guardian", "Fortress",
        ],
        stats: [1.2, 1.2, 1.5, 0.7, 1.0, 0.5],
        affinity: &[
            "rock", "rock", "steel", "steel", "ground", "ice", "fighting",
        ],
        height: 2.0,
        weight: 300.0,
        floats: false,
        parts: &["arms", "armor plates", "fists"],
    },
    Archetype {
        id: "spirit",
        endings: [
            &["wisp", "boo", "glim", "mote", "puff", "ette"],
            &["shade", "veil", "geist", "lantern", "shroud", "wraith"],
            &[
                "phantasm", "revenant", "banshee", "eidolon", "specter", "requiem",
            ],
        ],
        nouns: &["Wisp", "Lantern", "Veil", "Spirit", "Shroud", "Phantasm"],
        stats: [0.9, 0.8, 0.9, 1.35, 1.2, 1.1],
        affinity: &[
            "ghost", "ghost", "ghost", "psychic", "fairy", "dark", "fire", "ice",
        ],
        height: 1.1,
        weight: 4.0,
        floats: true,
        parts: &["wisps", "eyes", "glowing edges"],
    },
];
