//! The Mastery Helper page: total mastery XP, rank progress, summary boxes, and the
//! "best ways to level up mastery" lists (Easy, From relics, With platinum, Market, Dojo,
//! Crafting trees).
//!
//! Mastery sources (Warframe wiki, Mastery Rank):
//! - items: 200 per rank for Warframe-like items, 100 per rank for weapons (up to the item's max rank)
//! - star chart nodes: a per-node amount for the first completion, and again on The Steel Path
//! - junctions: 1,000 each, and again on The Steel Path
//! - Railjack and Drifter intrinsics: 1,500 per rank
//!
//! Rank n starts at 2,500 × n² XP up to rank 30; Legendary rank L at 2,250,000 + 147,500 × L.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use serde::Serialize;
use tauri::State;

use crate::acquisition::WikiData;
use crate::foundry::{self, FoundryItem, PartView};
use crate::pipeline::Shared;
use crate::translate::nodes::NodeData;
use crate::translate::wfcd::split_relic_name;
use crate::translate::{
    needs_gilding, Flat, ItemIndex, Tab, XpCurve, ACCOUNT, GILDED, INTRINSICS, MASTERY, MISSIONS, STEEL_PATH, UNGILDED_XP,
};

pub const JUNCTION_XP: i64 = 1000;
pub const INTRINSIC_XP: i64 = 1500;
const MAX_INTRINSIC_RANK: i64 = 10;
const RAILJACK_SKILLS: [&str; 5] = ["LPS_TACTICAL", "LPS_PILOTING", "LPS_GUNNERY", "LPS_ENGINEERING", "LPS_COMMAND"];
const DRIFTER_SKILLS: [&str; 4] = ["LPS_DRIFT_RIDING", "LPS_DRIFT_COMBAT", "LPS_DRIFT_OPPORTUNITY", "LPS_DRIFT_ENDURANCE"];
/// Sold in the Market for credits but in neither WFCD's nor the wiki's blueprint data (wiki pages
/// Mk1 and Sentinel): (name, credits, sold built rather than as a blueprint).
const MARKET_EXTRA: [(&str, i64, bool); 13] = [
    ("Mk1-Braton", 15_000, true),
    ("Mk1-Paris", 15_000, true),
    ("Mk1-Kunai", 15_000, true),
    ("Mk1-Furax", 15_000, true),
    ("Mk1-Furis", 15_000, true),
    ("Mk1-Strun", 15_000, true),
    ("Mk1-Bo", 15_000, true),
    ("Taxon", 5_000, false),
    ("Carrier", 100_000, false),
    ("Dethcube", 100_000, false),
    ("Diriga", 100_000, false),
    ("Shade", 100_000, false),
    ("Wyrm", 100_000, false),
];
/// Every planet junction; used if the node data doesn't list them.
const DEFAULT_JUNCTIONS: i64 = 13;

/// Total mastery XP needed to reach a rank.
pub fn rank_threshold(rank: u32) -> i64 {
    let r = i64::from(rank);
    if rank <= 30 { 2500 * r * r } else { 2_250_000 + 147_500 * (r - 30) }
}

#[derive(Debug, Default, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Breakdown {
    pub items: i64,
    pub nodes: i64,
    pub steel_path_nodes: i64,
    pub junctions: i64,
    pub intrinsics: i64,
}

impl Breakdown {
    pub fn total(&self) -> i64 {
        self.items + self.nodes + self.steel_path_nodes + self.junctions + self.intrinsics
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub label: String,
    pub done: i64,
    pub total: i64,
}

fn progress(label: &str, done: i64, total: i64) -> Progress {
    Progress { label: label.to_string(), done, total }
}

/// One suggestion in the "best ways to level up" list.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    pub path: String,
    pub name: String,
    pub image: Option<String>,
    pub tab: Tab,
    /// Account mastery XP still to gain from this item.
    pub xp_gain: i64,
    pub rank: u32,
    pub max_rank: u32,
    pub owned: bool,
    /// Its main blueprint is in the foundry right now.
    pub building: bool,
    pub favorite: bool,
    pub parts: Vec<PartView>,
    /// From relics: relic-dropped parts owned, out of how many the set has.
    pub relic_parts_owned: u32,
    pub relic_parts_total: u32,
    /// From relics: owned relics (name without refinement) that drop a still-missing part.
    pub relic_sources: Vec<String>,
    /// From relics: every relic part is already owned.
    pub ready: bool,
    /// With platinum: parts to buy and how many of each.
    pub buy: Vec<BuyPart>,
    /// With platinum: none of the set's parts are owned (resources aside), so buying the whole
    /// set is the thing to compare.
    pub owns_no_parts: bool,
    /// From relics: each relic part still missing, with the owned relics that drop it.
    pub relic_needs: Vec<RelicNeed>,
    /// Easy: "owned", "building", "ready" (every part built and the resources there: build it
    /// now) or "set" (every part held, some still only as blueprints to craft).
    pub stage: &'static str,
    /// MOAs, Hounds, Predasites and Vulpaphylas give mastery only after gilding: how many more
    /// times it must reach max rank (2, or 1 when a copy is already maxed and waits to be gilded).
    /// 0 for every other item, and once a copy is gilded (then it levels like anything else).
    pub maxes_left: u32,
    /// Dojo: the Clan Dojo lab that researches it ("Tenno Lab").
    pub lab: Option<String>,
    /// Market: what it costs in credits, and whether that buys it built (Mk1 weapons) rather
    /// than its blueprint.
    pub market_credits: Option<i64>,
    pub market_built: bool,
}

/// A set part still missing, and where to get it: the owned relics that drop it, or buying it.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RelicNeed {
    /// What relics drop and warframe.market trades (a warframe part's blueprint).
    pub path: String,
    pub name: String,
    pub image: Option<String>,
    pub overlay: Option<String>,
    /// How many more are needed.
    pub missing: i64,
    /// Owned relics that drop it, most likely first.
    pub relics: Vec<RelicDrop>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RelicDrop {
    /// Relic name without refinement ("Meso V15").
    pub name: String,
    /// Relics of this name held, every refinement counted.
    pub owned: i64,
    /// Drop chance (%) at Intact.
    pub chance: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BuyPart {
    pub path: String,
    pub count: i64,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MasteryData {
    pub has_data: bool,
    pub rank: u32,
    pub total_xp: i64,
    pub rank_start: i64,
    pub next_rank: i64,
    /// Enough XP for the next rank: the rank test is available.
    pub ready_for_test: bool,
    pub breakdown: Breakdown,
    pub content: Vec<Progress>,
    pub star_chart: Vec<Progress>,
    pub intrinsics: Vec<Progress>,
    pub easy: Vec<Suggestion>,
    pub relics: Vec<Suggestion>,
    pub platinum: Vec<Suggestion>,
    /// Crafting trees: one card per item built from other masterable items, the ones still to
    /// master first (most XP first), then the mastered ones.
    pub crafted: Vec<Suggestion>,
    /// Market: items whose blueprint (or the item, for Mk1 weapons) the Market sells for credits.
    /// Dojo: items researched in a Clan Dojo lab. Both ordered like Crafting trees.
    pub market: Vec<Suggestion>,
    pub dojo: Vec<Suggestion>,
    pub trees: CraftWeb,
}

/// Items built from other masterable items (Akjagara from Akbolto and Dual Skana, Akbolto from two
/// Boltos, Bolto from a Lato), as one web: a weapon used in several builds appears once.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CraftWeb {
    pub nodes: Vec<WebNode>,
    pub links: Vec<WebLink>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebNode {
    pub path: String,
    pub name: String,
    pub image: Option<String>,
    pub mastered: bool,
    pub owned: i64,
    pub rank: u32,
    pub max_rank: u32,
}

/// `from` is built into `to`, `count` of it per build.
#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WebLink {
    pub from: String,
    pub to: String,
    pub count: u32,
}

/// The crafting web from the Foundry list: every item with another masterable item among its
/// parts, and those parts, by name.
fn craft_web(items: &[FoundryItem]) -> CraftWeb {
    let by_path: HashMap<&str, &FoundryItem> = items.iter().map(|i| (i.path.as_str(), i)).collect();
    let links: Vec<WebLink> = items
        .iter()
        .flat_map(|i| {
            i.parts
                .iter()
                .filter(|p| by_path.contains_key(p.path.as_str()))
                .map(|p| WebLink { from: p.path.clone(), to: i.path.clone(), count: p.needed })
        })
        .collect();
    let used: HashSet<&str> = links.iter().flat_map(|l| [l.from.as_str(), l.to.as_str()]).collect();
    let nodes = items
        .iter()
        .filter(|i| used.contains(i.path.as_str()))
        .map(|i| WebNode {
            path: i.path.clone(),
            name: i.name.clone(),
            image: i.image.clone(),
            mastered: i.mastered,
            owned: i.owned,
            rank: i.rank,
            max_rank: i.max_rank,
        })
        .collect();
    CraftWeb { nodes, links }
}

fn has(current: &Flat, section: &str, item: &str) -> i64 {
    current.get(&(section.to_string(), item.to_string())).copied().unwrap_or(0)
}

fn section<'a>(current: &'a Flat, name: &'a str) -> impl Iterator<Item = (&'a str, i64)> + 'a {
    current.iter().filter(move |((s, _), _)| s == name).map(|((_, item), v)| (item.as_str(), *v))
}

/// Builds the whole page. Pure, so it can be tested without Tauri.
pub fn build(
    index: &ItemIndex,
    nodes: &NodeData,
    current: &Flat,
    favorites: &HashSet<String>,
    wiki: &WikiData,
) -> MasteryData {
    let curves: HashMap<&str, (XpCurve, Tab)> =
        index.masterables().iter().map(|m| (m.path.as_str(), (m.curve, m.tab))).collect();

    // --- Total XP ---
    let mut b = Breakdown::default();
    // The total uses XPInfo only: that matched the AlecaFrame reference to within the account's
    // progress since the screenshot. Gilded companions levelled only on the copy (Predasites,
    // Vulpaphylas, hound heads) show as mastered via `mastery_xp`, but whether the game adds them to the total
    // is unconfirmed (it would add ~19,900 XP on the test account) — see milestone 11.
    for m in index.masterables() {
        let rank = m.curve.rank_for_xp(has(current, MASTERY, &m.path), m.max_rank);
        b.items += i64::from(rank) * m.curve.mastery_per_rank();
    }
    // The wiki lists junctions as nodes worth 1,000 XP; they're counted separately below, so
    // keep them out of the node list (counting both double-counted 22,000 XP on a real account).
    let counted: Vec<_> = nodes.counted().filter(|n| !is_junction(&n.tag)).collect();
    for n in &counted {
        if has(current, MISSIONS, &n.tag) > 0 {
            b.nodes += i64::from(n.xp);
        }
        if has(current, STEEL_PATH, &n.tag) > 0 {
            b.steel_path_nodes += i64::from(n.xp);
        }
    }
    let junctions_done = section(current, MISSIONS).filter(|(t, _)| is_junction(t)).count() as i64;
    let sp_junctions_done = section(current, STEEL_PATH).filter(|(t, _)| is_junction(t)).count() as i64;
    b.junctions = JUNCTION_XP * (junctions_done + sp_junctions_done);
    let intrinsic = |skills: &[&str]| -> i64 {
        skills.iter().map(|s| has(current, INTRINSICS, s).clamp(0, MAX_INTRINSIC_RANK)).sum()
    };
    let (railjack, drifter) = (intrinsic(&RAILJACK_SKILLS), intrinsic(&DRIFTER_SKILLS));
    b.intrinsics = INTRINSIC_XP * (railjack + drifter);

    let total_xp = b.total();
    let rank = has(current, ACCOUNT, "PlayerLevel").max(0) as u32;
    let (rank_start, next_rank) = (rank_threshold(rank), rank_threshold(rank + 1));

    // --- Summary boxes ---
    let items = foundry::build(index, current, favorites);
    let group = |f: &dyn Fn(Tab, XpCurve) -> bool| -> (i64, i64) {
        let list: Vec<&FoundryItem> = items
            .iter()
            .filter(|i| curves.get(i.path.as_str()).is_some_and(|&(c, t)| f(t, c)))
            .collect();
        (list.iter().filter(|i| i.mastered).count() as i64, list.len() as i64)
    };
    let frames = group(&|t, c| t == Tab::Warframe || (t == Tab::Arch && c == XpCurve::Frame));
    let weapons = group(&|t, c| c == XpCurve::Weapon && t != Tab::Companion);
    let companions = group(&|t, _| t == Tab::Companion);
    let kdrives = group(&|t, c| t == Tab::Modular && c == XpCurve::Frame);
    let mut content = vec![
        progress("Warframes / Archwings", frames.0, frames.1),
        progress("Weapons", weapons.0, weapons.1),
        progress("Companions", companions.0, companions.1),
    ];
    if kdrives.1 > 0 {
        content.push(progress("K-Drives", kdrives.0, kdrives.1));
    }

    let junction_total = match nodes.counted().filter(|n| is_junction(&n.tag)).count() as i64 {
        0 => DEFAULT_JUNCTIONS,
        listed => listed,
    };
    let star_chart = vec![
        progress("Normal", counted.iter().filter(|n| has(current, MISSIONS, &n.tag) > 0).count() as i64, counted.len() as i64),
        progress("Junctions", junctions_done, junction_total),
        progress("Steel Path", counted.iter().filter(|n| has(current, STEEL_PATH, &n.tag) > 0).count() as i64, counted.len() as i64),
        progress("Steel Path junctions", sp_junctions_done, junction_total),
    ];
    let intrinsics = vec![
        progress("Railjack", railjack, MAX_INTRINSIC_RANK * RAILJACK_SKILLS.len() as i64),
        progress("Duviri", drifter, MAX_INTRINSIC_RANK * DRIFTER_SKILLS.len() as i64),
    ];

    // --- Best ways to level up ---
    // An item whose main blueprint is in the foundry will be owned soon; it belongs in Easy, not in
    // the relic or platinum lists. (Matches AlecaFrame, which marks these "Owned".)
    let building = |i: &FoundryItem| {
        i.parts.iter().any(|p| p.path.ends_with("Blueprint") && has(current, "PendingRecipes", &p.path) > 0)
    };
    let maxes_left = |i: &FoundryItem| -> u32 {
        if !needs_gilding(&i.path) || i.mastered || has(current, GILDED, &i.path) > 0 || has(current, MASTERY, &i.path) > 0 {
            return 0;
        }
        let maxed = curves
            .get(i.path.as_str())
            .is_some_and(|&(c, _)| has(current, UNGILDED_XP, &i.path) >= c.xp_for_rank(i.max_rank));
        if maxed { 1 } else { 2 }
    };
    let suggestion = |i: &FoundryItem| -> Suggestion {
        let per = curves.get(i.path.as_str()).map_or(100, |&(c, _)| c.mastery_per_rank());
        Suggestion {
            path: i.path.clone(),
            name: i.name.clone(),
            image: i.image.clone(),
            tab: i.tab,
            xp_gain: i64::from(i.max_rank.saturating_sub(i.rank)) * per,
            rank: i.rank,
            max_rank: i.max_rank,
            owned: i.owned > 0,
            building: building(i),
            favorite: i.favorite,
            parts: i.parts.clone(),
            relic_parts_owned: 0,
            relic_parts_total: 0,
            relic_sources: Vec::new(),
            ready: false,
            buy: Vec::new(),
            owns_no_parts: false,
            relic_needs: Vec::new(),
            stage: if i.owned > 0 { "owned" } else if building(i) { "building" } else { "" },
            maxes_left: maxes_left(i),
            lab: None,
            market_credits: None,
            market_built: false,
        }
    };
    let to_get = |i: &&FoundryItem| i.owned == 0 && !i.mastered && !building(i);

    // A full set: every part held (built, or as its blueprint), resources aside. A part that is a
    // build of its own (Equinox's Day and Night aspects) counts as a blueprint only with its own
    // Chassis, Neuroptics and Systems held too.
    let held = |stem: &str| has(current, "MiscItems", &format!("{stem}Component")) + has(current, "Recipes", &format!("{stem}Blueprint")) > 0;
    let part_held = |p: &PartView| {
        if p.owned - p.blueprints >= i64::from(p.needed) {
            return true; // built
        }
        if p.owned < i64::from(p.needed) {
            return false;
        }
        match nested_part(&p.path) {
            Some(stem) => ["Chassis", "Helmet", "Systems"].iter().all(|sub| held(&format!("{stem}{sub}"))),
            None => true,
        }
    };
    let full_set =
        |i: &FoundryItem| !i.parts.is_empty() && i.parts.iter().all(|p| is_resource(index, &p.path) || part_held(p));
    // Easy: not mastered, and owned, being built, ready to build, or a full set to craft.
    let mut easy: Vec<Suggestion> = items
        .iter()
        .filter(|i| !i.mastered && (i.owned > 0 || building(i) || i.ready_to_build || full_set(i)))
        .map(|i| {
            let s = suggestion(i);
            let stage = if !s.stage.is_empty() { s.stage } else if i.ready_to_build { "ready" } else { "set" };
            Suggestion { stage, ..s }
        })
        .collect();
    // Least effort first: owned or building (just level it), then ready to build, then sets to craft.
    let effort = |s: &Suggestion| match s.stage {
        "owned" | "building" => 0,
        "ready" => 1,
        _ => 2,
    };
    easy.sort_by(|a, b| effort(a).cmp(&effort(b)).then(b.xp_gain.cmp(&a.xp_gain)).then_with(|| a.name.cmp(&b.name)));

    // From relics: sets closest to being built, where every relic part still missing drops from a
    // relic the account holds. Fewest missing parts first; ready-to-build sets at the top.
    let drops = relic_drops(index);
    let relic_counts = owned_relic_counts(index, current);
    let owned_relics: HashSet<&str> = relic_counts.keys().copied().collect();
    // Relics drop Warframe *part blueprints* (`…ChassisBlueprint`) while the recipe lists the built
    // part (`…ChassisComponent`). Map each part to what relics actually drop, and count owning
    // either the built part or its blueprint.
    let relic_key = |path: &str| -> Option<String> {
        if drops.contains_key(path) {
            return Some(path.to_string());
        }
        let blueprint = format!("{}Blueprint", path.strip_suffix("Component")?);
        drops.contains_key(blueprint.as_str()).then_some(blueprint)
    };
    let mut relics: Vec<Suggestion> = items
        .iter()
        .filter(to_get)
        // Prime sets only: WFCD's Requiem relic data also lists a few non-prime weapons (Aegrit,
        // Slaytra, Tatsu), which aren't sets you build from relics.
        .filter(|i| i.is_prime)
        .filter_map(|i| {
            // (part, what relics drop for it, how many owned; the Foundry's count includes the
            // part's blueprint)
            let relic_parts: Vec<(&PartView, String, i64)> =
                i.parts.iter().filter_map(|p| Some((p, relic_key(&p.path)?, p.owned))).collect();
            if relic_parts.is_empty() {
                return None;
            }
            let missing: Vec<&(&PartView, String, i64)> =
                relic_parts.iter().filter(|(p, _, owned)| *owned < i64::from(p.needed)).collect();
            let mut sources: Vec<String> = Vec::new();
            for (_, key, _) in &missing {
                let from: Vec<&str> =
                    drops[key.as_str()].iter().map(|(r, _)| *r).filter(|r| owned_relics.contains(r)).collect();
                if from.is_empty() {
                    return None; // a missing part no owned relic drops
                }
                sources.extend(from.iter().map(|r| r.to_string()));
            }
            sources.sort();
            sources.dedup();
            let relic_needs = missing
                .iter()
                .map(|(p, key, owned)| {
                    let mut relics: Vec<RelicDrop> = drops[key.as_str()]
                        .iter()
                        .filter(|(r, _)| owned_relics.contains(r))
                        .map(|(r, chance)| RelicDrop {
                            name: r.to_string(),
                            owned: relic_counts.get(r).copied().unwrap_or(0),
                            chance: *chance,
                        })
                        .collect();
                    relics.sort_by(|a, b| b.chance.total_cmp(&a.chance).then(b.owned.cmp(&a.owned)).then(a.name.cmp(&b.name)));
                    RelicNeed {
                        path: key.clone(),
                        name: index.display_name(key),
                        image: p.image.clone(),
                        overlay: p.overlay.clone(),
                        missing: i64::from(p.needed) - owned,
                        relics,
                    }
                })
                .collect();
            let parts = i.parts.clone();
            Some(Suggestion {
                relic_parts_owned: (relic_parts.len() - missing.len()) as u32,
                relic_parts_total: relic_parts.len() as u32,
                relic_sources: sources,
                relic_needs,
                ready: missing.is_empty(),
                parts,
                ..suggestion(i)
            })
        })
        .collect();
    relics.sort_by(|a, b| {
        let missing = |s: &Suggestion| s.relic_parts_total - s.relic_parts_owned;
        missing(a)
            .cmp(&missing(b))
            .then_with(|| (b.relic_parts_owned * a.relic_parts_total).cmp(&(a.relic_parts_owned * b.relic_parts_total)))
            .then_with(|| b.xp_gain.cmp(&a.xp_gain))
            .then_with(|| a.name.cmp(&b.name))
    });

    // With platinum: not owned, not mastered; the parts still missing, except farmable resources.
    let platinum: Vec<Suggestion> = items
        .iter()
        .filter(to_get)
        .filter(|i| !i.parts.is_empty())
        .filter_map(|i| {
            let buy: Vec<BuyPart> = i
                .parts
                .iter()
                .filter(|p| p.owned < i64::from(p.needed) && !is_resource(index, &p.path))
                .map(|p| BuyPart { path: p.path.clone(), count: i64::from(p.needed) - p.owned })
                .collect();
            let owns_no_parts = i.parts.iter().all(|p| p.owned == 0 || is_resource(index, &p.path));
            (!buy.is_empty()).then(|| Suggestion { buy, owns_no_parts, ..suggestion(i) })
        })
        .collect();

    // Crafting trees: items with another masterable item among their parts.
    let mut crafted: Vec<Suggestion> = items
        .iter()
        .filter(|i| i.parts.iter().any(|p| curves.contains_key(p.path.as_str())))
        .map(suggestion)
        .collect();
    crafted.sort_by(still_to_master);

    // Dojo: researched in a Clan Dojo lab. Market: a credit price from WFCD or the wiki, or a
    // known sale; WFCD prices lab blueprints too (Banshee), which the Market doesn't sell.
    let mut dojo = Vec::new();
    let mut market = Vec::new();
    for i in &items {
        if let Some(lab) = wiki.research_lab(&i.name) {
            dojo.push(Suggestion { lab: Some(lab.to_string()), ..suggestion(i) });
            continue;
        }
        let extra = MARKET_EXTRA.iter().find(|(name, _, _)| *name == i.name);
        let blueprint = index.build_of(&i.path).and_then(|b| b.bp_cost).or_else(|| wiki.market_blueprint_cost(&i.name));
        let sale = extra.map(|&(_, c, built)| (c, built)).or(blueprint.map(|c| (c, false)));
        if let Some((credits, built)) = sale {
            market.push(Suggestion { market_credits: Some(credits), market_built: built, ..suggestion(i) });
        }
    }
    dojo.sort_by(still_to_master);
    market.sort_by(still_to_master);

    MasteryData {
        has_data: !current.is_empty(),
        rank,
        total_xp,
        rank_start,
        next_rank,
        ready_for_test: total_xp >= next_rank,
        breakdown: b,
        content,
        star_chart,
        intrinsics,
        easy,
        relics,
        platinum,
        crafted,
        market,
        dojo,
        trees: craft_web(&items),
    }
}

/// Items still to master first (most XP first), then the mastered ones, by name within each.
fn still_to_master(a: &Suggestion, b: &Suggestion) -> std::cmp::Ordering {
    let done = |s: &Suggestion| s.xp_gain == 0;
    done(a).cmp(&done(b)).then(b.xp_gain.cmp(&a.xp_gain)).then_with(|| a.name.cmp(&b.name))
}

/// Junction tags look like "EarthToVenusJunction".
fn is_junction(tag: &str) -> bool {
    tag.ends_with("Junction")
}

/// Farmable resources (Orokin Cells, Neurodes, …) aren't bought on warframe.market.
pub(crate) fn is_resource(index: &ItemIndex, path: &str) -> bool {
    index.get(path).is_some_and(|i| matches!(i.file.as_str(), "Resources" | "Misc" | "Fish" | "Gear"))
}

/// A part built from parts of its own, which WFCD doesn't list: Equinox's aspects (Night is
/// `AnimaComponent`, Day is `AnimusComponent`), each from its own Chassis, Neuroptics (`Helmet`) and
/// Systems. Returns the path stem those parts share (`…/WarframeRecipes/Anima`).
fn nested_part(path: &str) -> Option<&str> {
    const ASPECTS: [&str; 2] =
        ["/Lotus/Types/Recipes/WarframeRecipes/AnimaComponent", "/Lotus/Types/Recipes/WarframeRecipes/AnimusComponent"];
    ASPECTS.contains(&path).then(|| path.strip_suffix("Component")).flatten()
}

/// Part path → the relics (name without refinement) that drop it, with the Intact chance (%).
fn relic_drops(index: &ItemIndex) -> HashMap<&str, Vec<(&str, f64)>> {
    let mut out: HashMap<&str, Vec<(&str, f64)>> = HashMap::new();
    for (relic, rewards) in index.relics() {
        for r in rewards {
            out.entry(r.path.as_str()).or_default().push((relic, r.chance));
        }
    }
    out
}

/// Relics the account holds, by name without refinement, with every refinement counted.
pub(crate) fn owned_relic_counts<'a>(index: &'a ItemIndex, current: &'a Flat) -> HashMap<&'a str, i64> {
    let mut out: HashMap<&str, i64> = HashMap::new();
    for (path, n) in section(current, "MiscItems").filter(|(_, n)| *n > 0) {
        if let Some(i) = index.get(path).filter(|i| i.file == "Relics") {
            *out.entry(split_relic_name(&i.name).0).or_default() += n;
        }
    }
    out
}

#[tauri::command]
pub fn get_mastery(shared: State<'_, Arc<Shared>>) -> Result<MasteryData, String> {
    let index = shared.items.read().unwrap().clone();
    let nodes = shared.nodes.read().unwrap().clone();
    let guard = shared.store.lock().unwrap();
    let store = guard.as_ref().ok_or("Inventory database is unavailable")?;
    let Some(account) = store.latest_account().map_err(|e| e.to_string())? else {
        return Ok(MasteryData::default());
    };
    let current = store.current(&account).map_err(|e| e.to_string())?;
    let favorites = store.favorites(&account).map_err(|e| e.to_string())?;
    let wiki = shared.wiki.read().unwrap().clone();
    Ok(build(&index, &nodes, &current, &favorites, &wiki))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translate::parse;

    #[test]
    fn rank_thresholds() {
        assert_eq!(rank_threshold(27), 1_822_500);
        assert_eq!(rank_threshold(28) - rank_threshold(27), 137_500, "matches the reference screenshot");
        assert_eq!(rank_threshold(30), 2_250_000);
        assert_eq!(rank_threshold(31), 2_397_500, "Legendary 1");
    }

    fn index() -> ItemIndex {
        ItemIndex::build(&[
            (
                "Warframes".into(),
                br#"[{"uniqueName":"/Frost","name":"Frost Prime","masterable":true,"isPrime":true,
                    "components":[{"uniqueName":"/Lotus/Types/Recipes/FrostPrimeBlueprint","itemCount":1},
                                  {"uniqueName":"/Lotus/Types/Recipes/FrostPrimeChassis","itemCount":1},
                                  {"uniqueName":"/Cell","itemCount":2}]},
                    {"uniqueName":"/Volt","name":"Volt","masterable":true}]"#
                    .to_vec(),
            ),
            ("Primary".into(), br#"[{"uniqueName":"/Braton","name":"Braton","masterable":true}]"#.to_vec()),
            (
                "Components".into(),
                br#"[{"uniqueName":"/Lotus/Types/Recipes/FrostPrimeBlueprint","name":"Blueprint"},
                    {"uniqueName":"/Lotus/Types/Recipes/FrostPrimeChassis","name":"Chassis"}]"#
                    .to_vec(),
            ),
            ("Misc".into(), br#"[{"uniqueName":"/Cell","name":"Orokin Cell"}]"#.to_vec()),
            (
                "Relics".into(),
                br#"[{"uniqueName":"/R/A","name":"Lith F1 Intact","rewards":[
                        {"chance":25.33,"item":{"uniqueName":"/Lotus/Types/Recipes/FrostPrimeBlueprint","name":"Frost Prime Blueprint"}},
                        {"chance":11,"item":{"uniqueName":"/Lotus/Types/Recipes/FrostPrimeChassis","name":"Frost Prime Chassis"}}]}]"#
                    .to_vec(),
            ),
        ])
    }

    #[test]
    fn market_and_dojo_lists() {
        let index = ItemIndex::build(&[
            (
                "Warframes".into(),
                br#"[{"uniqueName":"/Banshee","name":"Banshee","masterable":true,"buildPrice":25000,"bpCost":35000},
                    {"uniqueName":"/Excalibur","name":"Excalibur","masterable":true,"buildPrice":25000,"bpCost":35000},
                    {"uniqueName":"/Volt","name":"Volt","masterable":true}]"#
                    .to_vec(),
            ),
            (
                "Primary".into(),
                br#"[{"uniqueName":"/Mk1Braton","name":"Mk1-Braton","masterable":true},
                    {"uniqueName":"/Burston","name":"Burston","masterable":true}]"#
                    .to_vec(),
            ),
        ]);
        let wiki = WikiData::parse(
            Some(r#"return { Blueprints = { Burston = { BPCost = 20000, Credits = 15000, Result = "Burston" } } }"#),
            Some(r#"local Data = { ["Labs"] = { ["Tenno"] = { Name = "Tenno Lab" } },
                ["Research"] = { ['Banshee'] = { Lab = 'Tenno', Credits = 10000 } } }
                return Data"#),
            None,
        );
        let raw = r#"{"Suits": [{"ItemType": "/Excalibur"}], "XPInfo": [{"ItemType": "/Excalibur", "XP": 900000}]}"#;
        let d = build(&index, &NodeData::default(), &parse(raw.as_bytes()).unwrap().values, &HashSet::new(), &wiki);

        let dojo: Vec<(&str, Option<&str>)> = d.dojo.iter().map(|s| (s.name.as_str(), s.lab.as_deref())).collect();
        assert_eq!(dojo, [("Banshee", Some("Tenno Lab"))], "researched, though WFCD prices its blueprint");
        let market: Vec<(&str, Option<i64>, bool)> =
            d.market.iter().map(|s| (s.name.as_str(), s.market_credits, s.market_built)).collect();
        assert_eq!(
            market,
            [("Burston", Some(20_000), false), ("Mk1-Braton", Some(15_000), true), ("Excalibur", Some(35_000), false)],
            "still to master first, the mastered Excalibur last; Volt isn't sold"
        );
    }

    #[test]
    fn totals_boxes_and_lists() {
        let nodes = NodeData::from_lua(
            r#"{ Name = "A", Planet = "Mercury", MasteryExp = 24, InternalName = "SolNode1", IsTracked = true },
               { Name = "B", Planet = "Mercury", MasteryExp = 18, InternalName = "SolNode2", IsTracked = true },
               { Name = "Venus Junction", Planet = "Earth", MasteryExp = 1000, InternalName = "EarthToVenusJunction", IsTracked = true },
               { Name = "Relay", Planet = "Mercury", MasteryExp = 0, InternalName = "MercuryHUB" },"#,
        );
        let raw = r#"{
            "PlayerLevel": 1,
            "Suits": [{"ItemType": "/Volt"}],
            "XPInfo": [{"ItemType": "/Volt", "XP": 100000}, {"ItemType": "/Braton", "XP": 450000}],
            "Missions": [{"Tag": "SolNode1", "Completes": 3, "Tier": 1}, {"Tag": "SolNode2", "Completes": 1},
                         {"Tag": "EarthToVenusJunction", "Completes": 1, "Tier": 1}],
            "PlayerSkills": {"LPS_TACTICAL": 9, "LPS_DRIFT_COMBAT": 10},
            "MiscItems": [{"ItemCount": 2, "ItemType": "/R/A"}, {"ItemCount": 1, "ItemType": "/Cell"}]
        }"#;
        let current = parse(raw.as_bytes()).unwrap().values;
        let d = build(&index(), &nodes, &current, &HashSet::new(), &WikiData::default());

        // Volt rank 10 (100,000 = 1000 × 10²) → 2,000; Braton rank 30 → 3,000.
        assert_eq!(d.breakdown.items, 5_000);
        assert_eq!((d.breakdown.nodes, d.breakdown.steel_path_nodes), (42, 24), "junction not counted as a node");
        assert_eq!(d.breakdown.junctions, 2_000, "junction + its Steel Path");
        assert_eq!(d.star_chart[1], progress("Junctions", 1, 1), "junction total from the node data");
        assert_eq!(d.breakdown.intrinsics, 19 * 1_500);
        assert_eq!(d.total_xp, 5_000 + 66 + 2_000 + 28_500);
        assert_eq!((d.rank, d.rank_start, d.next_rank), (1, 2_500, 10_000));
        assert!(d.ready_for_test);

        assert_eq!(d.star_chart[0], progress("Normal", 2, 2));
        assert_eq!(d.star_chart[2], progress("Steel Path", 1, 2));
        assert_eq!(d.intrinsics[0], progress("Railjack", 9, 50));
        assert_eq!(d.content[0], progress("Warframes / Archwings", 0, 3), "Frost Prime, Volt, Plexus");

        assert_eq!(d.easy.len(), 1, "Volt: owned, not mastered");
        assert_eq!((d.easy[0].name.as_str(), d.easy[0].xp_gain), ("Volt", 20 * 200));

        assert_eq!(d.relics.len(), 1);
        let frost = &d.relics[0];
        assert_eq!((frost.relic_parts_owned, frost.relic_parts_total), (0, 2));
        assert_eq!(frost.relic_sources, vec!["Lith F1".to_string()], "both missing parts drop from the owned relic");

        let frost_buy = d.platinum.iter().find(|s| s.name == "Frost Prime").unwrap();
        assert_eq!(frost_buy.buy.len(), 2, "blueprint + chassis; Orokin Cell is a resource");
        assert!(!d.platinum.iter().any(|s| s.name == "Volt"), "owned items aren't bought");
        assert!(!frost.ready);
    }

    #[test]
    fn items_being_built_count_as_easy() {
        let raw = r#"{
            "PlayerLevel": 1,
            "Recipes": [{"ItemCount": 1, "ItemType": "/Lotus/Types/Recipes/FrostPrimeChassis"}],
            "PendingRecipes": [{"ItemType": "/Lotus/Types/Recipes/FrostPrimeBlueprint", "ItemId": {"$oid": "x"}}],
            "MiscItems": [{"ItemCount": 1, "ItemType": "/R/A"}]
        }"#;
        let current = parse(raw.as_bytes()).unwrap().values;
        let d = build(&index(), &NodeData::default(), &current, &HashSet::new(), &WikiData::default());
        let frost = d.easy.iter().find(|s| s.name == "Frost Prime").expect("in the foundry, so Easy");
        assert!(frost.building && !frost.owned);
        assert!(!d.relics.iter().any(|s| s.name == "Frost Prime"), "not something to farm");
        assert!(!d.platinum.iter().any(|s| s.name == "Frost Prime"), "not something to buy");
    }

    #[test]
    fn crafting_web_links_items_built_from_items() {
        let secondary = br#"[
            {"uniqueName":"/W/Lato","name":"Lato","masterable":true},
            {"uniqueName":"/W/Bolto","name":"Bolto","masterable":true,"components":[{"uniqueName":"/W/Lato"},{"uniqueName":"/W/BoltoBP"}]},
            {"uniqueName":"/W/Akbolto","name":"Akbolto","masterable":true,"components":[{"uniqueName":"/W/Bolto"},{"uniqueName":"/W/Bolto"}]},
            {"uniqueName":"/W/Vasto","name":"Vasto","masterable":true}]"#;
        let index = ItemIndex::build(&[("Secondary".into(), secondary.to_vec())]);
        let raw = r#"{"XPInfo":[{"ItemType":"/W/Lato","XP":450000}],"Pistols":[{"ItemType":"/W/Bolto","XP":10}]}"#;
        let current = parse(raw.as_bytes()).unwrap().values;
        let web = build(&index, &NodeData::default(), &current, &HashSet::new(), &WikiData::default()).trees;
        let mut names: Vec<&str> = web.nodes.iter().map(|n| n.name.as_str()).collect();
        names.sort();
        assert_eq!(names, ["Akbolto", "Bolto", "Lato"], "Vasto isn't part of any build");
        assert!(web.links.contains(&WebLink { from: "/W/Bolto".into(), to: "/W/Akbolto".into(), count: 2 }));
        assert!(web.links.contains(&WebLink { from: "/W/Lato".into(), to: "/W/Bolto".into(), count: 1 }));
        let lato = web.nodes.iter().find(|n| n.name == "Lato").unwrap();
        let bolto = web.nodes.iter().find(|n| n.name == "Bolto").unwrap();
        assert!(lato.mastered && !bolto.mastered && bolto.owned == 1);

        let data = build(&index, &NodeData::default(), &current, &HashSet::new(), &WikiData::default());
        let cards: Vec<(&str, i64)> = data.crafted.iter().map(|s| (s.name.as_str(), s.xp_gain)).collect();
        assert_eq!(cards, [("Akbolto", 3000), ("Bolto", 3000)], "one card per item built from items");
        assert_eq!(data.crafted[0].parts[0].needed, 2);
    }

    /// Easy also lists sets you hold every part of: ready to build (resources there too) after the
    /// items you own, then full sets still short of resources or with parts left to craft.
    #[test]
    fn full_and_ready_sets_are_easy() {
        let parts = r#"{"Recipes": [{"ItemCount": 1, "ItemType": "/Lotus/Types/Recipes/FrostPrimeBlueprint"},
                                    {"ItemCount": 1, "ItemType": "/Lotus/Types/Recipes/FrostPrimeChassis"}]"#;
        let set = format!("{parts}}}");
        let d = build(&index(), &NodeData::default(), &parse(set.as_bytes()).unwrap().values, &HashSet::new(), &WikiData::default());
        let frost = d.easy.iter().find(|s| s.name == "Frost Prime").expect("every part held, so Easy");
        assert_eq!(frost.stage, "set", "Orokin Cells still missing");

        let ready = format!(r#"{parts}, "MiscItems": [{{"ItemCount": 2, "ItemType": "/Cell"}}], "Suits": [{{"ItemType": "/Volt"}}]}}"#);
        let d = build(&index(), &NodeData::default(), &parse(ready.as_bytes()).unwrap().values, &HashSet::new(), &WikiData::default());
        let stages: Vec<(&str, &str)> = d.easy.iter().map(|s| (s.name.as_str(), s.stage)).collect();
        assert_eq!(stages, [("Volt", "owned"), ("Frost Prime", "ready")], "owned first, then ready to build");
    }

    /// Equinox's aspects are builds of their own: an aspect blueprint counts toward the set only
    /// with that aspect's Chassis, Neuroptics and Systems held too.
    #[test]
    fn equinox_aspects_need_their_own_parts() {
        let wr = "/Lotus/Types/Recipes/WarframeRecipes/";
        let index = ItemIndex::build(&[(
            "Warframes".into(),
            format!(
                r#"[{{"uniqueName":"/Lotus/Powersuits/YinYang/YinYang","name":"Equinox","masterable":true,
                "components":[{{"uniqueName":"{wr}AnimaAnimusBlueprint","itemCount":1}},{{"uniqueName":"{wr}AnimusComponent","itemCount":1}},
                {{"uniqueName":"{wr}AnimaComponent","itemCount":1}}]}}]"#
            )
            .into_bytes(),
        )]);
        let recipes = |extra: &[&str]| {
            let mut names = vec!["AnimaAnimusBlueprint", "AnimaBlueprint", "AnimusBlueprint", "AnimaChassisBlueprint", "AnimusChassisBlueprint"];
            names.extend_from_slice(extra);
            let rows: Vec<String> = names.iter().map(|n| format!(r#"{{"ItemCount": 1, "ItemType": "{wr}{n}"}}"#)).collect();
            format!(r#"{{"Recipes": [{}]}}"#, rows.join(","))
        };
        let easy = |raw: String| {
            let d = build(&index, &NodeData::default(), &parse(raw.as_bytes()).unwrap().values, &HashSet::new(), &WikiData::default());
            d.easy.iter().find(|s| s.name == "Equinox").map(|s| s.stage)
        };
        assert_eq!(easy(recipes(&[])), None, "aspect blueprints and chassis only");
        let all = ["AnimaHelmetBlueprint", "AnimaSystemsBlueprint", "AnimusHelmetBlueprint", "AnimusSystemsBlueprint"];
        assert_eq!(easy(recipes(&all)), Some("set"), "every aspect part held");
    }

    #[test]
    fn all_relic_parts_owned_is_ready() {
        let raw = r#"{
            "Recipes": [{"ItemCount": 1, "ItemType": "/Lotus/Types/Recipes/FrostPrimeBlueprint"},
                        {"ItemCount": 1, "ItemType": "/Lotus/Types/Recipes/FrostPrimeChassis"}],
            "MiscItems": [{"ItemCount": 1, "ItemType": "/R/A"}]
        }"#;
        let current = parse(raw.as_bytes()).unwrap().values;
        let d = build(&index(), &NodeData::default(), &current, &HashSet::new(), &WikiData::default());
        let frost = d.relics.iter().find(|s| s.name == "Frost Prime").unwrap();
        assert!(frost.ready);
        assert_eq!((frost.relic_parts_owned, frost.relic_parts_total), (2, 2));
        assert!(frost.relic_sources.is_empty(), "nothing left to open");
    }

    #[test]
    fn warframe_parts_match_their_relic_blueprints() {
        // Real shape: the recipe lists built parts (…Component); relics drop part blueprints (…Blueprint).
        let wr = "/Lotus/Types/Recipes/WarframeRecipes/";
        let warframes = format!(
            r#"[{{"uniqueName":"/Lavos","name":"Lavos Prime","masterable":true,"isPrime":true,"components":[
                {{"uniqueName":"{wr}LavosPrimeBlueprint","itemCount":1}},
                {{"uniqueName":"{wr}LavosPrimeChassisComponent","itemCount":1}},
                {{"uniqueName":"{wr}LavosPrimeHelmetComponent","itemCount":1}}]}}]"#
        );
        let relics = format!(
            r#"[{{"uniqueName":"/R/L","name":"Lith L1 Intact","rewards":[
                {{"chance":25.33,"item":{{"uniqueName":"{wr}LavosPrimeBlueprint","name":"Lavos Prime Blueprint"}}}},
                {{"chance":11,"item":{{"uniqueName":"{wr}LavosPrimeChassisBlueprint","name":"Lavos Prime Chassis Blueprint"}}}},
                {{"chance":2,"item":{{"uniqueName":"{wr}LavosPrimeHelmetBlueprint","name":"Lavos Prime Neuroptics Blueprint"}}}}]}}]"#
        );
        let index = ItemIndex::build(&[("Warframes".into(), warframes.into_bytes()), ("Relics".into(), relics.into_bytes())]);
        let raw = format!(
            r#"{{"Recipes": [{{"ItemCount": 1, "ItemType": "{wr}LavosPrimeBlueprint"}},
                             {{"ItemCount": 1, "ItemType": "{wr}LavosPrimeChassisBlueprint"}}],
                "MiscItems": [{{"ItemCount": 1, "ItemType": "/R/L"}}]}}"#
        );
        let d = build(&index, &NodeData::default(), &parse(raw.as_bytes()).unwrap().values, &HashSet::new(), &WikiData::default());
        let lavos = d.relics.iter().find(|s| s.name == "Lavos Prime").unwrap();
        assert_eq!((lavos.relic_parts_owned, lavos.relic_parts_total), (2, 3), "chassis blueprint counts as the chassis");
        assert!(!lavos.ready, "neuroptics still missing");
        assert_eq!(lavos.relic_sources, vec!["Lith L1".to_string()]);
        let icon = |suffix: &str| lavos.parts.iter().find(|p| p.path.ends_with(suffix)).unwrap().owned;
        assert_eq!(icon("ChassisComponent"), 1, "the chassis icon shows the owned chassis blueprint");
        assert_eq!(icon("HelmetComponent"), 0);
    }

    #[test]
    fn closest_sets_first_and_only_with_owned_relics() {
        // Frost has 1 of 2 relic parts; no relic is owned for the missing one → not listed.
        let no_relic = r#"{"Recipes": [{"ItemCount": 1, "ItemType": "/Lotus/Types/Recipes/FrostPrimeBlueprint"}]}"#;
        let d = build(&index(), &NodeData::default(), &parse(no_relic.as_bytes()).unwrap().values, &HashSet::new(), &WikiData::default());
        assert!(d.relics.is_empty(), "missing part, but no owned relic drops it");

        // Same, with the relic owned → listed as 1/2.
        let with_relic = r#"{"Recipes": [{"ItemCount": 1, "ItemType": "/Lotus/Types/Recipes/FrostPrimeBlueprint"}],
            "MiscItems": [{"ItemCount": 3, "ItemType": "/R/A"}]}"#;
        let d = build(&index(), &NodeData::default(), &parse(with_relic.as_bytes()).unwrap().values, &HashSet::new(), &WikiData::default());
        let frost = &d.relics[0];
        assert_eq!((frost.relic_parts_owned, frost.relic_parts_total, frost.ready), (1, 2, false));
        // The popup's breakdown: the one missing part, the owned relic that drops it, held 3 times.
        assert_eq!(frost.relic_needs.len(), 1);
        let need = &frost.relic_needs[0];
        assert_eq!(need.missing, 1);
        assert_eq!(need.relics.iter().map(|r| r.owned).collect::<Vec<_>>(), [3]);
    }
}




