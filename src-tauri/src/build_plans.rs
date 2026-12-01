use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use serde::Serialize;
use tauri::State;

use crate::acquisition::{BlueprintRecipes, WikiData};
use crate::foundry;
use crate::pipeline::Shared;
use crate::translate::{Flat, ItemIndex, CURRENCY};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BuildPlans {
    account: Option<String>,
    blueprints: Vec<Blueprint>,
    credits: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Blueprint {
    path: String,
    name: String,
    image: Option<String>,
    owned: i64,
    credits: Option<i64>,
    ingredients: Option<Vec<Material>>,
}

#[derive(Serialize, PartialEq, Debug)]
struct Material {
    path: Option<String>,
    name: String,
    image: Option<String>,
    needed: i64,
    owned: Option<i64>,
}

/// Works out a blueprint's recipe and cost for Build Plans, with the same recipe lookup as the
/// Inventory popup's ingredients (`BlueprintRecipes`): WFCD components, the wiki's blueprint
/// tables, and part costs nested in the finished item's wiki entry.
struct Planner<'a> {
    index: &'a ItemIndex,
    recipes: BlueprintRecipes<'a>,
    /// Blueprints held, by path.
    owned: HashMap<&'a str, i64>,
}

impl<'a> Planner<'a> {
    fn new(index: &'a ItemIndex, wiki: &'a WikiData, current: &'a Flat) -> Self {
        let mut owned = HashMap::new();
        for ((section, path), &count) in current {
            if count > 0
                && (section == "Recipes"
                    || (section == "MiscItems" && index.display_name(path).ends_with(" Blueprint")))
            {
                *owned.entry(path.as_str()).or_insert(0) += count;
            }
        }
        Self { index, recipes: BlueprintRecipes::new(index, wiki, current), owned }
    }

    /// The blueprint with its recipe; `None` when no recipe is known, unless `keep` is set.
    fn blueprint(&self, path: &str, keep: bool) -> Option<Blueprint> {
        let costs = self.recipes.costs(path);
        if costs.is_none() && !keep {
            return None;
        }
        let (ingredients, credits) = match costs {
            Some((parts, credits)) => {
                let materials = parts
                    .into_iter()
                    .map(|part| Material { path: part.path, name: part.name, image: part.image, needed: part.needed, owned: part.owned })
                    .collect();
                (Some(materials), (credits > 0).then_some(credits))
            }
            None => (None, None),
        };
        Some(Blueprint {
            name: self.index.display_name(path),
            path: path.to_owned(),
            image: self.index.blueprint_overlay(path),
            owned: self.owned.get(path).copied().unwrap_or(0),
            ingredients,
            credits,
        })
    }
}

/// The saved blueprints, each with its recipe (or none, kept so it can be removed).
fn list(index: &ItemIndex, wiki: &WikiData, current: &Flat, saved: Vec<String>) -> Vec<Blueprint> {
    let planner = Planner::new(index, wiki, current);
    let mut seen = HashSet::new();
    saved
        .iter()
        .filter(|path| seen.insert(path.as_str()))
        .filter_map(|path| planner.blueprint(path, true))
        .collect()
}

/// Every blueprint with a known recipe whose name contains `query`, owned or not: items' main
/// blueprints, Warframe part blueprints, and anything else WFCD lists as a blueprint (Forma…).
/// Names starting with the query come first; one entry per name.
fn search(index: &ItemIndex, wiki: &WikiData, current: &Flat, query: &str, limit: usize) -> Vec<Blueprint> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    let planner = Planner::new(index, wiki, current);
    let mut candidates: Vec<String> = index.paths().map(str::to_string).collect();
    for item in index.masterables() {
        for part in &item.parts {
            candidates.push(part.path.clone());
            candidates.extend(foundry::blueprint_of(&part.path));
            // Crafted weapon parts (Aeolak Receiver) have a blueprint WFCD doesn't list:
            // `…/WeaponParts/DuviriRifleReceiver` → `…/WeaponParts/DuviriRifleReceiverBlueprint`.
            if part.path.contains("/WeaponParts/") && !part.path.ends_with("Blueprint") {
                candidates.push(format!("{}Blueprint", part.path));
            }
        }
    }
    candidates.sort();
    candidates.dedup();
    let mut names = HashSet::new();
    let mut found: Vec<Blueprint> = candidates
        .iter()
        .filter(|path| {
            let name = index.display_name(path);
            name.ends_with(" Blueprint") && name.to_lowercase().contains(&query)
        })
        .filter_map(|path| planner.blueprint(path, false))
        .filter(|bp| names.insert(bp.name.clone()))
        .collect();
    found.sort_by(|a, b| {
        let starts = |bp: &Blueprint| !bp.name.to_lowercase().starts_with(&query);
        starts(a).cmp(&starts(b)).then_with(|| a.name.cmp(&b.name))
    });
    found.truncate(limit);
    found
}

#[tauri::command]
pub(crate) fn search_craftables(shared: State<'_, Arc<Shared>>, query: String) -> Result<Vec<Blueprint>, String> {
    let current = {
        let guard = shared.store.lock().unwrap();
        let store = guard.as_ref().ok_or("Inventory database is unavailable")?;
        match store.latest_account().map_err(|e| e.to_string())? {
            Some(account) => store.current(&account).map_err(|e| e.to_string())?,
            None => Flat::default(),
        }
    };
    let index = shared.items.read().unwrap().clone();
    let wiki = shared.wiki.read().unwrap().clone();
    Ok(search(&index, &wiki, &current, &query, 30))
}

#[tauri::command]
pub(crate) fn get_build_plans(
    shared: State<'_, Arc<Shared>>,
    saved: Vec<String>,
    saved_account: Option<String>,
) -> Result<BuildPlans, String> {
    let (account, current) = {
        let guard = shared.store.lock().unwrap();
        let Some(store) = guard.as_ref() else {
            return Ok(BuildPlans {
                account: None,
                blueprints: Vec::new(),
                credits: None,
            });
        };
        let account = store.latest_account().map_err(|e| e.to_string())?;
        let current = account
            .as_ref()
            .map(|account| store.current(account))
            .transpose()
            .map_err(|e| e.to_string())?
            .unwrap_or_default();
        (account, current)
    };
    let index = shared.items.read().unwrap().clone();
    let wiki = shared.wiki.read().unwrap().clone();
    let blueprints = if account.is_some() {
        list(
            &index,
            &wiki,
            &current,
            if account == saved_account {
                saved
            } else {
                Vec::new()
            },
        )
    } else {
        Vec::new()
    };
    let credits = current
        .get(&(CURRENCY.to_owned(), "RegularCredits".to_owned()))
        .copied();
    Ok(BuildPlans {
        account,
        blueprints,
        credits,
    })
}

/// What the Inventory's "+" adds to Build Plans for one card.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PlanTargets {
    /// Build Plans are saved per account; `None` before the first capture.
    account: Option<String>,
    /// The blueprint "+" adds on its own: the card itself for a blueprint, else the main
    /// blueprint of the item the part builds. `None` when no blueprint is known.
    blueprint: Option<String>,
    /// The item the card belongs to ("Saryn Prime"), when it's part of one.
    set_name: Option<String>,
    /// Every blueprint of that item (main first), when it has more than one: the app asks
    /// whether to add them all. Empty otherwise.
    set: Vec<String>,
}

/// The item's own blueprint ("<Item> Blueprint") among its parts.
fn main_blueprint<'a>(index: &ItemIndex, item: &'a crate::translate::wfcd::Masterable) -> Option<&'a str> {
    let name = format!("{} Blueprint", index.display_name(&item.path));
    item.parts
        .iter()
        .find(|part| part.path != item.path && index.display_name(&part.path) == name)
        .map(|part| part.path.as_str())
}

fn plan_targets(index: &ItemIndex, path: &str) -> PlanTargets {
    let blueprint = path.ends_with("Blueprint") || index.display_name(path).ends_with(" Blueprint");
    // The item this card builds or belongs to: the item itself (Prime Sets cards), its main
    // blueprint, or one of its parts (a weapon part, a built `…Component` or that part's blueprint).
    let item = index.masterables().iter().find(|m| {
        m.path == path
            || m.parts.iter().any(|part| part.path == path || foundry::blueprint_of(&part.path).as_deref() == Some(path))
    });
    let Some(item) = item else {
        return PlanTargets {
            account: None,
            blueprint: blueprint.then(|| path.to_string()),
            set_name: None,
            set: Vec::new(),
        };
    };
    let main = main_blueprint(index, item);
    let mut set: Vec<String> = main.map(str::to_string).into_iter().collect();
    for part in &item.parts {
        if let Some(bp) = foundry::blueprint_of(&part.path).filter(|bp| index.get(bp).is_some()) {
            if !set.contains(&bp) {
                set.push(bp);
            }
        }
    }
    if set.len() < 2 {
        set.clear();
    }
    PlanTargets {
        account: None,
        blueprint: if blueprint { Some(path.to_string()) } else { main.map(str::to_string) },
        set_name: Some(index.display_name(&item.path)),
        set,
    }
}

#[tauri::command]
pub(crate) fn get_plan_targets(shared: State<'_, Arc<Shared>>, path: String) -> Result<PlanTargets, String> {
    let account = {
        let guard = shared.store.lock().unwrap();
        let store = guard.as_ref().ok_or("Inventory database is unavailable")?;
        store.latest_account().map_err(|e| e.to_string())?
    };
    let index = shared.items.read().unwrap().clone();
    Ok(PlanTargets { account, ..plan_targets(&index, &path) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plus_adds_the_main_blueprint_or_offers_the_set() {
        let index = ItemIndex::build(&[
            (
                "Warframes".into(),
                br#"[{"uniqueName":"/F/FrostPrime","name":"Frost Prime","masterable":true,"isPrime":true,
                    "components":[{"uniqueName":"/R/FrostPrimeBlueprint"},{"uniqueName":"/R/FrostPrimeChassisComponent"},
                        {"uniqueName":"/R/FrostPrimeSystemsComponent"}]}]"#
                    .to_vec(),
            ),
            (
                "Primary".into(),
                br#"[{"uniqueName":"/W/BratonPrime","name":"Braton Prime","masterable":true,"isPrime":true,
                    "components":[{"uniqueName":"/R/BratonPrimeBlueprint"},{"uniqueName":"/R/BratonPrimeBarrel"}]}]"#
                    .to_vec(),
            ),
            (
                "Components".into(),
                br#"[{"uniqueName":"/R/FrostPrimeBlueprint","name":"Frost Prime Blueprint"},
                    {"uniqueName":"/R/FrostPrimeChassisComponent","name":"Frost Prime Chassis"},
                    {"uniqueName":"/R/FrostPrimeChassisBlueprint","name":"Frost Prime Chassis Blueprint"},
                    {"uniqueName":"/R/FrostPrimeSystemsComponent","name":"Frost Prime Systems"},
                    {"uniqueName":"/R/FrostPrimeSystemsBlueprint","name":"Frost Prime Systems Blueprint"},
                    {"uniqueName":"/R/BratonPrimeBlueprint","name":"Braton Prime Blueprint"},
                    {"uniqueName":"/R/BratonPrimeBarrel","name":"Braton Prime Barrel"},
                    {"uniqueName":"/R/FormaBlueprint","name":"Forma Blueprint"}]"#
                    .to_vec(),
            ),
        ]);
        let frost_set = vec![
            "/R/FrostPrimeBlueprint".to_string(),
            "/R/FrostPrimeChassisBlueprint".to_string(),
            "/R/FrostPrimeSystemsBlueprint".to_string(),
        ];

        // A part blueprint of a set: itself, with the set offered.
        let t = plan_targets(&index, "/R/FrostPrimeChassisBlueprint");
        assert_eq!(t.blueprint.as_deref(), Some("/R/FrostPrimeChassisBlueprint"));
        assert_eq!((t.set_name.as_deref(), &t.set), (Some("Frost Prime"), &frost_set));
        // A built part: the main blueprint.
        let t = plan_targets(&index, "/R/FrostPrimeChassisComponent");
        assert_eq!(t.blueprint.as_deref(), Some("/R/FrostPrimeBlueprint"));
        // A weapon part: the main blueprint, and a one-blueprint item offers no set.
        let t = plan_targets(&index, "/R/BratonPrimeBarrel");
        assert_eq!((t.blueprint.as_deref(), t.set.is_empty()), (Some("/R/BratonPrimeBlueprint"), true));
        // A blueprint of no item: itself.
        let t = plan_targets(&index, "/R/FormaBlueprint");
        assert_eq!((t.blueprint.as_deref(), t.set_name, t.set.is_empty()), (Some("/R/FormaBlueprint"), None, true));
    }

    #[test]
    fn part_recipes_share_resource_paths_and_saved_blueprints_survive_consumption() {
        // Saved blueprints are listed whether owned or not, in the order saved.
        let index = ItemIndex::build(&[
            (
                "Components".into(),
                br#"[
                {"uniqueName":"/ChassisBlueprint","name":"Rhino Prime Chassis Blueprint"},
                {"uniqueName":"/SystemsBlueprint","name":"Rhino Prime Systems Blueprint"}]"#
                    .to_vec(),
            ),
            (
                "Resources".into(),
                br#"[{"uniqueName":"/Ferrite","name":"Ferrite"}]"#.to_vec(),
            ),
        ]);
        let wiki = WikiData::parse(
            Some(
                r#"return { Suits = {
            Chassis = { Result = "Rhino Prime Chassis", Name = "Rhino Prime Chassis Blueprint", Credits = 15000,
                Parts = {{ Name = "Ferrite", Count = 1000 }, { Name = "Unmapped item", Count = 1 }} },
            Systems = { Result = "Rhino Prime Systems", Name = "Rhino Prime Systems Blueprint", Credits = 15000,
                Parts = {{ Name = "Ferrite", Count = 500 }} }
        }}"#,
            ),
            None,
            None,
        );
        let current = Flat::from([
            (("Recipes".into(), "/ChassisBlueprint".into()), 1),
            (("MiscItems".into(), "/Ferrite".into()), 1000),
        ]);
        let blueprints = list(&index, &wiki, &current, vec!["/ChassisBlueprint".into(), "/SystemsBlueprint".into()]);
        assert_eq!(blueprints.len(), 2);
        assert_eq!(blueprints[0].owned, 1);
        let chassis = blueprints[0].ingredients.as_ref().unwrap();
        let systems = blueprints[1].ingredients.as_ref().unwrap();
        assert_eq!(blueprints[1].owned, 0);
        assert_eq!(chassis[0].path, systems[0].path);
        assert_eq!(
            chassis[0].needed + systems[0].needed - chassis[0].owned.unwrap(),
            500
        );
        assert_eq!(chassis[1].owned, None);
    }

    #[test]
    fn non_masterable_crafts_use_their_wfcd_components() {
        let index = ItemIndex::build(&[
            (
                "Pets".into(),
                br#"[{"uniqueName":"/P/MutagenA","name":"Adra Mutagen","components":[
                    {"uniqueName":"/R/MutagenABlueprint","itemCount":1},{"uniqueName":"/X/Seed","itemCount":15}]}]"#
                    .to_vec(),
            ),
            (
                "Components".into(),
                br#"[{"uniqueName":"/R/MutagenABlueprint","name":"Blueprint"}]"#.to_vec(),
            ),
            (
                "Resources".into(),
                br#"[{"uniqueName":"/X/Seed","name":"Gorgaricus Spore"}]"#.to_vec(),
            ),
        ]);
        let current = Flat::from([(("MiscItems".into(), "/X/Seed".into()), 4)]);
        let blueprints = list(&index, &WikiData::default(), &current, vec!["/R/MutagenABlueprint".into()]);
        assert_eq!(blueprints[0].name, "Adra Mutagen Blueprint");
        let materials = blueprints[0].ingredients.as_ref().expect("recipe from WFCD components");
        assert_eq!(
            materials,
            &vec![Material { path: Some("/X/Seed".into()), name: "Gorgaricus Spore".into(), image: None, needed: 15, owned: Some(4) }]
        );
        assert_eq!(search(&index, &WikiData::default(), &current, "adra", 30).len(), 1);
    }

    #[test]
    fn weapon_part_blueprints_use_the_cost_nested_in_the_weapons_wiki_entry() {
        let index = ItemIndex::build(&[
            (
                "Primary".into(),
                br#"[{"uniqueName":"/W/Aeolak","name":"Aeolak","masterable":true,"components":[
                    {"uniqueName":"/Lotus/Types/Recipes/Weapons/AeolakBlueprint"},
                    {"uniqueName":"/Lotus/Types/Recipes/Weapons/WeaponParts/AeolakReceiver"}]}]"#
                    .to_vec(),
            ),
            (
                "Components".into(),
                br#"[{"uniqueName":"/Lotus/Types/Recipes/Weapons/AeolakBlueprint","name":"Blueprint"},
                    {"uniqueName":"/Lotus/Types/Recipes/Weapons/WeaponParts/AeolakReceiver","name":"Receiver"}]"#
                    .to_vec(),
            ),
            ("Resources".into(), br#"[{"uniqueName":"/X/Cryotic","name":"Cryotic"}]"#.to_vec()),
        ]);
        let wiki = WikiData::parse(
            Some(
                r#"return { Blueprints = { Aeolak = { Name = "Aeolak Blueprint", Result = "Aeolak", Credits = 15000, Parts = {
                    { Name = "Receiver", Type = "Item", Count = 1,
                      Cost = { Credits = 15000, Parts = {{ Name = "Cryotic", Count = 1800, Type = "Resource" }} } } } } } }"#,
            ),
            None,
            None,
        );
        let found = search(&index, &wiki, &Flat::default(), "receiver", 30);
        assert_eq!(found.len(), 1, "the unlisted part blueprint is searchable");
        assert_eq!(found[0].path, "/Lotus/Types/Recipes/Weapons/WeaponParts/AeolakReceiverBlueprint");
        assert_eq!(found[0].credits, Some(15000));
        let materials = found[0].ingredients.as_ref().unwrap();
        assert_eq!((materials[0].name.as_str(), materials[0].needed), ("Cryotic", 1800));
    }

    #[test]
    fn whole_item_requires_the_built_part_and_does_not_recount_its_own_blueprint() {
        let index = ItemIndex::build(&[
            (
                "Warframes".into(),
                br#"[{"uniqueName":"/Rhino","name":"Rhino","masterable":true,"buildPrice":25000,"components":[
                {"uniqueName":"/Lotus/Types/Recipes/WarframeRecipes/RhinoBlueprint"},{"uniqueName":"/Lotus/Types/Recipes/WarframeRecipes/RhinoChassisComponent"}]}]"#
                    .to_vec(),
            ),
            (
                "Components".into(),
                br#"[
                {"uniqueName":"/Lotus/Types/Recipes/WarframeRecipes/RhinoBlueprint","name":"Blueprint"},
                {"uniqueName":"/Lotus/Types/Recipes/WarframeRecipes/RhinoChassisComponent","name":"Rhino Chassis"}]"#
                    .to_vec(),
            ),
        ]);
        let current = Flat::from([
            (
                (
                    "Recipes".into(),
                    "/Lotus/Types/Recipes/WarframeRecipes/RhinoBlueprint".into(),
                ),
                1,
            ),
            (
                (
                    "Recipes".into(),
                    "/Lotus/Types/Recipes/WarframeRecipes/RhinoChassisBlueprint".into(),
                ),
                1,
            ),
        ]);
        // Search finds the main blueprint (it has a recipe); the Chassis blueprint has none here.
        let blueprints = search(&index, &WikiData::default(), &current, "rhino", 30);
        assert_eq!(blueprints.len(), 1);
        assert!(search(&index, &WikiData::default(), &current, " ", 30).is_empty());
        assert_eq!(blueprints[0].name, "Rhino Blueprint");
        assert_eq!(blueprints[0].credits, Some(25000));
        let materials = blueprints[0].ingredients.as_ref().unwrap();
        assert_eq!(materials.len(), 1);
        assert_eq!(
            materials[0].path.as_deref(),
            Some("/Lotus/Types/Recipes/WarframeRecipes/RhinoChassisComponent")
        );
        assert_eq!(materials[0].owned, Some(0));
    }
}
