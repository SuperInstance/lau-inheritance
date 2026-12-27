# Changelog

## 0.2.0

- `lineage` follows a new `Artifact::parent` link. Before, it returned unrelated artifacts of the same maker and kind.
- `create_artifact` returns `Option` and no longer panics on an unknown maker.
- `register_maker` and `apprentice_to` return `bool`; they no longer overwrite a maker or count twice.
- `inherit` refuses an unknown maker. IDs include a counter.
