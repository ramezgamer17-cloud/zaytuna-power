//! Platform-independent logic for Zaytuna Power. No UI or device access.
#![forbid(unsafe_code)]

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
