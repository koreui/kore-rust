//! Cuanto más antigua es una copia, menos se conservan: todas las de una semana, después una por
//! día, por semana, por mes y por año.

use std::collections::BTreeSet;

use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, ToSpan};

use super::store::StoredBackup;

const ALL_FOR_DAYS: i32 = 7;
const DAILY_FOR_DAYS: i32 = 16;
const WEEKLY_FOR_WEEKS: i32 = 8;
const MONTHLY_FOR_MONTHS: i32 = 4;
const YEARLY_FOR_YEARS: i32 = 2;

/// Las que sobran. `backups` va de la más reciente a la más antigua, y la más reciente no se borra
/// nunca, tenga la edad o el tamaño que tenga.
pub fn expired(backups: &[StoredBackup], now: Timestamp, max_bytes: u64) -> laravel::Result<Vec<StoredBackup>> {
    let daily = now.to_zoned_datetime(TimeZone::UTC).checked_sub(ALL_FOR_DAYS.days())?;
    let weekly = daily.checked_sub(DAILY_FOR_DAYS.days())?;
    let monthly = weekly.checked_sub(WEEKLY_FOR_WEEKS.weeks())?;
    let yearly = monthly.checked_sub(MONTHLY_FOR_MONTHS.months())?;
    let end = yearly.checked_sub(YEARLY_FOR_YEARS.years())?;

    let mut kept_periods = BTreeSet::new();
    let mut kept_bytes = 0;
    let mut expired = Vec::new();

    for (index, backup) in backups.iter().enumerate() {
        let made_at = backup.made_at.to_zoned_datetime(TimeZone::UTC);

        let period = if made_at > daily {
            None
        } else if made_at > weekly {
            Some(made_at.strftime("%Y-%m-%d").to_string())
        } else if made_at > monthly {
            Some(made_at.strftime("%G-W%V").to_string())
        } else if made_at > yearly {
            Some(made_at.strftime("%Y-%m").to_string())
        } else {
            Some(made_at.strftime("%Y").to_string())
        };

        let repeated = period.is_some_and(|period| !kept_periods.insert(period));
        let fits = kept_bytes + backup.size <= max_bytes;

        if index > 0 && (made_at <= end || repeated || !fits) {
            expired.push(backup.clone());
        } else {
            kept_bytes += backup.size;
        }
    }

    Ok(expired)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: Timestamp = Timestamp::constant(1_800_000_000, 0);

    fn daily_backups(days: i64) -> Vec<StoredBackup> {
        (0..days)
            .map(|day| StoredBackup {
                path: day.to_string(),
                made_at: NOW - (day * 24).hours(),
                size: 10,
            })
            .collect()
    }

    fn kept(backups: &[StoredBackup], max_bytes: u64) -> laravel::Result<Vec<i64>> {
        let expired = expired(backups, NOW, max_bytes)?;

        Ok(backups
            .iter()
            .filter(|backup| !expired.contains(backup))
            .filter_map(|backup| backup.path.parse().ok())
            .collect())
    }

    #[test]
    fn older_backups_are_thinned_out() -> laravel::Result<()> {
        let kept = kept(&daily_backups(1500), u64::MAX)?;
        let between = |from: i64, to: i64| kept.iter().filter(|day| (from..to).contains(*day)).count();

        assert_eq!(between(0, 23), 23);
        assert!((8..=9).contains(&between(23, 79)), "{}", between(23, 79));
        assert!((4..=5).contains(&between(79, 201)), "{}", between(79, 201));
        assert!((2..=3).contains(&between(201, 932)), "{}", between(201, 932));
        assert_eq!(between(932, 1500), 0);

        Ok(())
    }

    #[test]
    fn the_oldest_go_first_when_they_do_not_fit() -> laravel::Result<()> {
        assert_eq!(kept(&daily_backups(5), 30)?, [0, 1, 2]);

        Ok(())
    }

    #[test]
    fn the_newest_always_stays() -> laravel::Result<()> {
        let ancient = [StoredBackup {
            path: "0".into(),
            made_at: Timestamp::constant(1_000_000_000, 0),
            size: 10,
        }];

        assert_eq!(kept(&ancient, 0)?, [0]);

        Ok(())
    }
}
