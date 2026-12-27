# 2026-12-27 — Interface catalogs from storytold/craft-i18n

RePixel's interface went through `Tr` (English as the key) from the start, but the build embedded no catalog, so
every lookup returned the English text. This wires the catalog build step in, as the other Craft apps do, and
prepares Simplified Chinese (`zh-hans`).

## The change

- `crates/ui-egui/build.rs` embeds storytold/craft-i18n's `locales/<code>/common.tsv` and `locales/<code>/repixel.tsv`
  for every locale that has a RePixel catalog, from `CRAFT_I18N_DIR` (unset: the list is empty and the interface is
  English only; `CRAFT_I18N_REQUIRED=1` makes a missing checkout an error). The same recipe as PhotoCraft's.
- `Tr` takes the embedded catalogs: `Tr::system()` picks the system's language when the build offers it, and
  `REPIXEL_LANG` overrides it for one run. `Tr::english()` stays for tests. The framework `Host` gets the same
  catalogs and language, so framework words (Preferences, About, menus) translate too.
- The Preferences document is relabelled from the host (page titles, setting labels, help texts and choices); the
  platform menu layouts translate their own labels (About, Settings…, Hide, Quit, services); command-bound buttons
  and tooltips get the translated title of their command. Availability reasons, licence descriptions and file notes
  shown in the download window go through `Tr` as well.
- `docs/craft-integration.md`, `docs/dependency-inventory.md` and `NOTICE` describe the build step.
- Catalog PR: storytold/craft-i18n#1078 (`locales/zh-hans/repixel.tsv`, with its Drafts list and attribution). The
  `craft-i18n.rev` pin follows that PR's merge; until then builds without `CRAFT_I18N_DIR` stay English only.

## Not verified

- A native speaker has not reviewed the Chinese wording line by line; the rows are listed as Drafts in craft-i18n.
- Built and opened on macOS (arm64) with `CRAFT_I18N_DIR` pointing at the craft-i18n PR branch: the window, menus,
  Preferences (all four pages), About, the model download window and the crop panel show Chinese. Built without
  `CRAFT_I18N_DIR`: English. Windows and Linux were not run here.
