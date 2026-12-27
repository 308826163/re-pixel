//! Interface text through the shared `craft-i18n` catalogs, English as the key.
//!
//! `build.rs` embeds the catalogs of storytold/craft-i18n from `CRAFT_I18N_DIR` (the commit in
//! `craft-i18n.rev`, which CI and releases check out): the shared Craft words and RePixel's own
//! `repixel.tsv`. Without it the interface is English only. `Tr::system()` picks the system's
//! language when the build offers it, and `REPIXEL_LANG` (`en`, `zh-hans`, …) picks one for a run.
//! Any locale or row the catalog lacks shows the English source text.

use craft::i18n::{I18n, Lang};
use std::sync::Arc;

include!(concat!(env!("OUT_DIR"), "/craft_i18n.rs"));

/// The languages the interface offers: left-to-right locales whose RePixel catalog is complete enough to read.
/// English is always available and needs no catalog.
const OFFERED: &[&str] = &["zh-hans"];

/// The interface's translator. Cheap to clone.
#[derive(Clone)]
pub struct Tr {
    i18n: Arc<I18n>,
    lang: Lang,
}

impl Tr {
    /// English only, for tests and for callers that want the English source text.
    pub fn english() -> Self {
        let (i18n, _problems) = I18n::from_owned(Vec::new(), &[]);
        Tr { i18n: Arc::new(i18n), lang: Lang::EN }
    }

    /// The embedded catalogs in the system's language when it is one of [`OFFERED`], else English;
    /// `REPIXEL_LANG` overrides the system's language for this run.
    pub fn system() -> Self {
        let requested = std::env::var("REPIXEL_LANG").ok();
        Self::with_tag(requested.as_deref())
    }

    /// The embedded catalogs in the language `tag` names, or the system's language when it names none of them.
    fn with_tag(tag: Option<&str>) -> Self {
        let (i18n, problems) = I18n::new(CRAFT_I18N, OFFERED);
        for problem in &problems {
            log::warn!("translation catalog: {problem}");
        }
        let lang = tag.and_then(|tag| i18n.match_tag(tag)).unwrap_or_else(|| i18n.system_lang());
        log::info!("interface language: {}", i18n.code(lang));
        Tr { i18n: Arc::new(i18n), lang }
    }

    /// `source` in the interface language.
    pub fn t(&self, source: &str) -> String {
        self.i18n.t(self.lang, source).to_owned()
    }

    /// The catalogs, for the framework host, whose widgets translate their own words through them.
    pub fn i18n(&self) -> Arc<I18n> {
        Arc::clone(&self.i18n)
    }

    /// The interface language, for the framework host.
    pub fn lang(&self) -> Lang {
        self.lang
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_returns_the_key() {
        assert_eq!(Tr::english().t("Open Image…"), "Open Image…");
    }

    #[test]
    fn the_embedded_catalogs_parse_without_problems() {
        let problems = Tr::with_tag(None).i18n.check_all();
        assert!(problems.is_empty(), "{problems:?}");
    }

    #[test]
    fn chinese_translates_when_the_catalog_is_embedded() {
        let tr = Tr::with_tag(Some("zh-hans"));
        if tr.i18n.from_code("zh-hans").is_none() {
            // Builds without CRAFT_I18N_DIR embed no catalogs and are English only.
            return;
        }
        assert_eq!(tr.t("Open Images…"), "打开图片…");
        assert_eq!(tr.t("Needs {} GB"), "需要 {} GB");
        assert_eq!(tr.t("an unknown key stays English"), "an unknown key stays English");
        // The framework looks settings labels and page titles up by their id, then by their English text.
        assert_eq!(tr.i18n.tid(tr.lang(), "setting.interface.appearance", "Appearance"), "外观");
        assert_eq!(tr.i18n.tid(tr.lang(), "settingsPage.models", "Models"), "模型");
        assert_eq!(tr.i18n.tid(tr.lang(), "common.cancel", "Cancel"), "取消");
    }

    #[test]
    fn an_unknown_tag_falls_back_to_the_system_language() {
        let tr = Tr::with_tag(Some("tlh"));
        assert_eq!(tr.lang(), tr.i18n.system_lang());
    }
}
