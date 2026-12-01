//! Daily allowances from inventory captures, separate from standing and Focus balances.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

const BUCKETS: [(&str, &str); 12] = [
    ("DailyFocus", "Focus"),
    ("DailyAffiliation", "Pledged Syndicates"),
    ("DailyAffiliationEntrati", "Entrati"),
    ("DailyAffiliationNecraloid", "Necraloid"),
    ("DailyAffiliationCavia", "Cavia"),
    ("DailyAffiliationCetus", "Ostron"),
    ("DailyAffiliationQuills", "The Quills"),
    ("DailyAffiliationSolaris", "Solaris United"),
    ("DailyAffiliationVox", "Vox Solaris"),
    ("DailyAffiliationZariman", "The Holdfasts"),
    ("DailyAffiliationHex", "The Hex"),
    ("DailyAffiliationLibrary", "Cephalon Simaris"),
];

pub type Allowances = BTreeMap<String, u32>;

pub fn parse(doc: &Value) -> Allowances {
    BUCKETS
        .iter()
        .filter_map(|(key, _)| {
            let remaining = u32::try_from(doc.get(key)?.as_u64()?).ok()?;
            Some((key.to_string(), remaining))
        })
        .collect()
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyLimits {
    captured_at: i64,
    rows: Vec<DailyLimit>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DailyLimit {
    label: &'static str,
    remaining: u32,
    maximum: Option<u32>,
}

pub fn view(captured_at: i64, allowances: &Allowances, mastery_rank: Option<i64>) -> DailyLimits {
    let rank = mastery_rank.and_then(|rank| u32::try_from(rank).ok());
    let rows = BUCKETS
        .iter()
        .filter_map(|(key, label)| {
            let remaining = *allowances.get(*key)?;
            let (base, per_rank): (u32, u32) = if *key == "DailyFocus" { (250_000, 5_000) } else { (16_000, 500) };
            let maximum = rank
                .and_then(|rank| rank.checked_mul(per_rank)?.checked_add(base))
                .filter(|maximum| remaining <= *maximum);
            Some(DailyLimit { label, remaining, maximum })
        })
        .collect();
    DailyLimits { captured_at, rows }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn remaining_is_separate_from_balances_and_missing_fields() {
        let allowances = parse(&json!({
            "DailyFocus": 120_000,
            "DailyAffiliation": 7_500,
            "DailyAffiliationEntrati": 8_000,
            "DailyAffiliationNecraloid": 0,
            "DailyAffiliationCavia": -1,
            "DailyAffiliationHex": "8000",
            "FocusXP": {"AP_POWER": 600_000},
            "Affiliations": [{"Tag": "Entrati", "Standing": 99_000}]
        }));
        let result = view(1_796_000_000_000, &allowances, Some(10));
        let rows: Vec<_> = result.rows.iter().map(|row| (row.label, row.remaining, row.maximum)).collect();
        assert_eq!(
            rows,
            [
                ("Focus", 120_000, Some(300_000)),
                ("Pledged Syndicates", 7_500, Some(21_000)),
                ("Entrati", 8_000, Some(21_000)),
                ("Necraloid", 0, Some(21_000)),
            ]
        );
    }

    #[test]
    fn maximum_is_optional_and_respects_legendary_rank() {
        let allowances = parse(&json!({"DailyFocus": 405_000, "DailyAffiliationCavia": 32_000}));
        assert!(view(0, &allowances, None).rows.iter().all(|row| row.maximum.is_none()));
        assert!(view(0, &allowances, Some(10)).rows.iter().all(|row| row.maximum.is_none()));
        assert_eq!(view(0, &allowances, Some(32)).rows[0].maximum, Some(410_000));
    }
}
