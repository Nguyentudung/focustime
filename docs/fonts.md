# Font management

`src/font.rs` lists installed font families through Rune's platform text backend. `resolve_family(saved, installed)` matches a saved name case-insensitively and returns its installed spelling; a missing family becomes System Default. `sans_stack(family)` quotes and escapes a chosen CSS family name and appends Inter as fallback. The original Rune defaults are Inter for sans and `ui-monospace` for monospace.

`State::default` loads the saved choice and resolves it against the installed list. `src/main.rs` applies a restored explicit choice once when Rune begins polling. It leaves System Default untouched so Rune keeps its original typography. The Settings Select updates the family live through `Tx::set_font_families`, then saves the choice. Actual glyph coverage depends on OS-installed fonts and Rune's fallback behavior; no font asset is bundled.

Source-local tests check CSS escaping and missing-family fallback. `tests/font.rs` checks Rune enumeration, Vietnamese glyph shaping on the test machine, live selection, restart, reset, and typography metrics. Windows and macOS runtime behavior has not been tested in this repository; the code follows Rune's platform font APIs.
