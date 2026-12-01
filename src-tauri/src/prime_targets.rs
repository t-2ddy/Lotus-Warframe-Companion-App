use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use serde::Serialize;
use tauri::State;

use crate::foundry;
use crate::pipeline::Shared;
use crate::translate::wfcd::{split_relic_name, REFINEMENTS};
use crate::translate::{Flat, ItemIndex};

const PRIME_ERAS: [&str; 4] = ["Lith", "Meso", "Neo", "Axi"];

#[derive(Serialize)]
pub(crate) struct PrimeTargets {
    account: Option<String>,
    targets: Vec<Target>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Target {
    path: String,
    name: String,
    set_name: String,
    image: Option<String>,
    overlay: Option<String>,
    missing: i64,
    relics: Vec<Relic>,
}

#[derive(Serialize)]
struct Relic {
    name: String,
    refinement: &'static str,
    era: &'static str,
    image: Option<String>,
    owned: i64,
    chance: Option<f64>,
}

fn build(index: &ItemIndex, current: &Flat) -> Vec<Target> {
    let mut stock: HashMap<&str, [i64; 4]> = HashMap::new();
    let mut images = HashMap::new();
    for ((section, path), &count) in current {
        if section != "MiscItems" || count <= 0 {
            continue;
        }
        let Some(info) = index.get(path).filter(|i| i.file == "Relics") else {
            continue;
        };
        let (name, refinement) = split_relic_name(&info.name);
        let Some(slot) = REFINEMENTS.iter().position(|tier| *tier == refinement) else {
            continue;
        };
        stock.entry(name).or_default()[slot] += count;
        if let Some(image) = &info.image {
            images.entry((name, slot)).or_insert(image);
        }
    }

    let mut reward_paths = HashSet::new();
    let mut owned_relics: HashMap<&str, Vec<Relic>> = HashMap::new();
    for (name, rewards) in index.relics() {
        let Some(era) = PRIME_ERAS
            .iter()
            .copied()
            .find(|era| name.starts_with(era) && name.as_bytes().get(era.len()) == Some(&b' '))
        else {
            continue;
        };
        for reward in rewards.iter().filter(|reward| !reward.path.is_empty()) {
            reward_paths.insert(reward.path.as_str());
            let Some(counts) = stock.get(name) else {
                continue;
            };
            for (slot, (&count, &refinement)) in counts.iter().zip(&REFINEMENTS).enumerate() {
                if count <= 0 {
                    continue;
                }
                let chance = index
                    .relic_chance(name, slot, &reward.name)
                    .or_else(|| index.relic_chance(name, slot, &index.display_name(&reward.path)));
                owned_relics.entry(&reward.path).or_default().push(Relic {
                    name: name.to_owned(),
                    refinement,
                    era,
                    image: images.get(&(name, slot)).map(|image| (*image).clone()),
                    owned: count,
                    chance,
                });
            }
        }
    }

    let mut targets = Vec::new();
    for set in foundry::build(index, current, &HashSet::new())
        .into_iter()
        .filter(|item| item.is_prime)
    {
        for part in set.parts {
            let path = if reward_paths.contains(part.path.as_str()) {
                part.path
            } else if let Some(blueprint) = foundry::blueprint_of(&part.path)
                .filter(|path| reward_paths.contains(path.as_str()))
            {
                blueprint
            } else {
                continue;
            };
            let mut relics = owned_relics.remove(path.as_str()).unwrap_or_default();
            relics.sort_by(|a, b| {
                b.chance
                    .unwrap_or(-1.0)
                    .total_cmp(&a.chance.unwrap_or(-1.0))
                    .then(b.owned.cmp(&a.owned))
                    .then(a.name.cmp(&b.name))
                    .then(a.refinement.cmp(b.refinement))
            });
            targets.push(Target {
                name: index.display_name(&path),
                set_name: set.name.clone(),
                image: part.image,
                overlay: part.overlay,
                missing: (i64::from(part.needed) - part.owned).max(0),
                path,
                relics,
            });
        }
    }
    targets.sort_by(|a, b| a.name.cmp(&b.name).then(a.path.cmp(&b.path)));
    targets.dedup_by(|a, b| a.path == b.path);
    targets
}

#[tauri::command]
pub(crate) fn get_prime_targets(shared: State<'_, Arc<Shared>>) -> Result<PrimeTargets, String> {
    let index = shared.items.read().unwrap().clone();
    let (account, current) = {
        let guard = shared.store.lock().unwrap();
        let Some(store) = guard.as_ref() else {
            return Ok(PrimeTargets {
                account: None,
                targets: Vec::new(),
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
    let targets = if account.is_some() {
        build(&index, &current)
    } else {
        Vec::new()
    };
    Ok(PrimeTargets { account, targets })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translate::wfcd::DROPS;

    #[test]
    fn ranks_owned_refinements_by_the_target_chance_and_counts_built_parts() {
        let index = ItemIndex::build(&[
            ("Warframes".into(), br#"[{"uniqueName":"/Frame","name":"Example Prime","masterable":true,"type":"Warframe","isPrime":true,
                "components":[{"uniqueName":"/Recipes/SuitBlueprint"},{"uniqueName":"/Recipes/ChassisComponent"}]}]"#.to_vec()),
            ("Components".into(), br#"[{"uniqueName":"/Recipes/SuitBlueprint","name":"Blueprint"},
                {"uniqueName":"/Recipes/ChassisComponent","name":"Chassis"},{"uniqueName":"/Recipes/ChassisBlueprint","name":"Example Prime Chassis Blueprint"}]"#.to_vec()),
            ("Relics".into(), br#"[{"uniqueName":"/TestIntact","name":"Lith TEST Intact"},
                {"uniqueName":"/TestRad","name":"Lith TEST Radiant"}]"#.to_vec()),
            (DROPS.into(), br#"{"relics":[
                {"tier":"Lith","relicName":"TEST","state":"Intact","rewards":[
                    {"itemName":"Example Prime Blueprint","chance":25.33},{"itemName":"Example Prime Chassis Blueprint","chance":2}]},
                {"tier":"Lith","relicName":"TEST","state":"Radiant","rewards":[
                    {"itemName":"Example Prime Blueprint","chance":16.67},{"itemName":"Example Prime Chassis Blueprint","chance":10}]}
                ]}"#.to_vec()),
        ]);
        let current = Flat::from([
            (("MiscItems".into(), "/TestIntact".into()), 2),
            (("MiscItems".into(), "/TestRad".into()), 1),
            (("MiscItems".into(), "/Recipes/ChassisComponent".into()), 1),
        ]);
        let targets = build(&index, &current);
        assert_eq!(targets.len(), 2);
        let relics = &targets[0].relics;
        assert_eq!(
            (relics[0].refinement, relics[0].chance, relics[0].owned),
            ("Intact", Some(25.33), 2)
        );
        assert_eq!(relics[1].chance, Some(16.67));
        assert_eq!(targets[1].missing, 0);
        assert_eq!(targets[1].relics[0].refinement, "Radiant");
    }
}
