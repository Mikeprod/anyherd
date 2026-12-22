//! Recovery of copies that a crashed run started and did not log (DESIGN.md
//! section 7, "Move log"). For each such copy, the next run looks for the object
//! the crashed create may have made: one match is adopted and logged; no match
//! means the create never happened, so the copy is made again; two or more stop
//! the run, for the user to decide.

use super::{source_for, Backend, Copyable, ExecError, Journal, ObjectId, Plan, Record};

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use anyherd_core::PropertyValue;

use crate::log::{self, UnfinishedCopy};

/// How long before an intent its object may have been created, in seconds. The
/// clocks of this machine and the API may differ, so the window starts earlier.
const MARGIN_SECS: u64 = 300;

/// The time now, in seconds since 1970 (UTC). Zero when the clock is before 1970,
/// which recovery reads as an intent with no time.
pub(super) fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// Adopts, or leaves for a new copy, each copy the log started and did not record.
/// An adopted object is logged as `adopted` and set in `copies`. Returns how many
/// were adopted. Runs before any write of this run.
pub(super) async fn recover<B, J>(
    backend: &B,
    journal: &mut J,
    plan: &Plan,
    sources: &[Copyable],
    records: &[Record],
    copies: &mut BTreeMap<ObjectId, ObjectId>,
) -> Result<usize, ExecError>
where
    B: Backend,
    J: Journal,
{
    let mut adopted = 0;
    for pending in log::unfinished_copies(records) {
        if pending.at == 0 {
            return Err(ExecError::Unfinished(vec![pending.old]));
        }
        let old = ObjectId::new(pending.old.clone());
        let source = source_for(sources, &old)?;
        let found = unlogged_matches(backend, plan, source, &pending, copies).await?;
        match found.as_slice() {
            [] => {}
            [only] => {
                journal.append(&Record::Adopted {
                    old: pending.old.clone(),
                    new: only.to_string(),
                })?;
                copies.insert(old, only.clone());
                adopted += 1;
            }
            many => {
                return Err(ExecError::AmbiguousRecovery {
                    old: pending.old,
                    candidates: many.iter().map(ToString::to_string).collect(),
                });
            }
        }
    }
    Ok(adopted)
}

/// The objects in the target that the crashed create may have made: the source's
/// name and type, made by the API at or after the window start, and not already
/// named by a copy in the log.
async fn unlogged_matches<B: Backend>(
    backend: &B,
    plan: &Plan,
    source: &Copyable,
    pending: &UnfinishedCopy,
    copies: &BTreeMap<ObjectId, ObjectId>,
) -> Result<Vec<ObjectId>, ExecError> {
    let since = stamp(pending.at.saturating_sub(MARGIN_SECS));
    let mut found = Vec::new();
    for summary in backend
        .objects(&plan.target, Some(&pending.type_key))
        .await?
    {
        if summary.name != source.name || copies.values().any(|copy| copy == &summary.id) {
            continue;
        }
        let values = backend.object_properties(&plan.target, &summary.id).await?;
        if made_by_api_since(&values, &since) {
            found.push(summary.id);
        }
    }
    Ok(found)
}

/// Whether the object's `origin` is `api` and its `created_date` is at or after
/// `since`. Both are text in the form `stamp` writes, so they compare as strings.
fn made_by_api_since(values: &BTreeMap<String, PropertyValue>, since: &str) -> bool {
    let api = matches!(values.get("origin"), Some(PropertyValue::Text(origin)) if origin == "api");
    let recent = matches!(
        values.get("created_date"),
        Some(PropertyValue::Text(created)) if created.as_str() >= since
    );
    api && recent
}

/// The UTC time as `YYYY-MM-DDTHH:MM:SSZ`, the form the API uses for `created_date`.
/// Text in that form sorts in time order.
pub(super) fn stamp(secs: u64) -> String {
    let (year, month, day) = civil_from_days((secs / 86_400) as i64);
    let rest = secs % 86_400;
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3_600,
        rest % 3_600 / 60,
        rest % 60
    )
}

/// The calendar date of a day count since 1970-01-01, in the proleptic Gregorian
/// calendar (Howard Hinnant's `civil_from_days`).
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stamp_writes_utc_in_the_api_form() {
        assert_eq!(stamp(0), "1970-01-01T00:00:00Z");
        assert_eq!(stamp(1_800_000_000), "2027-01-15T08:00:00Z");
        assert_eq!(stamp(951_782_460), "2000-02-29T00:01:00Z");
    }
}
