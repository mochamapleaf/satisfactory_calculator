//! Production planner: data model, the original square incidence-matrix solver, and the
//! LP solver that generalises it (multiple recipes per item, byproducts, limits).
pub mod compute;
pub mod dsp_galaxy;
#[cfg(test)]
mod dsp_galaxy_tests;
pub mod data;
pub mod flows;
pub mod lp;
pub mod matrix;
pub mod mixed_belt;
pub mod mixed_station;
pub mod quality;
pub mod rules;
pub mod speedrun;
#[cfg(test)]
mod quality_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod solve_tests;
#[cfg(test)]
mod mixed_belt_tests;

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

pub use data::GameData;

/// Cost-function preset. `Custom` uses `PlanSettings::cost` as given; the others fill it.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Objective {
    /// Minimise raw resources, each weighted by scarcity (Iron Ore = 1).
    #[default]
    Resources,
    /// Minimise the number of production buildings.
    Buildings,
    /// Minimise power (production + extraction); one building costs as much as 1 MW.
    Power,
    /// DSP: minimise compute (UPS): per-building tick cost + sorters + logistics +
    /// generation, coefficients from the dsp-ups research model (`compute.rs`).
    Compute,
    /// User-defined weights in `cost`.
    Custom,
}

/// Linear cost function minimised by the solver:
///
///   resources·Σ w_i·raw_i + buildings·Σ w_b·n_r + power·MW + shards·Σ s_r
///   + surplus·Σ byproduct_i
///   + Σ_r n_r·(sorter·k_r + per_machine + coater·[sprayed])      (compute terms)
///
/// Rates are per minute. Per-item and per-building weights default to scarcity / 1.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct CostWeights {
    pub resources: f64,
    pub buildings: f64,
    pub power: f64,
    pub shards: f64,
    pub surplus: f64,
    /// Per raw item id, cost per unit/min (default: 92 100 / world limit, water 0.001).
    pub resource_weights: HashMap<String, f64>,
    /// Per building id, cost per building (default 1).
    pub building_weights: HashMap<String, f64>,
    /// Per sorter port of each building (k_r ports, see `compute::sorters_per_machine`).
    pub sorter: f64,
    /// Per building, flat (belt + logistics-station share).
    pub per_machine: f64,
    /// Per building of a proliferator mode (spray-coater share).
    pub coater: f64,
}

impl Default for CostWeights {
    fn default() -> Self {
        Objective::Resources.preset()
    }
}

impl Objective {
    pub fn preset(self) -> CostWeights {
        let (resources, buildings, power, shards) = match self {
            Objective::Resources | Objective::Custom => (1.0, 0.01, 0.0, 0.01),
            Objective::Buildings => (0.001, 1.0, 0.0, 0.01),
            Objective::Power => (0.001, 1.0, 1.0, 0.01),
            Objective::Compute => return compute::model().weights(compute::GENERATORS[0]),
        };
        CostWeights {
            resources,
            buildings,
            power,
            shards,
            surplus: 0.0,
            resource_weights: HashMap::new(),
            building_weights: HashMap::new(),
            sorter: 0.0,
            per_machine: 0.0,
            coater: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemRate {
    pub item: String,
    pub rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PlanSettings {
    /// "satisfactory" (default) | "dsp" | "factorio"
    pub game: String,
    /// Satisfactory: the plan builds its own generators for the power it draws (memo step 8: generators
    /// as recipes, fuel → "Electricity" MW). Solved by raising an Electricity target until it covers the
    /// plan's production + extraction power.
    pub self_power: bool,
    /// Max-output mode (memo step 8): the targets are a ratio; plan the largest multiple of it that the
    /// resource limits allow (found on the continuous LP, then solved as asked).
    pub max_output: bool,
    /// Mall mode (memo step 29, FactorioLab #1535): the targets are made one at a time, so each input
    /// is sized for the target that needs the most of it (`Plan::mall`), not for their sum.
    pub mall: bool,
    /// Factorio quality plans: mining drills with quality modules reroll ore into higher tiers (memo step 15).
    pub quality_mining: bool,
    /// Interface language for names in the plan: "zh" | "en" | "" (game default: Chinese for DSP).
    pub lang: String,
    pub targets: Vec<ItemRate>,
    /// Items already available (e.g. from another factory), up to `rate`, free.
    pub supplies: Vec<ItemRate>,
    pub objective: Objective,
    pub allow_all_alternates: bool,
    pub enabled_alternates: Vec<String>,
    pub disabled_recipes: Vec<String>,
    /// Override world limit per raw item id; `null` = unlimited.
    pub resource_limits: HashMap<String, Option<f64>>,
    pub ignore_limits: bool,
    /// Allow Converter recipes that turn one raw ore into another (e.g. Bauxite (Copper)).
    /// Off by default: scarcity weighting otherwise favours them despite ~250 MW each.
    pub allow_ore_conversion: bool,
    /// Highest clock speed in percent (1..=250). Above 100 % a machine needs one power
    /// shard per started 50 %. Machines may always run slower (underclock) for free.
    #[serde(alias = "clock_percent")]
    pub max_clock_percent: f64,
    /// Satisfactory: highest clock per recipe id, percent (1–250), overriding `max_clock_percent`
    /// for that recipe (memo step 8: 按配方单独设置超频). Below 100 the recipe is held underclocked.
    pub recipe_clocks: HashMap<String, f64>,
    /// Recipes locked by the user (memo step 26): each is the only recipe allowed for its main product
    /// (other recipes with that first output are switched off; an alternate is switched on).
    pub locked_recipes: Vec<String>,
    /// Somersloops per recipe id (clamped to the building's slots); fixes that recipe.
    pub somersloops: HashMap<String, u32>,
    /// Let the solver place Somersloops on recipes not fixed in `somersloops`.
    pub auto_somersloops: bool,
    /// Somersloops available in total (fixed + automatic); `None` = unlimited.
    pub somersloop_budget: Option<u32>,
    /// Whole buildings and power shards (MILP). `false` = continuous LP relaxation.
    pub integer: bool,
    /// Total power shards available; `None` = unlimited.
    pub shard_budget: Option<u32>,
    /// Buildings not to use (DSP / Factorio machine tiers).
    pub disabled_buildings: Vec<String>,
    /// Enabled boosts: DSP proliferator modes, Factorio modules (effect ids).
    pub effects: Vec<String>,
    /// Used when `objective` is `Custom`.
    pub cost: CostWeights,
    /// Branch-and-bound time limit; the best plan found so far is returned on timeout.
    pub time_limit_ms: u64,
    /// Compute objective: generator powering the plan (`compute::GENERATORS`).
    pub generator: String,
    /// Compute objective: all inputs of a machine share one mixed belt (one input sorter).
    pub mixed_belts: bool,
    /// Factorio data set: "2.0" (base 2.0.77, default), "2x1", "2q1", "spa" (`data::FACTORIO_DATASETS`).
    pub dataset: String,
    /// Factorio: quality tier of all modules (0 normal … 4 legendary).
    pub module_quality: u8,
    /// Factorio quality plans: module ids for the quality / productivity slots ("" = none).
    pub quality_module: String,
    pub prod_module: String,
    /// Factorio quality plans: recycling scope "chain" (targets' ingredient chain, default),
    /// "all" (every recycling recipe) or "list" (only `recycle_allow`).
    pub recycling: String,
    /// Items (or recycling recipe ids) whose recycling is allowed in any scope.
    pub recycle_allow: Vec<String>,
    /// Researched productivity per recipe id (0.1 per level), counted against the +300 % cap.
    pub research_productivity: HashMap<String, f64>,
    /// Do not solve models with more columns than this (0 = no limit): the plan comes back
    /// with status `TooLarge` and its size, so the front end can ask before a minutes-long solve.
    pub max_columns: usize,
    /// Factorio Space Age: planets (and "space-platform") whose recipes and resources may be used.
    /// Default Nauvis only, so Gleba plants and Vulcanus calcite are not free; items from other
    /// planets can still be given as supplies. Ignored on data without locations.
    pub planets: Vec<String>,
    /// Factorio beacons: module in every beacon ("" = no beacons), beacon counts per machine
    /// offered as modes, beacon quality tier, and machines sharing one beacon (cost / power / held
    /// modules per machine are divided by it; 1 = each machine pays for all its beacons).
    pub beacon_module: String,
    pub beacon_counts: Vec<u32>,
    pub beacon_quality: u8,
    /// Factorio: quality tier of every crafting machine (0 normal … 4 legendary): crafting speed
    /// from the data's per-tier speeds (`Building::quality_speed`), power per machine unchanged.
    pub machine_quality: u8,
    pub beacon_share: f64,
    /// Factorio: objective cost of one module held by a machine (or its beacons), per module
    /// quality tier (normal … legendary; a shorter list repeats its last value). Empty = modules are
    /// free. Added to the cost function under every objective, in its units (Raw: 1 = one ore/min).
    pub module_costs: Vec<f64>,
    /// DSP mixed-belt (混带) layout tab (`mixed_belt.rs`). Not used by the solver; not named
    /// `mixed_belt` because `mixed_belts` above is the solver's sorter-cost switch.
    /// Read leniently (`mixed_belt::lenient`): a bad number in the tab must not break the solve.
    #[serde(deserialize_with = "mixed_belt::lenient")]
    pub belt_layout: mixed_belt::BeltLayoutSettings,
    /// Satisfactory 1.2 game mode "Recipe Parts Cost Multiplier" (0.25–2; 1 = normal), memo step 22.
    /// Applied by `GameData::with_game_mode` before the solve.
    pub recipe_cost: f64,
    /// Satisfactory 1.2 game mode "Power Consumption Multiplier" (0.25–5; 1 = normal), memo step 22.
    pub power_cost: f64,
}

impl Default for PlanSettings {
    fn default() -> Self {
        Self {
            game: "satisfactory".into(),
            self_power: false,
            max_output: false,
            mall: false,
            quality_mining: false,
            lang: String::new(),
            targets: vec![],
            supplies: vec![],
            objective: Objective::Resources,
            allow_all_alternates: false,
            enabled_alternates: vec![],
            disabled_recipes: vec![],
            resource_limits: HashMap::new(),
            ignore_limits: false,
            allow_ore_conversion: false,
            max_clock_percent: 100.0,
            recipe_clocks: HashMap::new(),
            locked_recipes: vec![],
            somersloops: HashMap::new(),
            auto_somersloops: false,
            somersloop_budget: None,
            disabled_buildings: vec![],
            effects: vec![],
            integer: true,
            shard_budget: None,
            cost: CostWeights::default(),
            time_limit_ms: 4000,
            generator: compute::GENERATORS[0].into(),
            mixed_belts: false,
            dataset: String::new(),
            module_quality: 0,
            quality_module: "quality-module-3".into(),
            prod_module: "productivity-module-3".into(),
            recycling: "chain".into(),
            recycle_allow: vec![],
            research_productivity: HashMap::new(),
            max_columns: 0,
            planets: vec!["nauvis".into()],
            beacon_module: String::new(),
            beacon_counts: vec![8],
            beacon_quality: 0,
            machine_quality: 0,
            beacon_share: 1.0,
            module_costs: vec![],
            belt_layout: Default::default(),
            recipe_cost: 1.0,
            power_cost: 1.0,
        }
    }
}

impl PlanSettings {
    pub fn max_clock(&self) -> f64 {
        (self.max_clock_percent / 100.0).clamp(0.01, 2.5)
    }
    /// Effective cost weights (preset or custom).
    pub fn weights(&self) -> CostWeights {
        match self.objective {
            Objective::Custom => self.cost.clone(),
            Objective::Compute => compute::model().weights(&self.generator),
            o => o.preset(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Empty,
    Optimal,
    Infeasible,
    Unbounded,
    /// Model larger than `PlanSettings::max_columns`: not solved (`columns` / `rows` are set).
    #[serde(rename = "too_large")]
    TooLarge,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLine {
    pub item: String,
    pub name: String,
    pub rate: f64,
}
impl RateLine {
    pub fn new(item: &str, name: &str, rate: f64) -> Self {
        Self { item: item.into(), name: name.into(), rate }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanRecipe {
    pub id: String,
    /// Mode key ("" = plain) and its label, e.g. "2/4 Somersloop".
    pub mode: String,
    pub mode_label: String,
    pub name: String,
    pub alt: bool,
    pub building: String,
    /// Buildings to place (whole number in integer mode).
    pub machines: f64,
    pub machines_ceil: f64,
    /// Work done, in machines at 100 % clock (= machines × average clock).
    pub throughput: f64,
    /// Power shards used.
    pub shards: f64,
    /// How to set the machines up: groups of identical clock / shard count.
    pub groups: Vec<MachineGroup>,
    /// MW for this recipe with the clocks in `groups`.
    pub power: f64,
    pub inputs: Vec<RateLine>,
    pub outputs: Vec<RateLine>,
    pub somersloops: u32,
    /// DSP: this recipe's compute cost (units per tick, incl. its power), any objective.
    #[serde(default)]
    pub compute: f64,
    /// Factorio: beacons charged to this recipe (machines x beacons per machine / sharing).
    #[serde(default)]
    pub beacons: f64,
    /// Factorio quality plans: whole machines of this row's shared group (the tiers r@0 … r@4 of
    /// one base recipe on one machine type and loadout switch recipes on the same machines);
    /// `machines` is then this tier's share of them. 0 outside quality plans.
    #[serde(default)]
    pub group_machines: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildingCount {
    pub building: String,
    pub count: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineGroup {
    pub count: f64,
    pub clock_percent: f64,
    pub shards: u32,
}

/// Marginal cost of one more unit/min of an item, in cost-function units (LP dual).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemValue {
    pub item: String,
    pub name: String,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Flow {
    pub from: String,
    pub to: String,
    pub item: String,
    pub name: String,
    pub rate: f64,
}

/// DSP compute cost: totals in model units (1 = one machine per tick) and CPU time.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ComputeSummary {
    pub total: f64,
    /// Buildings (c_bld), sorters, belts + stations, coaters, generation.
    pub machines: f64,
    pub sorters: f64,
    pub logistics: f64,
    pub coaters: f64,
    pub generation: f64,
    pub generator: String,
    pub cost_per_mw: f64,
    /// CPU µs per tick summed over threads: estimate and range (report §2.1).
    pub us_per_tick: f64,
    pub us_low: f64,
    pub us_high: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Plan {
    pub status: Status,
    pub objective: f64,
    pub targets: Vec<RateLine>,
    pub recipes: Vec<PlanRecipe>,
    pub raw: Vec<RateLine>,
    pub supplied: Vec<RateLine>,
    pub surplus: Vec<RateLine>,
    pub production_power: f64,
    /// Estimate: Miner Mk.3 / extractors at 100 % on normal nodes.
    pub extraction_power: f64,
    pub buildings: f64,
    /// Buildings to place per building name (sums to `buildings`).
    #[serde(default)]
    pub building_counts: Vec<BuildingCount>,
    pub shards: f64,
    pub somersloops: f64,
    /// Integer solve: proven optimal, or the best plan found before the time limit.
    pub proven_optimal: bool,
    /// Relative gap to the best bound when not proven optimal.
    pub gap: Option<f64>,
    /// The same gap in objective weights of the cheapest building the plan uses (not a count of
    /// buildings a better plan saves: it may also trade resources). None when proven or when no
    /// building costs anything.
    pub gap_buildings: Option<f64>,
    /// Objective of the continuous relaxation (a lower bound).
    pub lp_bound: f64,
    pub solve_ms: f64,
    /// Shadow prices from the continuous relaxation.
    pub item_values: Vec<ItemValue>,
    pub flows: Vec<Flow>,
    pub warnings: Vec<String>,
    /// DSP plans: compute (UPS) cost under the dsp-ups model, whatever the objective.
    pub compute: Option<ComputeSummary>,
    /// Model size: solver columns (recipe × mode units) and item balance rows.
    pub columns: usize,
    pub rows: usize,
    /// Factorio quality expansion was used (`quality.rs`).
    pub quality: bool,
    /// Satisfactory: the parts to build every machine and extractor of the plan (memo step 8, 建造材料成本).
    #[serde(default)]
    pub build_materials: Vec<RateLine>,
    /// Mall mode: per input (raw resource or supplied item, and power as "Electricity" MW) the most
    /// any single target needs, and that target.
    #[serde(default)]
    pub mall: Vec<MallLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MallLine {
    pub item: String,
    pub name: String,
    pub rate: f64,
    /// The target item that needs `rate`.
    pub by: String,
    /// What all targets together need (the normal plan's rate, from the continuous plans).
    pub sum: f64,
}

pub const ELECTRICITY: &str = "Electricity";

/// Self-powered plans (memo step 8): the LP puts the plan's own draw on the Electricity row
/// (`lp.rs`), so Electricity must be among the items: add it as a target of the rate asked (0 if none).
pub fn self_powered_settings(data: &GameData, settings: &PlanSettings) -> PlanSettings {
    let mut out = apply_locks(data, settings);
    if settings.self_power && data.item(ELECTRICITY).is_some() && !settings.targets.iter().any(|t| t.item == ELECTRICITY) {
        out.targets.push(ItemRate { item: ELECTRICITY.into(), rate: 0.0 });
    }
    out
}

/// Waste that cannot be sunk or dumped in game (satisfactory.wiki.gg Uranium_Waste, Plutonium_Waste).
pub const UNSINKABLE: [&str; 2] = ["Desc_NuclearWaste_C", "Desc_PlutoniumWaste_C"];

/// Max-output mode: the largest scale s of the targets the continuous LP can plan within the
/// resource limits (doubling, then bisection to 1e-4); None when not in that mode or unbounded.
pub fn max_output_scale(data: &GameData, settings: &PlanSettings) -> Option<f64> {
    if !settings.max_output || settings.targets.iter().all(|t| t.rate <= 0.0) {
        return None;
    }
    let mut lp = self_powered_settings(data, settings);
    lp.integer = false;
    lp.max_output = false;
    let ok = |s: f64| {
        let mut x = lp.clone();
        x.targets.iter_mut().filter(|t| t.item != ELECTRICITY || settings.targets.iter().any(|u| u.item == ELECTRICITY)).for_each(|t| t.rate *= s);
        lp::solve_quiet(data, &x).status == Status::Optimal
    };
    if !ok(1e-6) {
        // not plannable at all (a disabled recipe, too large, …): no scaling, so the normal solve reports why
        return Some(-1.0);
    }
    let (mut lo, mut hi) = (1e-6, 1.0);
    while ok(hi) {
        lo = hi;
        hi *= 2.0;
        if hi > 1e9 {
            return None; // no limit binds (limits ignored or only unlimited resources)
        }
    }
    while (hi - lo) / hi > 1e-6 {
        let mid = 0.5 * (lo + hi);
        if ok(mid) {
            lo = mid
        } else {
            hi = mid
        }
    }
    Some(lo)
}

/// Whole buildings may round some machine down a hair, so the exact maximum can have no plan: the
/// first step down when that happens.
pub const HAIR: f64 = 0.995;

/// The settings the solver runs: self-power's Electricity row and the max-output scale folded in.
pub fn prepared_settings(data: &GameData, settings: &PlanSettings) -> (PlanSettings, Option<f64>) {
    let mut s = self_powered_settings(data, settings);
    let scale = max_output_scale(data, settings);
    if let Some(k) = scale.filter(|k| *k > 0.0) {
        for t in s.targets.iter_mut().filter(|t| t.item != ELECTRICITY || settings.targets.iter().any(|u| u.item == ELECTRICITY)) {
            t.rate *= k;
        }
        s.max_output = false;
    }
    (s, scale)
}

pub fn plan(data: &GameData, settings: &PlanSettings) -> Plan {
    data::set_lang(&settings.lang);
    let (mut s, mut scale) = prepared_settings(data, settings);
    let mut p = lp::solve(data, &s);
    // whole buildings with Somersloop / shard budgets can fall short of the continuous scale (review):
    // step down until a plan exists (a hair first, then 10 % at a time)
    if let Some(k) = scale.filter(|k| *k > 0.0) {
        let mut f = 1.0;
        for i in 0..40 {
            if p.status == Status::Optimal {
                break;
            }
            let down = if i == 0 { HAIR } else { 0.9 };
            f *= down;
            let mut x = s.clone();
            for t in x.targets.iter_mut().filter(|t| t.item != ELECTRICITY || settings.targets.iter().any(|u| u.item == ELECTRICITY)) {
                t.rate *= down;
            }
            s = x;
            p = lp::solve_quiet(data, &s);
        }
        scale = Some(k * f);
    }
    finish_power(data, settings, &mut p);
    finish_max_output(settings, scale, &mut p);
    p.warnings.extend(lock_cost(data, settings));
    p.mall = mall_lines(data, settings);
    p
}

/// Max-output note: the scale found, or why there is none.
pub fn finish_max_output(settings: &PlanSettings, scale: Option<f64>, p: &mut Plan) {
    if !settings.max_output {
        return;
    }
    match scale {
        Some(k) if k > 0.0 => p.warnings.push(data::tr(
            &format!("Max output: {:.4}× the target ratio, the most the resource limits, supplies and budgets allow.", k),
            &format!("最大产出：目标比例的 {:.4} 倍，资源上限、可用输入和预算允许的最大值。", k),
        )),
        // not plannable: the plan's own message says why
        Some(_) => {}
        None => p.warnings.push(data::tr(
            "Max output: no resource limit binds (limits ignored?), so the targets are planned as given.",
            "最大产出：没有资源上限起作用（是否忽略了上限？），按给定目标规划。",
        )),
    }
}

/// Satisfactory bill of materials: building costs (`progression.building_costs`) × the plan's machines
/// (whole buildings, or rounded up in a continuous plan) and extractors (Miner Mk.3 on normal nodes,
/// as `extraction_power` assumes; water / oil extractors).
pub fn bill_of_materials(data: &GameData, p: &Plan) -> Vec<RateLine> {
    let Some(prog) = data.progression.as_ref() else { return vec![] };
    let mut n: BTreeMap<String, f64> = BTreeMap::new();
    for r in &p.recipes {
        if let Some(x) = data.recipe(&r.id) {
            *n.entry(x.building.clone()).or_default() += r.machines_ceil.max(r.machines);
        }
    }
    for l in &p.raw {
        let Some(res) = data.resource(&l.item) else { continue };
        let b = match l.item.as_str() {
            "Desc_Water_C" => "Desc_WaterPump_C",
            "Desc_LiquidOil_C" => "Desc_OilPump_C",
            "Desc_NitrogenGas_C" => "Desc_FrackingExtractor_C",
            _ => "Desc_MinerMk3_C",
        };
        *n.entry(b.into()).or_default() += (l.rate / res.extractor_rate.max(1e-9) - 1e-9).ceil().max(0.0);
    }
    let mut m: BTreeMap<String, f64> = BTreeMap::new();
    for (b, k) in &n {
        if let Some(bc) = prog.building_costs.get(b) {
            for (i, q) in &bc.cost {
                *m.entry(i.clone()).or_default() += q * k;
            }
        }
    }
    m.into_iter().filter(|(_, q)| *q > 0.0).map(|(i, q)| RateLine::new(&i, &data.item_name(&i), q)).collect()
}

/// Notes after a solve: what the generators make against the plan's draw, and nuclear waste left over.
pub fn finish_power(data: &GameData, settings: &PlanSettings, p: &mut Plan) {
    if p.status != Status::Optimal {
        return;
    }
    p.build_materials = bill_of_materials(data, p);
    if settings.self_power && data.item(ELECTRICITY).is_some() {
        let made: f64 = p.recipes.iter().flat_map(|r| r.outputs.iter()).filter(|o| o.item == ELECTRICITY).map(|o| o.rate).sum();
        let draw = p.production_power + p.extraction_power;
        let asked: f64 = settings.targets.iter().filter(|t| t.item == ELECTRICITY).map(|t| t.rate).sum();
        let extra = if asked > 0.0 { format!(" + {asked:.0} MW asked") } else { String::new() };
        p.warnings.push(format!("Self-powered: generators make {made:.0} MW for the plan's own {draw:.0} MW{extra} (average draw; variable-power buildings peak higher)."));
        // drop the zero Electricity target the model needed
        p.targets.retain(|t| !(t.item == ELECTRICITY && t.rate <= 0.0 && asked <= 0.0));
    }
    let waste: Vec<String> = p
        .surplus
        .iter()
        .filter(|l| UNSINKABLE.contains(&l.item.as_str()) && l.rate > 1e-9)
        .map(|l| format!("{:.2}/min {}", l.rate, l.name))
        .collect();
    if !waste.is_empty() {
        p.warnings.push(format!("Nuclear waste left over ({}): it cannot be sunk; store it or process it (Plutonium / Ficsonium chain).", waste.join(", ")));
    }
}

/// Locked recipes (memo step 26): switch off every other recipe whose main product is the locked
/// recipe's main product, and switch the locked one on (alternate enabled, not disabled).
pub fn apply_locks(data: &GameData, settings: &PlanSettings) -> PlanSettings {
    let mut out = settings.clone();
    for id in &settings.locked_recipes {
        let Some(r) = data.recipe(id) else { continue };
        let Some(main) = r.outputs.first().map(|o| o.0.clone()) else { continue };
        out.disabled_recipes.retain(|x| x != id);
        if r.alt && !out.enabled_alternates.contains(id) {
            out.enabled_alternates.push(id.clone());
        }
        for o in data.recipes.iter().filter(|o| o.id != *id && o.outputs.first().is_some_and(|x| x.0 == main)) {
            if !settings.locked_recipes.contains(&o.id) && !out.disabled_recipes.contains(&o.id) {
                out.disabled_recipes.push(o.id.clone());
            }
        }
    }
    out
}

/// What the locked recipes cost (memo step 26): the continuous plan with the locks against the one
/// without, in buildings, raw resources and power. None without locks or when either has no plan.
pub fn lock_cost(data: &GameData, settings: &PlanSettings) -> Option<String> {
    if settings.locked_recipes.is_empty() {
        return None;
    }
    let lp_of = |s: &PlanSettings| {
        let mut s = s.clone();
        s.max_output = false;
        let mut x = prepared_settings(data, &s).0;
        x.integer = false;
        let p = lp::solve_quiet(data, &x);
        (p.status == Status::Optimal).then_some(p)
    };
    let locked = lp_of(settings)?;
    let mut free = settings.clone();
    free.locked_recipes.clear();
    let best = lp_of(&free)?;
    let machines = |p: &Plan| p.recipes.iter().filter(|r| !r.id.starts_with("Generator_")).map(|r| r.machines).sum::<f64>();
    let mw = |p: &Plan| p.production_power + p.extraction_power;
    let mut raw: BTreeMap<String, (String, f64)> = BTreeMap::new();
    for l in &locked.raw {
        raw.entry(l.item.clone()).or_insert((l.name.clone(), 0.0)).1 += l.rate;
    }
    for l in &best.raw {
        raw.entry(l.item.clone()).or_insert((l.name.clone(), 0.0)).1 -= l.rate;
    }
    let sg = |v: f64, dig: usize| format!("{}{:.*}", if v >= 0.0 { "+" } else { "−" }, dig, v.abs());
    let mut parts: Vec<(String, String)> = Vec::new();
    let dm = machines(&locked) - machines(&best);
    if dm.abs() > 0.05 {
        parts.push((format!("{} machines", sg(dm, 1)), format!("机器 {} 台", sg(dm, 1))));
    }
    for (name, d) in raw.values().filter(|(_, d)| d.abs() > 0.05) {
        parts.push((format!("{name} {}/min", sg(*d, 1)), format!("{name} {}/分钟", sg(*d, 1))));
    }
    let dp = mw(&locked) - mw(&best);
    if dp.abs() > 0.05 {
        parts.push((format!("{} MW", sg(dp, 1)), format!("电力 {} MW", sg(dp, 1))));
    }
    let rel = if best.objective.abs() > 1e-9 { (locked.objective - best.objective) / best.objective.abs() * 100.0 } else { 0.0 };
    if rel.abs() < 0.05 && parts.is_empty() {
        return Some(data::tr(
            "Locked recipes cost nothing extra: the best plan uses them too.",
            "锁定的配方没有额外代价：最优方案也用它们。",
        ));
    }
    let en: Vec<&str> = parts.iter().map(|p| p.0.as_str()).collect();
    let zh: Vec<&str> = parts.iter().map(|p| p.1.as_str()).collect();
    // locking an alternate also switches it on, so the locked plan can beat the unlocked one
    let (en_how, zh_how) = if rel >= 0.0 { ("worse", "高") } else { ("better", "低") };
    Some(data::tr(
        &format!(
            "With these locks the plan scores {:.1}% {en_how} on your optimisation goal than without. Changes: {}.",
            rel.abs(), en.join(", ")
        ),
        &format!("锁定配方后，按当前优化目标的总代价比不锁定{zh_how} {:.1}%。变化：{}。", rel.abs(), zh.join("，")),
    ))
}

/// Mall mode (memo step 29): plan each target alone (continuous) and keep, per input, the largest
/// need and the target behind it. Empty unless `mall` is on with two or more targets.
pub fn mall_lines(data: &GameData, settings: &PlanSettings) -> Vec<MallLine> {
    let targets: Vec<&ItemRate> = settings.targets.iter().filter(|t| t.rate > 0.0 && t.item != ELECTRICITY).collect();
    if !settings.mall || targets.len() < 2 {
        return vec![];
    }
    let mut out: BTreeMap<String, MallLine> = BTreeMap::new();
    for t in &targets {
        let mut s = settings.clone();
        s.mall = false;
        s.max_output = false;
        s.integer = false;
        s.targets = vec![(*t).clone()];
        let s = prepared_settings(data, &s).0;
        let p = lp::solve_quiet(data, &s);
        if p.status != Status::Optimal {
            continue;
        }
        let by = data.resolve_item(&t.item).map(|i| i.id.clone()).unwrap_or(t.item.clone());
        let lines = p
            .raw
            .iter()
            .chain(&p.supplied)
            .map(|l| (l.item.clone(), l.name.clone(), l.rate))
            .chain(std::iter::once((ELECTRICITY.to_string(), data::tr("Power (MW)", "电力 (MW)"), p.production_power + p.extraction_power)));
        for (item, name, rate) in lines {
            if rate <= 1e-9 {
                continue;
            }
            let e = out.entry(item.clone()).or_insert(MallLine { item, name, rate: 0.0, by: by.clone(), sum: 0.0 });
            e.sum += rate;
            if rate > e.rate {
                e.rate = rate;
                e.by = by.clone();
            }
        }
    }
    let mut v: Vec<MallLine> = out.into_values().collect();
    v.sort_by(|a, b| (a.item == ELECTRICITY).cmp(&(b.item == ELECTRICITY)).then(a.name.cmp(&b.name)));
    v
}
