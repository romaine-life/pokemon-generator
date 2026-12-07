//! The eighteen types and everything generated from each.

use super::Ability;

/// One of the eighteen elemental types and everything generated from it.
pub(crate) struct ElemType {
    pub id: &'static str,
    pub name: &'static str,
    /// The badge color.
    pub color: &'static str,
    /// The creature's body colors: a hue range in degrees, with saturation and lightness ranges.
    pub hue: [f64; 2],
    pub sat: [f64; 2],
    pub light: [f64; 2],
    /// Name fragments.
    pub prefixes: &'static [&'static str],
    /// The first word of a move's name.
    pub move_words: &'static [&'static str],
    /// The first word of a "<word> Pokémon" category.
    pub category: &'static [&'static str],
    pub habitats: &'static [&'static str],
    /// "It <behavior>."
    pub behaviors: &'static [&'static str],
    pub abilities: &'static [Ability],
    /// The decoration at the end of a tail.
    pub tail_tip: &'static str,
}

const fn ab(name: &'static str, description: &'static str) -> Ability {
    Ability {
        name,
        description,
        hidden: false,
    }
}

pub(crate) static TYPES: [ElemType; 18] = [
    ElemType {
        id: "normal",
        name: "Normal",
        color: "#a8a77a",
        hue: [20.0, 45.0],
        sat: [0.15, 0.45],
        light: [0.55, 0.78],
        prefixes: &[
            "fluff", "scamp", "nib", "bun", "tuft", "pud", "chub", "mop", "dapp", "snug",
        ],
        move_words: &[
            "Hyper", "Quick", "Body", "Mega", "Wild", "Double", "Lucky", "Rapid",
        ],
        category: &["Fluff", "Scamper", "Snuggle", "Nibble", "Plain", "Tuft"],
        habitats: &[
            "in tall meadow grass",
            "near busy village roads",
            "under porches and barns",
            "along quiet country paths",
        ],
        behaviors: &[
            "follows travelers for hours hoping to be fed",
            "naps in sunbeams and moves only to follow them",
            "collects shiny pebbles and hides them in its fur",
            "greets every creature it meets with a loud chirp",
        ],
        abilities: &[
            ab(
                "Cozy Coat",
                "Halves damage from the first hit it takes in battle.",
            ),
            ab(
                "Copycat Heart",
                "Becomes the type of the last move that hit it.",
            ),
            ab("Stubborn", "Can't have its stats lowered by opponents."),
        ],
        tail_tip: "tuft",
    },
    ElemType {
        id: "fire",
        name: "Fire",
        color: "#ee8130",
        hue: [0.0, 32.0],
        sat: [0.7, 0.95],
        light: [0.48, 0.6],
        prefixes: &[
            "pyr", "embr", "cind", "blaz", "scor", "igni", "flar", "sear", "smold", "kindl",
        ],
        move_words: &[
            "Ember", "Cinder", "Blaze", "Flare", "Scorch", "Magma", "Pyre", "Smolder",
        ],
        category: &["Ember", "Cinder", "Blaze", "Kindling", "Magma", "Spark"],
        habitats: &[
            "near volcanic vents",
            "in sun-baked canyons",
            "around abandoned forges",
            "on the slopes of smoking mountains",
        ],
        behaviors: &[
            "warms its paws on hot stones before dawn",
            "sneezes sparks when it gets excited",
            "keeps its den warm all winter with its own body heat",
            "dances around campfires and steals the toasted bits",
        ],
        abilities: &[
            ab(
                "Kindling Heart",
                "Fire moves grow stronger when its HP is low.",
            ),
            ab("Ash Cloak", "Opponents that touch it may be burned."),
            ab(
                "Hearth Keeper",
                "Heals a little each turn in harsh sunlight.",
            ),
        ],
        tail_tip: "flame",
    },
    ElemType {
        id: "water",
        name: "Water",
        color: "#6390f0",
        hue: [185.0, 225.0],
        sat: [0.55, 0.85],
        light: [0.48, 0.65],
        prefixes: &[
            "aqu", "hydr", "tid", "splas", "rippl", "mar", "brin", "puddl", "wav", "drizz",
        ],
        move_words: &[
            "Tide", "Torrent", "Bubble", "Ripple", "Surge", "Brine", "Spray", "Undertow",
        ],
        category: &["Tide", "Bubble", "Ripple", "Puddle", "Current", "Brine"],
        habitats: &[
            "in clear mountain streams",
            "along rocky coastlines",
            "in deep, still lakes",
            "in rain puddles after storms",
        ],
        behaviors: &[
            "blows bubbles to talk with others of its kind",
            "rides river currents for fun and walks all the way back",
            "can hold its breath for an entire afternoon",
            "sprays water at anything that looks too dry",
        ],
        abilities: &[
            ab("Riptide", "Raises Speed sharply in the rain."),
            ab(
                "Slick Scales",
                "Contact moves sometimes slide right off it.",
            ),
            ab(
                "Tidal Memory",
                "Water moves gain power each turn they're used in a row.",
            ),
        ],
        tail_tip: "fin",
    },
    ElemType {
        id: "grass",
        name: "Grass",
        color: "#7ac74c",
        hue: [80.0, 145.0],
        sat: [0.45, 0.75],
        light: [0.4, 0.58],
        prefixes: &[
            "leaf", "fern", "sprou", "bloss", "thorn", "moss", "verd", "bram", "petal", "clov",
        ],
        move_words: &[
            "Leaf", "Vine", "Petal", "Thorn", "Seed", "Bloom", "Bramble", "Pollen",
        ],
        category: &["Sprout", "Bloom", "Leaf", "Moss", "Bramble", "Seedling"],
        habitats: &[
            "in sunny forest clearings",
            "among overgrown ruins",
            "in flower fields",
            "deep in damp, mossy woods",
        ],
        behaviors: &[
            "stands perfectly still in the sun to soak up energy",
            "grows a new flower every time it is happy",
            "plants seeds wherever it naps",
            "smells faintly of fresh rain and cut grass",
        ],
        abilities: &[
            ab("Photosynth", "Restores HP each turn in sunlight."),
            ab("Bramble Hide", "Damages opponents that make contact."),
            ab("Deep Roots", "Can't be forced out of battle."),
        ],
        tail_tip: "leaf",
    },
    ElemType {
        id: "electric",
        name: "Electric",
        color: "#f7d02c",
        hue: [44.0, 58.0],
        sat: [0.8, 1.0],
        light: [0.5, 0.62],
        prefixes: &[
            "volt", "zap", "spark", "amp", "jolt", "stat", "ohm", "flick", "buzz", "wattl",
        ],
        move_words: &[
            "Volt", "Thunder", "Spark", "Static", "Jolt", "Plasma", "Arc", "Zap",
        ],
        category: &["Spark", "Static", "Volt", "Battery", "Thunder", "Jolt"],
        habitats: &[
            "near power lines",
            "on stormy hilltops",
            "inside abandoned power plants",
            "in fields struck often by lightning",
        ],
        behaviors: &[
            "makes everyone's hair stand on end when it's nearby",
            "charges up by rubbing its cheeks against wool",
            "lights up its home like a lamp at night",
            "gets jittery and hard to catch before thunderstorms",
        ],
        abilities: &[
            ab("Static Coat", "Opponents that touch it may be paralyzed."),
            ab(
                "Overcharge",
                "Electric moves never miss, but cost a little HP.",
            ),
            ab(
                "Lightning Rod",
                "Draws in Electric moves and raises Sp. Atk.",
            ),
        ],
        tail_tip: "bolt",
    },
    ElemType {
        id: "ice",
        name: "Ice",
        color: "#96d9d6",
        hue: [170.0, 200.0],
        sat: [0.35, 0.65],
        light: [0.68, 0.84],
        prefixes: &[
            "frost", "glaci", "cryo", "sleet", "rim", "chill", "hail", "snow", "brrr", "fjor",
        ],
        move_words: &[
            "Frost", "Glacier", "Hail", "Blizzard", "Rime", "Icicle", "Sleet", "Aurora",
        ],
        category: &["Frost", "Snowdrift", "Icicle", "Glacier", "Chill", "Sleet"],
        habitats: &[
            "on frozen mountain peaks",
            "in snowfields that never melt",
            "inside glacier caves",
            "on drifting sea ice",
        ],
        behaviors: &[
            "breathes out tiny snowflakes when it sleeps",
            "builds dens out of packed snow",
            "freezes puddles just to slide on them",
            "turns sluggish and grumpy in warm weather",
        ],
        abilities: &[
            ab("Snow Cloak", "Raises evasion during hail."),
            ab("Permafrost", "Takes less damage from Fire moves."),
            ab("Cold Snap", "Its Ice moves may freeze the target solid."),
        ],
        tail_tip: "crystal",
    },
    ElemType {
        id: "fighting",
        name: "Fighting",
        color: "#c22e28",
        hue: [0.0, 25.0],
        sat: [0.4, 0.7],
        light: [0.38, 0.55],
        prefixes: &[
            "brawl", "pumm", "grapp", "kik", "doj", "kara", "jab", "rumbl", "scrap", "tusl",
        ],
        move_words: &[
            "Power",
            "Iron Fist",
            "Combo",
            "Counter",
            "Rising",
            "Focus",
            "Dynamic",
            "Knockout",
        ],
        category: &[
            "Brawler", "Sparring", "Dojo", "Grapple", "Punch", "Training",
        ],
        habitats: &[
            "in mountain dojos",
            "near waterfalls where it trains",
            "in rocky arenas",
            "along old pilgrimage trails",
        ],
        behaviors: &[
            "trains from sunrise to sunset without a break",
            "bows politely before every battle",
            "punches boulders to toughen its fists",
            "challenges anything that looks strong",
        ],
        abilities: &[
            ab("Guts", "Attack rises when it has a status problem."),
            ab("Iron Will", "Can't be made to flinch."),
            ab("Second Wind", "Recovers HP once when it drops below half."),
        ],
        tail_tip: "tuft",
    },
    ElemType {
        id: "poison",
        name: "Poison",
        color: "#a33ea1",
        hue: [270.0, 310.0],
        sat: [0.4, 0.7],
        light: [0.42, 0.6],
        prefixes: &[
            "tox", "venn", "blig", "smog", "ooz", "mir", "fum", "sludg", "nox", "bil",
        ],
        move_words: &[
            "Toxic", "Venom", "Sludge", "Acid", "Blight", "Miasma", "Ooze", "Noxious",
        ],
        category: &["Toxic", "Sludge", "Venom", "Fume", "Bog", "Spore"],
        habitats: &[
            "in murky swamps",
            "around polluted rivers",
            "in damp sewer tunnels",
            "near bubbling tar pits",
        ],
        behaviors: &[
            "leaves a trail of fizzing ooze wherever it walks",
            "puffs up and changes color when threatened",
            "is avoided by every other creature in its swamp",
            "smells terrible but is surprisingly affectionate",
        ],
        abilities: &[
            ab("Toxic Skin", "Opponents that touch it may be poisoned."),
            ab("Corrode", "Can poison even Steel-type creatures."),
            ab("Stench", "Its attacks may make the target flinch."),
        ],
        tail_tip: "drip",
    },
    ElemType {
        id: "ground",
        name: "Ground",
        color: "#e2bf65",
        hue: [25.0, 45.0],
        sat: [0.35, 0.6],
        light: [0.42, 0.6],
        prefixes: &[
            "terr", "dust", "mud", "dun", "quak", "clod", "sand", "burr", "loam", "gully",
        ],
        move_words: &[
            "Earth", "Mud", "Quake", "Sand", "Dust", "Bedrock", "Tremor", "Dune",
        ],
        category: &["Burrow", "Dune", "Mudslide", "Tremor", "Dust", "Clay"],
        habitats: &[
            "in dry desert dunes",
            "in deep underground burrows",
            "along muddy riverbanks",
            "in dusty badlands",
        ],
        behaviors: &[
            "digs tunnels so long they cross whole valleys",
            "stomps the ground to talk with its family",
            "rolls in mud to stay cool on hot days",
            "can sense footsteps from a mile away",
        ],
        abilities: &[
            ab("Sand Veil", "Raises evasion in a sandstorm."),
            ab("Burrower", "Moves first when it uses a Ground move."),
            ab("Bedrock", "Survives any hit from full HP with 1 HP left."),
        ],
        tail_tip: "club",
    },
    ElemType {
        id: "flying",
        name: "Flying",
        color: "#a98ff3",
        hue: [195.0, 250.0],
        sat: [0.3, 0.6],
        light: [0.6, 0.75],
        prefixes: &[
            "gust", "aer", "zeph", "swoop", "plum", "glid", "sky", "breez", "soar", "wisp",
        ],
        move_words: &[
            "Gale", "Sky", "Wing", "Aerial", "Cyclone", "Feather", "Updraft", "Tailwind",
        ],
        category: &["Gust", "Feather", "Skyward", "Breeze", "Glider", "Tailwind"],
        habitats: &[
            "on windy cliffs",
            "above the clouds",
            "in the tallest trees of old forests",
            "along sea cliffs where the wind is strong",
        ],
        behaviors: &[
            "rides warm air currents for days without landing",
            "sings at dawn to mark its territory",
            "drops feathers that bring good luck",
            "can spot a berry from a mile up",
        ],
        abilities: &[
            ab("Tailwind Rider", "Raises Speed when the wind blows."),
            ab("Keen Eye", "Its accuracy can't be lowered."),
            ab(
                "Featherweight",
                "Takes no damage from Ground moves or spikes.",
            ),
        ],
        tail_tip: "feather",
    },
    ElemType {
        id: "psychic",
        name: "Psychic",
        color: "#f95587",
        hue: [300.0, 345.0],
        sat: [0.45, 0.8],
        light: [0.55, 0.72],
        prefixes: &[
            "psi", "ment", "mind", "aur", "cosm", "dre", "omen", "lumi", "sooth", "trance",
        ],
        move_words: &[
            "Psy",
            "Mind",
            "Dream",
            "Astral",
            "Prism",
            "Telekinetic",
            "Omen",
            "Lucid",
        ],
        category: &["Dream", "Mind", "Aura", "Omen", "Trance", "Lucid"],
        habitats: &[
            "in ancient temples",
            "in quiet libraries",
            "where the northern lights are brightest",
            "in places where dreams feel real",
        ],
        behaviors: &[
            "floats a few inches off the ground when it's deep in thought",
            "can tell what you're about to say before you say it",
            "shows up in people's dreams before it meets them",
            "bends spoons when it's bored",
        ],
        abilities: &[
            ab("Foresight", "Senses the opponent's strongest move."),
            ab("Mind Ward", "Immune to confusion and taunts."),
            ab("Dream Eater", "Heals when an opponent falls asleep."),
        ],
        tail_tip: "orb",
    },
    ElemType {
        id: "bug",
        name: "Bug",
        color: "#a6b91a",
        hue: [55.0, 100.0],
        sat: [0.5, 0.8],
        light: [0.4, 0.55],
        prefixes: &[
            "skitt", "chit", "buzz", "larv", "mand", "weev", "gnat", "cric", "pupa", "beetl",
        ],
        move_words: &[
            "Swarm", "Sting", "Silk", "Chitin", "Buzz", "Larva", "Mandible", "Hive",
        ],
        category: &["Beetle", "Larva", "Swarm", "Silk", "Cricket", "Hive"],
        habitats: &[
            "under fallen logs",
            "in tall summer grass",
            "in giant hives in the forest canopy",
            "around glowing night flowers",
        ],
        behaviors: &[
            "chirps a different song for every season",
            "spins silk hammocks to sleep in",
            "marches in long lines with others of its kind",
            "glows faintly when it finds something sweet",
        ],
        abilities: &[
            ab("Swarm", "Bug moves get stronger when its HP is low."),
            ab("Shed Skin", "May cure its own status problems each turn."),
            ab("Compound Eyes", "Raises the accuracy of its moves."),
        ],
        tail_tip: "stinger",
    },
    ElemType {
        id: "rock",
        name: "Rock",
        color: "#b6a136",
        hue: [25.0, 50.0],
        sat: [0.1, 0.35],
        light: [0.4, 0.58],
        prefixes: &[
            "ston", "boul", "peb", "crag", "shal", "gran", "flint", "quar", "slat", "rubbl",
        ],
        move_words: &[
            "Rock",
            "Boulder",
            "Stone",
            "Avalanche",
            "Crag",
            "Pebble",
            "Landslide",
            "Granite",
        ],
        category: &["Pebble", "Boulder", "Crag", "Quarry", "Fossil", "Pillar"],
        habitats: &[
            "in rocky mountain passes",
            "deep in quarries",
            "inside caves full of crystals",
            "among ancient stone ruins",
        ],
        behaviors: &[
            "is often mistaken for an ordinary boulder",
            "eats gravel and seems to enjoy it",
            "rolls downhill when it wants to travel fast",
            "sleeps for weeks at a time without moving",
        ],
        abilities: &[
            ab("Sturdy", "Can't be knocked out in one hit from full HP."),
            ab("Rock Head", "Takes no recoil damage."),
            ab("Sediment", "Defense rises each time it's hit."),
        ],
        tail_tip: "club",
    },
    ElemType {
        id: "ghost",
        name: "Ghost",
        color: "#735797",
        hue: [245.0, 285.0],
        sat: [0.25, 0.55],
        light: [0.35, 0.55],
        prefixes: &[
            "spect", "phant", "wisp", "gloo", "shad", "haun", "gast", "murk", "bool", "eer",
        ],
        move_words: &[
            "Shadow", "Phantom", "Spirit", "Haunt", "Hex", "Wraith", "Gloom", "Specter",
        ],
        category: &["Haunt", "Phantom", "Wisp", "Lantern", "Specter", "Shroud"],
        habitats: &[
            "in abandoned mansions",
            "around foggy graveyards",
            "in forgotten attics",
            "where lanterns flicker for no reason",
        ],
        behaviors: &[
            "hides in shadows and giggles at passersby",
            "steals socks and never gives them back",
            "can pass through walls but prefers doors",
            "makes lights flicker when it wants attention",
        ],
        abilities: &[
            ab("Cursed Body", "May disable a move that hits it."),
            ab("Phase Out", "Sometimes dodges physical attacks entirely."),
            ab(
                "Lingering Chill",
                "Lowers the Speed of opponents that touch it.",
            ),
        ],
        tail_tip: "wisp",
    },
    ElemType {
        id: "dragon",
        name: "Dragon",
        color: "#6f35fc",
        hue: [220.0, 275.0],
        sat: [0.5, 0.8],
        light: [0.42, 0.58],
        prefixes: &[
            "drak", "wyrm", "scal", "dra", "wyv", "serp", "dyn", "ryu", "draco", "tyr",
        ],
        move_words: &[
            "Dragon",
            "Draco",
            "Wyrm",
            "Scale",
            "Outrage",
            "Legend",
            "Primal",
            "Dragonfire",
        ],
        category: &["Wyrm", "Scale", "Dragon", "Ancient", "Hoard", "Crown"],
        habitats: &[
            "in hidden mountain lairs",
            "on islands no map shows",
            "in caves full of treasure",
            "above stormy seas",
        ],
        behaviors: &[
            "guards a hoard of shiny things it has collected for centuries",
            "is said to appear only once a generation",
            "roars so loudly that mountains echo for hours",
            "sheds scales that are harder than steel",
        ],
        abilities: &[
            ab("Dragon Pride", "Attack rises when an opponent faints."),
            ab(
                "Ancient Scales",
                "Takes less damage from super-effective moves.",
            ),
            ab("Hoarder", "Always finds an item after battle."),
        ],
        tail_tip: "spade",
    },
    ElemType {
        id: "dark",
        name: "Dark",
        color: "#705746",
        hue: [0.0, 40.0],
        sat: [0.1, 0.35],
        light: [0.22, 0.38],
        prefixes: &[
            "nox", "umbr", "grim", "sly", "dusk", "nigh", "murk", "sabl", "crow", "vex",
        ],
        move_words: &[
            "Night", "Shadow", "Dusk", "Sly", "Feint", "Ambush", "Midnight", "Sucker",
        ],
        category: &[
            "Dusk",
            "Trickster",
            "Shadow",
            "Prowler",
            "Moonless",
            "Bandit",
        ],
        habitats: &[
            "in moonless forests",
            "in back alleys of big cities",
            "in caves where light never reaches",
            "on rooftops at midnight",
        ],
        behaviors: &[
            "steals snacks from campers and leaves a feather behind",
            "only comes out on moonless nights",
            "plays tricks on anyone who walks alone",
            "watches from the shadows before deciding if you're a friend",
        ],
        abilities: &[
            ab("Prankster", "Status moves always go first."),
            ab("Night Stalker", "Moves first at night."),
            ab(
                "Pickpocket",
                "Steals the item of an opponent that touches it.",
            ),
        ],
        tail_tip: "spade",
    },
    ElemType {
        id: "steel",
        name: "Steel",
        color: "#b7b7ce",
        hue: [200.0, 230.0],
        sat: [0.05, 0.2],
        light: [0.55, 0.72],
        prefixes: &[
            "ferr", "chrom", "bolt", "rivet", "alloy", "mech", "iron", "gear", "cobal", "titan",
        ],
        move_words: &[
            "Iron", "Steel", "Chrome", "Magnet", "Gear", "Alloy", "Gyro", "Bullet",
        ],
        category: &["Iron", "Gear", "Rivet", "Alloy", "Magnet", "Armor"],
        habitats: &[
            "in old factories",
            "near iron mines",
            "in junkyards",
            "on the hulls of sunken ships",
        ],
        behaviors: &[
            "polishes itself every morning until it shines",
            "makes a faint clanking sound when it walks",
            "eats scrap metal and hums while it does",
            "rusts if it's left in the rain too long",
        ],
        abilities: &[
            ab(
                "Heavy Metal",
                "Its weight doubles, powering up heavy moves.",
            ),
            ab("Magnet Pull", "Steel-type opponents can't escape."),
            ab("Clear Body", "Its stats can't be lowered."),
        ],
        tail_tip: "spade",
    },
    ElemType {
        id: "fairy",
        name: "Fairy",
        color: "#d685ad",
        hue: [320.0, 355.0],
        sat: [0.5, 0.8],
        light: [0.7, 0.84],
        prefixes: &[
            "pix", "fae", "glim", "twinkl", "sprit", "lull", "pip", "dain", "flutt", "shimm",
        ],
        move_words: &[
            "Fairy",
            "Moon",
            "Dazzle",
            "Sparkle",
            "Charm",
            "Starlight",
            "Wish",
            "Glimmer",
        ],
        category: &["Twinkle", "Wish", "Moonbeam", "Pixie", "Glimmer", "Lullaby"],
        habitats: &[
            "in moonlit flower meadows",
            "inside rings of mushrooms",
            "where rainbows touch the ground",
            "in quiet glades at dusk",
        ],
        behaviors: &[
            "leaves a trail of sparkles that fades by morning",
            "hums lullabies that make everyone nearby sleepy",
            "can only be seen by people who believe in it",
            "grants small wishes to those who are kind to it",
        ],
        abilities: &[
            ab("Pixie Dust", "Its moves may lower the target's Attack."),
            ab("Sweet Veil", "It and its allies can't fall asleep."),
            ab("Moonlit Grace", "Restores HP at night."),
        ],
        tail_tip: "star",
    },
];

pub(crate) fn type_by_id(id: &str) -> Option<&'static ElemType> {
    TYPES.iter().find(|t| t.id == id)
}
