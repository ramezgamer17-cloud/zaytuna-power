//! Platform-independent logic for Zaytuna Power. No UI or device access.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;

/// A read-only snapshot. Missing values remain missing.
#[derive(Debug, Default)]
pub struct Snapshot {
    pub fields: BTreeMap<String, Vec<String>>,
}

impl Snapshot {
    pub fn parse(output: &str) -> Self {
        let mut fields: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for line in output.lines() {
            if let Some((key, value)) = line.trim_start_matches('\u{feff}').split_once('\t') {
                fields
                    .entry(key.to_owned())
                    .or_default()
                    .push(value.trim().to_owned());
            }
        }
        Self { fields }
    }

    pub fn first(&self, key: &str) -> Option<&str> {
        self.fields.get(key)?.first().map(String::as_str)
    }

    pub fn number(&self, key: &str) -> Option<f64> {
        self.first(key)?
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite() && *n >= 0.0)
    }

    pub fn health(&self) -> Option<f64> {
        let design = self.number("design_mwh")?;
        let full = self.number("full_mwh")?;
        (design > 0.0).then_some(100.0 * full / design)
    }

    pub fn battery_watts(&self) -> Option<f64> {
        self.number("discharge_mw")
            .or_else(|| self.number("charge_mw"))
            .map(|mw| mw / 1000.0)
    }

    /// Values describe battery flow only. Wall input is unavailable on this path.
    pub fn csv_row(&self, timestamp: &str) -> String {
        let numeric = |key: &str| self.number(key).map(|n| n.to_string()).unwrap_or_default();
        format!(
            "{},{},{},{},{},unknown,read-only,\n",
            timestamp.replace([',', '\n', '\r'], ""),
            numeric("battery_pct"),
            numeric("online"),
            numeric("charge_mw"),
            numeric("discharge_mw")
        )
    }
}

pub const CSV_HEADER: &str =
    "timestamp,battery_percent,ac_online,charge_mw,discharge_mw,wall_watts,mode,limits\n";

pub fn energy_cost(watts: f64, hours: f64, price_per_kwh: f64) -> Option<f64> {
    [watts, hours, price_per_kwh]
        .iter()
        .all(|v| v.is_finite() && *v >= 0.0)
        .then_some(watts * hours / 1000.0 * price_per_kwh)
}

#[cfg(test)]
mod snapshot_tests {
    use super::*;

    #[test]
    fn missing_measurements_are_not_zero_watts() {
        let s = Snapshot::parse("battery_pct\t75\nonline\t1\n");
        assert_eq!(s.battery_watts(), None);
        assert_eq!(s.health(), None);
        assert_eq!(s.csv_row("unix:1"), "unix:1,75,1,,,unknown,read-only,\n");
    }

    #[test]
    fn computes_health_and_battery_flow() {
        let s = Snapshot::parse("design_mwh\t60000\nfull_mwh\t48000\ndischarge_mw\t12500\n");
        assert_eq!(s.health(), Some(80.0));
        assert_eq!(s.battery_watts(), Some(12.5));
        assert_eq!(energy_cost(25.0, 8.0, 35.0), Some(7.0));
        assert_eq!(energy_cost(f64::NAN, 1.0, 1.0), None);
    }
}

/// Keeps the measurement source explicit even in a preview.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Example,
    Device,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatteryLevel {
    pub source: Source,
    percent: u8,
}

impl BatteryLevel {
    pub fn new(percent: u8, source: Source) -> Option<Self> {
        (percent <= 100).then_some(Self { source, percent })
    }

    pub fn percent(self) -> u8 {
        self.percent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_or_out_of_range_is_never_shown_as_full() {
        for value in [101, 255] {
            assert!(BatteryLevel::new(value, Source::Device).is_none());
        }
        for value in [0, 50, 100] {
            let sample = BatteryLevel::new(value, Source::Example).unwrap();
            assert_eq!(sample.percent(), value);
            assert_eq!(sample.source, Source::Example);
        }
    }
}
