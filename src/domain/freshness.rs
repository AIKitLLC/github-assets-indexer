use chrono::{DateTime, Utc};

use crate::domain::resource::Freshness;

pub const FRESHNESS_TTL_MINUTES: i64 = 15;
/// Agent-triggered refresh threshold; freshness can be stale before auto-sync is due.
pub const AUTO_SYNC_AFTER_MINUTES: i64 = 24 * 60;

pub fn index_age_minutes(last_indexed_at: Option<&str>) -> Option<i64> {
    let parsed = parse_rfc3339(last_indexed_at?)?;
    let age = Utc::now().signed_duration_since(parsed);
    Some(age.num_minutes())
}

pub fn refresh_recommended(freshness: Freshness) -> bool {
    matches!(freshness, Freshness::NeverSynced | Freshness::Stale)
}

pub fn collection_freshness(last_success_at: Option<&str>) -> Freshness {
    let Some(ts) = last_success_at else {
        return Freshness::NeverSynced;
    };
    let Some(parsed) = parse_rfc3339(ts) else {
        return Freshness::Stale;
    };
    let age = Utc::now().signed_duration_since(parsed);
    if age.num_minutes() <= FRESHNESS_TTL_MINUTES {
        Freshness::Fresh
    } else {
        Freshness::Stale
    }
}

fn parse_rfc3339(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|dt| dt.with_timezone(&Utc))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_after_ttl() {
        let old = (Utc::now() - chrono::Duration::minutes(20)).to_rfc3339();
        assert_eq!(collection_freshness(Some(&old)), Freshness::Stale);
    }

    #[test]
    fn refresh_when_stale_or_never() {
        assert!(refresh_recommended(Freshness::Stale));
        assert!(refresh_recommended(Freshness::NeverSynced));
        assert!(!refresh_recommended(Freshness::Fresh));
    }

    #[test]
    fn freshness_for_none_is_never_synced() {
        assert_eq!(collection_freshness(None), Freshness::NeverSynced);
    }

    #[test]
    fn recent_sync_is_fresh() {
        let recent = (Utc::now() - chrono::Duration::minutes(5)).to_rfc3339();
        assert_eq!(collection_freshness(Some(&recent)), Freshness::Fresh);
    }

    #[test]
    fn unparsable_last_success_is_stale() {
        assert_eq!(collection_freshness(Some("not-a-date")), Freshness::Stale);
    }

    #[test]
    fn index_age_is_none_without_a_usable_timestamp() {
        assert_eq!(index_age_minutes(None), None);
        assert_eq!(index_age_minutes(Some("not-a-date")), None);
    }

    #[test]
    fn index_age_counts_minutes_since_indexing() {
        let ninety = (Utc::now() - chrono::Duration::minutes(90)).to_rfc3339();
        let age = index_age_minutes(Some(&ninety)).expect("age should be computed");
        assert!((89..=91).contains(&age), "unexpected age: {age}");
    }

    #[test]
    fn auto_sync_threshold_is_a_full_day_and_larger_than_the_ttl() {
        assert_eq!(AUTO_SYNC_AFTER_MINUTES, 24 * 60);
        const { assert!(AUTO_SYNC_AFTER_MINUTES > FRESHNESS_TTL_MINUTES) };
    }
}
