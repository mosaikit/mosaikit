# Changelog

## Unreleased

- `wizard` asks for the apps (by group of the sidebar), languages, database, extensions and first tenant of a product and writes its `distribution.toml`; `new` takes the same choices as flags (`--apps`, `--languages`, `--default-language`, `--postgres`, `--extensions`, `--tenant`, `--trial-days`, `--admin-email`). A choice that cannot work is refused before a folder is made. See docs/devkit/generator.md.

- `validate` accepts `share_page` in `[[plugin_labels]]` (the `label` is then optional).

- `validate` checks `[[plugin_labels]]` (an entry without `plugin` or `label`, a name over 60 characters, a duplicate, a plugin that is not in `include`).

- `validate` refuses a table or key of `distribution.toml` that nobody reads (a typo such as `[quota_defaults]`), warns about a `[[nav_groups]]` plugin that is not in `include`, and, with `--base`, about an official plugin of `include` missing from the registry of the base (`test` passes its `--base` on). `START.txt` names the real first tenant.

## 1.0.0

- First version: `new`, `validate`, `dev`, `build desktop|docker|k8s`, `sign`, `doctor`.
