use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use serde::Serialize;
use tauri::State;

use crate::acquisition::WikiData;
use crate::foundry::{self, PART_SECTIONS};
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
struct Blueprint {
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

fn material(
    index: &ItemIndex,
    stock: &HashMap<String, i64>,
    path: Option<&str>,
    name: String,
    needed: i64,
) -> Material {
    Material {
        path: path.map(str::to_owned),
        image: path
            .and_then(|p| index.get(p))
            .and_then(|item| item.image.clone()),
        owned: path.map(|p| stock.get(p).copied().unwrap_or(0)),
        name,
        needed,
    }
}

fn list(index: &ItemIndex, wiki: &WikiData, current: &Flat, saved: Vec<String>) -> Vec<Blueprint> {
    let stock = foundry::totals(current, &PART_SECTIONS);
    let mut owned = HashMap::new();
    for ((section, path), &count) in current {
        if count > 0
            && (section == "Recipes"
                || (section == "MiscItems" && index.display_name(path).ends_with(" Blueprint")))
        {
            *owned.entry(path.as_str()).or_insert(0) += count;
        }
    }
    let products: HashMap<_, _> = index
        .masterables()
        .iter()
        .filter_map(|item| {
            let name = format!("{} Blueprint", index.display_name(&item.path));
            let blueprint = item
                .parts
                .iter()
                .find(|part| part.path != item.path && index.display_name(&part.path) == name)?;
            Some((blueprint.path.as_str(), item))
        })
        .collect();
    let saved: HashSet<&str> = saved.iter().map(String::as_str).collect();
    let paths: HashSet<_> = owned.keys().copied().chain(saved.iter().copied()).collect();
    let mut result: Vec<_> = paths
        .into_iter()
        .filter_map(|path| {
            let name = index.display_name(path);
            let product_name = name.strip_suffix(" Blueprint");
            let entry = product_name
                .and_then(|name| wiki.blueprint_entry(name))
                .filter(|entry| entry.s("Name") == Some(name.as_str()));
            let product = products.get(path);
            let (ingredients, credits) = if let Some(product) =
                product.filter(|p| p.parts.iter().any(|part| part.path != path))
            {
                let materials = product
                    .parts
                    .iter()
                    .filter(|part| part.path != path)
                    .map(|part| {
                        material(
                            index,
                            &stock,
                            Some(&part.path),
                            index.display_name(&part.path),
                            part.count.into(),
                        )
                    })
                    .collect();
                let credits = index
                    .build_of(&product.path)
                    .map(|build| build.credits)
                    .filter(|count| *count > 0);
                (
                    Some(materials),
                    credits.or_else(|| entry.and_then(|entry| entry.n("Credits"))),
                )
            } else if let Some(entry) = entry {
                let materials: Option<Vec<_>> = entry
                    .get("Parts")
                    .map(|parts| {
                        parts
                            .list()
                            .iter()
                            .map(|part| {
                                let name = part.s("Name")?;
                                let path = index.path_by_name(name);
                                Some(material(
                                    index,
                                    &stock,
                                    path,
                                    name.to_string(),
                                    part.n("Count").unwrap_or(1).max(1),
                                ))
                            })
                            .collect()
                    })
                    .flatten();
                (
                    materials.filter(|parts| !parts.is_empty()),
                    entry.n("Credits"),
                )
            } else {
                (None, None)
            };
            if ingredients.is_none() && !saved.contains(path) {
                return None;
            }
            Some(Blueprint {
                name,
                path: path.to_owned(),
                image: index.blueprint_overlay(path),
                owned: owned.get(path).copied().unwrap_or(0),
                ingredients,
                credits,
            })
        })
        .collect();
    result.sort_by(|a, b| a.name.cmp(&b.name).then(a.path.cmp(&b.path)));
    result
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_recipes_share_resource_paths_and_saved_blueprints_survive_consumption() {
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
        let blueprints = list(&index, &wiki, &current, vec!["/SystemsBlueprint".into()]);
        assert_eq!(blueprints.len(), 2);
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
        let blueprints = list(&index, &WikiData::default(), &current, vec![]);
        assert_eq!(blueprints.len(), 1);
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
