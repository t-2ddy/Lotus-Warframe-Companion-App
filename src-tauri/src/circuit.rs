//! The current Circuit rotation with collection context from the latest local capture.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::State;

use crate::foundry;
use crate::pipeline::Shared;
use crate::translate::wfcd::variant_base;
use crate::translate::{Flat, ItemIndex, Tab};
use crate::worldstate::{self, RawDate};

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub(crate) struct RawRotation {
    activation: RawDate,
    expiry: RawDate,
    category_choices: Vec<RawChoices>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct RawChoices {
    category: String,
    choices: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Circuit {
    account: Option<String>,
    activation_ms: i64,
    expiry_ms: i64,
    normal: Vec<Choice>,
    steel: Vec<Choice>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Choice {
    id: String,
    name: String,
    image: Option<String>,
    frame: Option<FrameStatus>,
    variants: Option<Vec<Variant>>,
}

#[derive(Serialize)]
struct FrameStatus {
    owned: bool,
    mastered: bool,
    subsumed: bool,
}

#[derive(Serialize)]
struct Variant {
    name: String,
    installed: bool,
}

fn key(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .flat_map(char::to_lowercase)
        .collect()
}

fn active(rotations: &[RawRotation], now: i64) -> Option<&RawRotation> {
    rotations
        .iter()
        .filter(|rotation| rotation.activation.ms() <= now && now < rotation.expiry.ms())
        .max_by_key(|rotation| rotation.activation.ms())
}

fn build(
    rotation: &RawRotation,
    index: &ItemIndex,
    current: &Flat,
    account: Option<String>,
) -> Circuit {
    let gear = foundry::build(index, current, &Default::default());
    let choices = |category: &str| -> Vec<String> {
        let mut seen = std::collections::HashSet::new();
        rotation
            .category_choices
            .iter()
            .filter(|c| c.category == category)
            .flat_map(|c| &c.choices)
            .filter(|name| !name.is_empty() && seen.insert(key(name)))
            .cloned()
            .collect()
    };
    let normal = choices("EXC_NORMAL")
        .into_iter()
        .map(|id| {
            let normalized = key(&id);
            let match_name = index.frame_name_for_code(&id).unwrap_or(&id);
            let item = gear
                .iter()
                .filter(|item| item.tab == Tab::Warframe && !item.is_prime)
                .find(|item| key(&item.name) == normalized)
                .or_else(|| {
                    gear.iter().find(|item| {
                        item.tab == Tab::Warframe && !item.is_prime && item.name == match_name
                    })
                });
            Choice {
                name: item.map_or_else(|| id.clone(), |item| item.name.clone()),
                image: item.and_then(|item| item.image.clone()),
                frame: item.filter(|_| account.is_some()).map(|item| FrameStatus {
                    owned: item.owned > 0,
                    mastered: item.mastered,
                    subsumed: item.subsumed,
                }),
                variants: None,
                id,
            }
        })
        .collect();
    let steel = choices("EXC_HARD")
        .into_iter()
        .map(|id| {
            let normalized = key(&id);
            let compatible: Vec<_> = gear
                .iter()
                .filter(|item| {
                    matches!(item.tab, Tab::Primary | Tab::Secondary | Tab::Melee)
                        && key(&variant_base(&item.name)) == normalized
                })
                .collect();
            let base = compatible.iter().find(|item| key(&item.name) == normalized);
            let adapter_name = format!(
                "{} Incarnon Genesis",
                base.map_or(id.as_str(), |item| item.name.as_str())
            );
            let adapter = index
                .path_by_name(&adapter_name)
                .and_then(|path| index.get(path));
            Choice {
                name: base.map_or_else(|| id.clone(), |item| item.name.clone()),
                image: adapter
                    .and_then(|item| item.image.clone())
                    .or_else(|| base.and_then(|item| item.image.clone())),
                variants: (account.is_some() && !compatible.is_empty()).then(|| {
                    compatible
                        .into_iter()
                        .filter(|item| item.owned > 0)
                        .map(|item| Variant {
                            name: item.name.clone(),
                            installed: item.incarnon,
                        })
                        .collect()
                }),
                frame: None,
                id,
            }
        })
        .collect();
    Circuit {
        account,
        activation_ms: rotation.activation.ms(),
        expiry_ms: rotation.expiry.ms(),
        normal,
        steel,
    }
}

#[tauri::command]
pub(crate) async fn get_circuit(shared: State<'_, Arc<Shared>>) -> Result<Option<Circuit>, String> {
    let world = tauri::async_runtime::spawn_blocking(worldstate::current)
        .await
        .map_err(|e| e.to_string())??;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis() as i64;
    let Some(rotation) = active(&world.circuit, now) else {
        return Ok(None);
    };
    let index = shared.items.read().unwrap().clone();
    let (account, current) = {
        let guard = shared.store.lock().unwrap();
        let Some(store) = guard.as_ref() else {
            return Ok(Some(build(rotation, &index, &Flat::new(), None)));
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
    Ok(Some(build(rotation, &index, &current, account)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translate::{INCARNON, SUBSUMED};

    #[test]
    fn current_rotation_joins_exact_frame_and_compatible_variants() {
        let rotation: RawRotation = serde_json::from_str(
            r#"{
            "Activation":{"$date":{"$numberLong":"1000"}},"Expiry":{"$date":{"$numberLong":"5000"}},
            "CategoryChoices":[{"Category":"EXC_NORMAL","Choices":["Excalibur","Trinity"]},
             {"Category":"EXC_HARD","Choices":["Braton","DualToxocyst"]}]}"#,
        )
        .unwrap();
        let rotations = [rotation];
        assert!(active(&rotations, 999).is_none());
        assert!(active(&rotations, 5000).is_none());
        let index = ItemIndex::build(&[
            ("Warframes".into(), br#"[{"uniqueName":"/Excalibur","name":"Excalibur","masterable":true},{"uniqueName":"/Umbra","name":"Excalibur Umbra","masterable":true}]"#.to_vec()),
            ("Primary".into(), br#"[{"uniqueName":"/Braton","name":"Braton","masterable":true},{"uniqueName":"/BratonPrime","name":"Braton Prime","masterable":true}]"#.to_vec()),
            ("Secondary".into(), br#"[{"uniqueName":"/DT","name":"Dual Toxocyst","masterable":true}]"#.to_vec()),
        ]);
        let current = Flat::from([
            (("Suits".into(), "/Umbra".into()), 1),
            ((SUBSUMED.into(), "/Excalibur".into()), 1),
            (("LongGuns".into(), "/BratonPrime".into()), 1),
            ((INCARNON.into(), "/BratonPrime".into()), 1),
        ]);
        let rotation = active(&rotations, 1000).unwrap();
        let view = build(rotation, &index, &current, Some("example".into()));
        assert!(view.normal[0].frame.as_ref().unwrap().subsumed);
        assert!(!view.normal[0].frame.as_ref().unwrap().owned);
        assert!(view.normal[1].frame.is_none());
        let variant = &view.steel[0].variants.as_ref().unwrap()[0];
        assert_eq!(variant.name, "Braton Prime");
        assert!(variant.installed);
        assert_eq!(view.steel[1].name, "Dual Toxocyst");
        let uncaptured = build(rotation, &index, &Flat::new(), None);
        assert!(uncaptured.normal[0].frame.is_none());
        assert!(uncaptured.steel[0].variants.is_none());
    }
}
