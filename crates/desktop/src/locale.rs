#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    Arabic,
    English,
}

impl Language {
    pub fn rtl(self) -> bool {
        self == Self::Arabic
    }

    pub fn other(self) -> Self {
        match self {
            Self::Arabic => Self::English,
            Self::English => Self::Arabic,
        }
    }

    fn data(self) -> &'static str {
        match self {
            Self::Arabic => include_str!("../locales/ar.txt"),
            Self::English => include_str!("../locales/en.txt"),
        }
    }

    pub fn text(self, id: &str) -> &'static str {
        self.data()
            .lines()
            .filter_map(|line| line.split_once('='))
            .find_map(|(key, value)| (key == id).then_some(value))
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_languages_cover_the_preview() {
        for lang in [Language::Arabic, Language::English] {
            let keys = [
                "title", "tag", "heading", "level", "example", "detail", "note", "language",
                "value", "close",
            ];
            assert_eq!(lang.data().lines().count(), keys.len());
            for key in keys {
                assert!(!lang.text(key).trim().is_empty());
            }
            assert_eq!(lang.text("value").matches("{percent}").count(), 1);
        }
    }

    #[test]
    fn language_changes_mirror_the_layout() {
        let ar = Language::default();
        assert!(ar.rtl());
        assert!(!ar.other().rtl());
        assert_eq!(ar.other().other(), ar);
    }
}
