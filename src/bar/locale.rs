//! Native UI only. Never translate prompts, model output, configuration or wire data.
use super::BarWindowState;
use std::path::Path;

use std::{collections::BTreeMap, sync::LazyLock};

type Catalog = BTreeMap<String, String>;

// One registry drives settings and saved locale tags. Translation
// files are embedded, never read from the working directory during rendering.
macro_rules! locales {
    ($($variant:ident => ($tag:literal, $label:literal)),+ $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub(crate) enum Language { $($variant),+ }

        impl Language {
            pub(crate) const ALL: &'static [(Self, &'static str)] = &[
                $((Self::$variant, $label)),+
            ];

            pub(super) fn label(self) -> &'static str {
                match self { $(Self::$variant => $label),+ }
            }

            fn tag(self) -> &'static str {
                match self { $(Self::$variant => $tag),+ }
            }

            fn catalog(self) -> &'static Catalog {
                match self {
                    $(Self::$variant => {
                        static DATA: LazyLock<Catalog> = LazyLock::new(|| {
                            serde_json::from_str(include_str!(concat!("locales/", $tag, ".json")))
                                .unwrap_or_default()
                        });
                        &DATA
                    }),+
                }
            }
        }
    };
}

locales! {
    En => ("en", "English"),
    Zh => ("zh-CN", "简体中文"),
    Ja => ("ja", "日本語"),
    Es => ("es", "Español"),
    Fr => ("fr", "Français"),
    De => ("de", "Deutsch"),
    Pt => ("pt", "Português"),
}

impl Language {
    fn resolve(tag: &str) -> Option<Self> {
        let normalized = tag.trim().split(['.', '@']).next()?.replace('_', "-");
        let exact = |tag: &str| {
            Self::ALL
                .iter()
                .find_map(|&(lang, _)| lang.tag().eq_ignore_ascii_case(tag).then_some(lang))
        };
        exact(&normalized).or_else(|| {
            let root = normalized.split('-').next()?;
            if root.eq_ignore_ascii_case("zh") {
                Some(Self::Zh)
            } else {
                exact(root)
            }
        })
    }

    // Existing installs stay in English until a language is chosen.
    pub(super) fn load(path: Option<&Path>) -> Self {
        path.and_then(BarWindowState::load_from_path)
            .and_then(|s| s.language)
            .as_deref()
            .and_then(Self::resolve)
            .unwrap_or(Self::En)
    }

    pub(super) fn save(self, path: &Path) -> anyhow::Result<()> {
        let mut state = BarWindowState::load_from_path(path).unwrap_or_default();
        state.language = Some(self.tag().into());
        state.save_to_path(path)
    }

    pub(crate) fn text(self, key: &'static str) -> &'static str {
        self.catalog()
            .get(key)
            .or_else(|| Self::En.catalog().get(key))
            .map(String::as_str)
            .unwrap_or(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locales_have_matching_keys_and_placeholders() {
        let en = Language::En.catalog();
        assert!(!en.is_empty());
        let fields = |s: &str| {
            let mut names: Vec<_> = s
                .split('{')
                .skip(1)
                .map(|v| v.split_once('}').unwrap().0.to_owned())
                .collect();
            names.sort();
            names
        };
        for &(lang, _) in Language::ALL {
            let messages = lang.catalog();
            assert!(messages.keys().eq(en.keys()), "{}", lang.tag());
            for (key, value) in messages {
                assert!(!value.trim().is_empty(), "{key}");
                assert_eq!(fields(value), fields(&en[key]), "{key}");
            }
            assert_eq!(Language::resolve(lang.tag()), Some(lang));
        }
    }

    #[test]
    fn language_round_trip_preserves_position() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("bar-state.json");
        std::fs::write(&path, r#"{"position":{"x":20,"y":30}}"#)?;
        assert_eq!(Language::load(Some(&path)), Language::En);
        Language::Es.save(&path)?;
        assert_eq!(Language::load(Some(&path)), Language::Es);
        assert_eq!(
            BarWindowState::load_from_path(&path)
                .unwrap()
                .position
                .unwrap()
                .x,
            20.0
        );
        Ok(())
    }

    #[test]
    fn locale_tags_and_missing_keys() {
        assert_eq!(Language::resolve("zh_CN.UTF-8"), Some(Language::Zh));
        assert_eq!(Language::resolve("en-GB"), Some(Language::En));
        for (tag, expected) in [
            ("ja-JP", Language::Ja),
            ("es_MX", Language::Es),
            ("fr-CA", Language::Fr),
            ("de_DE.UTF-8", Language::De),
            ("pt-BR", Language::Pt),
        ] {
            assert_eq!(Language::resolve(tag), Some(expected));
        }
        assert_eq!(Language::resolve("invalid"), None);
        assert_eq!(Language::Zh.text("session.connect"), "连接");
        assert_eq!(Language::Zh.text("missing.key"), "missing.key");
    }
}
