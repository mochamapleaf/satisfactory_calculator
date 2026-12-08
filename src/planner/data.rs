//! Game data model (compact form produced by `tools/convert_data.py`).
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub name_zh: Option<String>,
    pub liquid: bool,
    pub sink: f64,
    pub raw: bool,
    /// Item picker layout: group (crafting-menu tab or derived class), row within it, sort key.
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub row: u32,
    #[serde(default)]
    pub order: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recipe {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub name_zh: Option<String>,
    pub alt: bool,
    /// Default building (first producer).
    pub building: String,
    /// All buildings that can run it (DSP / Factorio tiers); empty = just `building`.
    #[serde(default)]
    pub producers: Vec<String>,
    /// Productivity effects (DSP extra products, Factorio prod modules) allowed.
    #[serde(default = "yes")]
    pub productivity_allowed: bool,
    pub time: f64,
    /// (item id, per minute at 100 % clock)
    #[serde(rename = "in")]
    pub inputs: Vec<(String, f64)>,
    #[serde(rename = "out")]
    pub outputs: Vec<(String, f64)>,
    /// Average power (MW) for variable-power recipes; otherwise the building's power is used.
    #[serde(default)]
    pub power: Option<f64>,
    #[serde(default)]
    pub power_range: Option<(f64, f64)>,
    /// Factorio: item recycling (reverse or self recycling in the recycler). Only used in
    /// quality plans, within the recycling scope (`quality.rs`).
    #[serde(default)]
    pub recycling: bool,
    /// Satisfactory generator (fuel → "Electricity" MW), memo step 8.
    #[serde(default)]
    pub generator: bool,
    /// Quality modules allowed (Factorio `disallowedEffects`).
    #[serde(default = "yes")]
    pub quality_allowed: bool,
    /// Catalyst amount per product (per minute): productivity only multiplies the rest.
    #[serde(default)]
    pub catalyst: Vec<(String, f64)>,
    /// Space Age: planets / space platform where this recipe can run (empty = anywhere).
    #[serde(default)]
    pub locations: Vec<String>,
}

impl Recipe {
    /// Catalyst amount of `item` among the products (0 if none).
    pub fn catalyst_of(&self, item: &str) -> f64 {
        self.catalyst.iter().find(|(i, _)| i == item).map(|c| c.1).unwrap_or(0.0)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Building {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub name_zh: Option<String>,
    /// Module / proliferator slots.
    #[serde(default)]
    pub modules: u32,
    #[serde(default)]
    pub disallowed_effects: Vec<String>,
    pub power: f64,
    pub power_exp: f64,
    #[serde(default)]
    pub somersloop_slots: u32,
    /// Crafting speed (DSP / Factorio machine tiers); 1 for Satisfactory.
    #[serde(default = "one")]
    pub speed: f64,
    /// Recipe category this building serves (recipes name a category or a building id).
    #[serde(default)]
    pub category: Option<String>,
    /// Built-in productivity (Factorio foundry / EM plant +50 %).
    #[serde(default)]
    pub base_productivity: f64,
    /// Factorio: fuel or heat the building burns (boilers, furnaces, reactors, biochamber
    /// nutrients, heat exchanger heat); none = electric only.
    #[serde(default)]
    pub fuel: Option<Fuel>,
    /// Space Age: where the building can be placed (crusher: space platform; empty = anywhere).
    #[serde(default)]
    pub locations: Vec<String>,
    /// Factorio: crafting speed per machine quality tier (normal … legendary), from FactorioLab
    /// `qualityRecord`; empty = speed does not depend on quality.
    #[serde(default)]
    pub quality_speed: Vec<f64>,
}

impl Building {
    /// Crafting speed of the machine at quality tier `q` (Factorio machine quality).
    pub fn speed_at(&self, q: u8) -> f64 {
        if q == 0 {
            return self.speed;
        }
        self.quality_speed.get(q as usize).copied().unwrap_or(self.speed)
    }
}

/// What a burner building consumes per minute, per building at 100 % consumption (consumption
/// modules and beacons scale it like electric power); `result` comes back one for one (spent
/// uranium fuel cells).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fuel {
    pub item: String,
    pub rate: f64,
    #[serde(default)]
    pub result: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    pub item: String,
    /// World maximum per minute; `None` = unlimited (water).
    pub limit: Option<f64>,
    pub extractor: String,
    pub extractor_rate: f64,
    pub extractor_power: f64,
    /// Cost of one unit/min; `None` = scarcity from `limit` (Satisfactory).
    #[serde(default)]
    pub weight: Option<f64>,
    /// Space Age: where this resource can be mined or pumped (empty = anywhere).
    #[serde(default)]
    pub locations: Vec<String>,
}

/// A boost: DSP proliferator mode or Factorio module.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Effect {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub name_zh: Option<String>,
    /// "proliferator" | "module"
    pub kind: String,
    #[serde(default)]
    pub speed: f64,
    #[serde(default)]
    pub productivity: f64,
    #[serde(default)]
    pub consumption: f64,
    #[serde(default)]
    pub quality: f64,
    /// Proliferator: items sprayed per proliferator item.
    #[serde(default)]
    pub sprays: Option<f64>,
    /// Item consumed (proliferator) or held (module).
    pub item: String,
    /// Only on recipes that allow productivity (DSP extra-products mode).
    #[serde(default)]
    pub products_only: bool,
    /// Factorio: values of the module at each quality tier (normal … legendary), from the
    /// data's `qualityRecord` (the game rounds, so never recomputed as ×1.3).
    #[serde(default)]
    pub by_quality: Vec<EffectTier>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
pub struct EffectTier {
    #[serde(default)]
    pub speed: f64,
    #[serde(default)]
    pub productivity: f64,
    #[serde(default)]
    pub consumption: f64,
    #[serde(default)]
    pub quality: f64,
}

impl Effect {
    /// Values of this module at quality tier `q` (0 = normal).
    pub fn tier(&self, q: u8) -> EffectTier {
        self.by_quality.get(q as usize).copied().unwrap_or(EffectTier {
            speed: self.speed,
            productivity: self.productivity,
            consumption: self.consumption,
            quality: self.quality,
        })
    }
}

/// Space Age planet or the space platform (FactorioLab `locations`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub name_zh: Option<String>,
}

/// Researched productivity family: one infinite technology and the recipes it boosts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Research {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub name_zh: Option<String>,
    pub recipes: Vec<String>,
    /// Productivity per level (0.1).
    pub step: f64,
}

/// Factorio beacon: transmits `effectivity` × its modules' effects to each machine in range,
/// times `profile[n-1]` when a machine is covered by n beacons (2.0 diminishing returns).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Beacon {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub name_zh: Option<String>,
    pub effectivity: f64,
    pub modules: u32,
    /// MW per beacon.
    pub power: f64,
    #[serde(default)]
    pub profile: Vec<f64>,
    #[serde(default)]
    pub disallowed_effects: Vec<String>,
    /// Per quality tier (normal … legendary): effectivity and MW.
    #[serde(default)]
    pub by_quality: Vec<BeaconTier>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
pub struct BeaconTier {
    pub effectivity: f64,
    pub power: f64,
}

impl Beacon {
    /// Effectivity and MW at quality tier `q`.
    pub fn tier(&self, q: u8) -> BeaconTier {
        self.by_quality
            .get(q as usize)
            .copied()
            .unwrap_or(BeaconTier { effectivity: self.effectivity, power: self.power })
    }
    /// Distance profile for `n` beacons (1 for n ≤ 1; last entry beyond the table).
    pub fn profile_at(&self, n: u32) -> f64 {
        if n == 0 || self.profile.is_empty() {
            return 1.0;
        }
        self.profile.get(n as usize - 1).copied().unwrap_or(*self.profile.last().unwrap())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameData {
    /// "satisfactory" | "dsp" | "factorio" — selects the rules in `rules.rs`.
    #[serde(default = "satisfactory")]
    pub game: String,
    pub version: String,
    pub source: String,
    pub items: Vec<Item>,
    pub recipes: Vec<Recipe>,
    pub buildings: Vec<Building>,
    pub resources: Vec<Resource>,
    pub belts: Vec<f64>,
    pub pipes: Vec<f64>,
    #[serde(default)]
    pub effects: Vec<Effect>,
    /// Factorio quality tier names (normal … legendary); empty = no quality in this data.
    #[serde(default)]
    pub qualities: Vec<String>,
    /// Factorio data set ("2.0", "2x1", "2q1", "spa").
    #[serde(default)]
    pub dataset: String,
    /// Space Age locations; empty = no planet filter.
    #[serde(default)]
    pub locations: Vec<Location>,
    /// Researched productivity families (Space Age).
    #[serde(default)]
    pub research: Vec<Research>,
    #[serde(default)]
    pub beacons: Vec<Beacon>,
    /// Satisfactory tech progression for the speedrun planner (not sent to the page).
    #[serde(default, skip_serializing)]
    pub progression: Option<Progression>,
}

/// Satisfactory milestones and building costs (`tools/convert_data.py`, from Docs.json via SatisfactoryTools).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Progression {
    pub tutorial_recipes: Vec<String>,
    #[serde(default)]
    pub mam_recipes: Vec<String>,
    #[serde(default)]
    pub mam_nodes: Vec<MamNode>,
    pub milestones: Vec<Milestone>,
    /// Building descriptor id → recipe, name and cost to place one.
    pub building_costs: std::collections::BTreeMap<String, BuildingCost>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Milestone {
    pub id: String,
    pub name: String,
    /// Chinese name (tools/add_zh_names.py MILESTONE_ZH).
    #[serde(default)]
    pub name_zh: Option<String>,
    pub tier: u32,
    /// HUB freighter return time, s (the next milestone can be submitted after it).
    pub time: f64,
    pub cost: Vec<(String, f64)>,
    pub recipes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MamNode {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub name_zh: Option<String>,
    pub time: f64,
    pub cost: Vec<(String, f64)>,
    pub recipes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildingCost {
    pub recipe: String,
    pub name: String,
    #[serde(default)]
    pub name_zh: Option<String>,
    pub cost: Vec<(String, f64)>,
}

fn yes() -> bool {
    true
}
fn one() -> f64 {
    1.0
}
fn satisfactory() -> String {
    "satisfactory".into()
}

pub const DEFAULT_GAME_DATA: &str = include_str!("../../data/game-data.json");
pub const DSP_GAME_DATA: &str = include_str!("../../data/dsp.json");
pub const FACTORIO_GAME_DATA: &str = include_str!("../../data/factorio.json");
pub const FACTORIO_2X1: &str = include_str!("../../data/factorio-2x1.json");
pub const FACTORIO_2Q1: &str = include_str!("../../data/factorio-2q1.json");
pub const FACTORIO_SPA: &str = include_str!("../../data/factorio-spa.json");

/// Factorio data sets: (id, label). "2.0" (base 2.0.77) is the default.
pub const FACTORIO_DATASETS: [(&str, &str); 4] = [
    ("2.0", "2.0.77 base"),
    ("2x1", "2.1.25 Space Age"),
    ("2q1", "2.1.25 base + quality"),
    ("spa", "2.0.77 Space Age"),
];

/// Embedded data for a game id ("satisfactory", "dsp", "factorio").
pub fn embedded(game: &str) -> &'static str {
    embedded_set(game, "")
}

/// Embedded data for a game and data set ("" = the game's default).
pub fn embedded_set(game: &str, dataset: &str) -> &'static str {
    match (game, dataset) {
        ("dsp", _) => DSP_GAME_DATA,
        ("factorio", "2x1") => FACTORIO_2X1,
        ("factorio", "2q1") => FACTORIO_2Q1,
        ("factorio", "spa") => FACTORIO_SPA,
        ("factorio", _) => FACTORIO_GAME_DATA,
        _ => DEFAULT_GAME_DATA,
    }
}

impl GameData {
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
    pub fn default_data() -> Self {
        Self::from_json(DEFAULT_GAME_DATA).expect("embedded game-data.json is valid")
    }
    pub fn item(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }
    pub fn recipe(&self, id: &str) -> Option<&Recipe> {
        self.recipes.iter().find(|r| r.id == id)
    }
    pub fn building(&self, id: &str) -> Option<&Building> {
        self.buildings.iter().find(|b| b.id == id)
    }
    /// The raw resource of `item`; `<ore>#vein` (ore still in the ground, dug by quality-mining drills,
    /// `quality.rs`) is the same resource as `<ore>`.
    pub fn resource(&self, item: &str) -> Option<&Resource> {
        let base = item.strip_suffix(VEIN).unwrap_or(item);
        self.resources.iter().find(|r| r.item == base)
    }
    /// Lookup an item id by id or (case-insensitive) display name.
    pub fn resolve_item(&self, key: &str) -> Option<&Item> {
        let key = super::quality::split(key).0;
        self.item(key)
            .or_else(|| self.items.iter().find(|i| i.name.eq_ignore_ascii_case(key)))
            .or_else(|| self.items.iter().find(|i| i.name_zh.as_deref() == Some(key)))
    }
    /// Available under the planet filter: data without locations, untagged, or on a chosen planet.
    pub fn located(&self, locations: &[String], planets: &[String]) -> bool {
        self.locations.is_empty() || locations.is_empty() || locations.iter().any(|l| planets.contains(l))
    }
    /// Recipe `r` can run under the planet filter: the recipe is located and some machine that
    /// runs it (not disabled) can be placed on a chosen planet.
    pub fn recipe_located(&self, r: &Recipe, planets: &[String], disabled_buildings: &[String]) -> bool {
        if !self.located(&r.locations, planets) {
            return false;
        }
        let producers: Vec<&String> = if r.producers.is_empty() { vec![&r.building] } else { r.producers.iter().collect() };
        producers.iter().any(|p| {
            !disabled_buildings.contains(p) && self.building(p).map(|b| self.located(&b.locations, planets)).unwrap_or(true)
        })
    }
    pub fn beacon(&self, id: &str) -> Option<&Beacon> {
        self.beacons.iter().find(|b| b.id == id)
    }
    pub fn effect(&self, id: &str) -> Option<&Effect> {
        self.effects.iter().find(|e| e.id == id)
    }
    pub fn for_game(game: &str) -> Self {
        Self::from_json(embedded(game)).expect("embedded game data is valid")
    }
    pub fn for_set(game: &str, dataset: &str) -> Self {
        Self::from_json(embedded_set(game, dataset)).expect("embedded game data is valid")
    }
    /// Satisfactory 1.2 game modes (memo step 22). Source: satisfactory.wiki.gg "New game" §Cost Multipliers,
    /// read 2026-12-08: "Recipe Parts Cost Multiplier" (0.25–2) scales the parts cost of each recipe, "values
    /// are rounded up or down to next whole number"; "Power Consumption Multiplier" (0.25–5) "is applied to
    /// every building and machine production power consumption".
    /// Here: machine recipe inputs per craft × `parts`, solids rounded to whole items, at least 1 (MINE: the
    /// wiki does not say what 1 × 0.25 becomes); fluids not rounded; outputs unchanged; generator fuel burns
    /// unchanged (not recipes in game). Power: production buildings, variable-power recipes and extractors ×
    /// `power`; generator output unchanged.
    pub fn with_game_mode(&self, parts: f64, power: f64) -> GameData {
        let mut d = self.clone();
        if (parts - 1.0).abs() > 1e-9 {
            let liquid: std::collections::HashSet<String> = d.items.iter().filter(|i| i.liquid).map(|i| i.id.clone()).collect();
            for r in d.recipes.iter_mut().filter(|r| !r.generator && r.time > 0.0) {
                let crafts = 60.0 / r.time; // crafts per minute at 100 %
                for (i, q) in r.inputs.iter_mut() {
                    let per = *q / crafts * parts;
                    let per = if liquid.contains(i) { per } else { per.round().max(1.0) };
                    *q = per * crafts;
                }
            }
        }
        if (power - 1.0).abs() > 1e-9 {
            for b in d.buildings.iter_mut() {
                b.power *= power;
            }
            for r in d.recipes.iter_mut() {
                if let Some(p) = r.power.as_mut() {
                    *p *= power;
                }
                if let Some((a, b)) = r.power_range.as_mut() {
                    *a *= power;
                    *b *= power;
                }
            }
            for res in d.resources.iter_mut() {
                res.extractor_power *= power;
            }
        }
        d
    }
    /// Display name of an item id, with its quality for `x@q` ids ("Iron gear wheel ★legendary").
    pub fn item_name(&self, id: &str) -> String {
        if let Some(ore) = id.strip_suffix(VEIN) {
            return format!("{}{}", self.item_name(ore), tr(" (in the ground)", "（地下矿脉）"));
        }
        let (base, q) = super::quality::split(id);
        let n = self.item(base).map(|i| self.pick(&i.name, &i.name_zh)).unwrap_or(base);
        if q == 0 {
            n.to_string()
        } else {
            {
            let lang = LANG.with(|l| l.get());
            let tier = match (lang, q) {
                (b'z', 0..=4) => ["基础级", "精良级", "稀有级", "史诗级", "传说级"][q as usize].to_string(),
                _ => super::quality::tier_name(self, q),
            };
            format!("{n} ★{tier}")
        }
        }
    }
    pub fn resolve_recipe(&self, key: &str) -> Option<&Recipe> {
        self.recipe(key)
            .or_else(|| self.recipes.iter().find(|r| r.name.eq_ignore_ascii_case(key)))
    }
    /// Display names (Chinese for DSP when available).
    pub fn item_names(&self) -> HashMap<&str, &str> {
        self.items.iter().map(|i| (i.id.as_str(), self.pick(&i.name, &i.name_zh))).collect()
    }
    /// Name in the interface language (`set_lang`): Chinese where the data has it for "zh", English for
    /// "en"; unset ("") keeps the old default (Chinese for DSP only).
    pub fn pick<'a>(&self, en: &'a str, zh: &'a Option<String>) -> &'a str {
        let lang = LANG.with(|l| l.get());
        match (lang, self.game.as_str(), zh) {
            (b'e', _, _) => en,
            (b'z', _, Some(z)) if !z.is_empty() => z.as_str(),
            (0, "dsp", Some(z)) if !z.is_empty() => z.as_str(),
            _ => en,
        }
    }
}

thread_local! {
    static LANG: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

/// Text in the interface language: Chinese for "zh", English for "en"; unset (native tests, old
/// callers) keeps English (the mixed-belt texts).
pub fn tr(en: &str, zh: &str) -> String {
    if LANG.with(|l| l.get()) == b'z' { zh } else { en }.to_string()
}

/// Like `tr`, but unset keeps Chinese (the galaxy texts).
pub fn tr_zh(en: &str, zh: &str) -> String {
    if LANG.with(|l| l.get()) == b'e' { en } else { zh }.to_string()
}

/// Interface language for names the solver writes into plans ("zh" | "en" | "" = game default).
pub fn set_lang(lang: &str) {
    LANG.with(|l| l.set(match lang {
        "zh" => b'z',
        "en" => b'e',
        _ => 0,
    }));
}

/// Suffix of an ore still in the ground (quality mining).
pub const VEIN: &str = "#vein";
