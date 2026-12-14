# Report A8b (entry names on the storage trait)

Branch: unreviewed/a8b-entry-name (base origin/next/0.7.0 4856129)

Done
- StorageProvider::write/create/rename take &EntryName; scope takes generator: &EntryName. Fake, FakeLocal and the whole kit (admin, big, changes, read, rights, scope, write, matrix) switched; helper `nm` in conformance/fixture.rs.
- Rule `names.bad` (bad_names) and mutant Fault::SkipNameCheck removed (faults table, ALL_FAULTS, state, run); the cases live in tests/names.rs (`entry_name_refuses_every_bad_name_of_the_former_kit_rule`). matrix_meta count check stays consistent (ALL_FAULTS.len() vs Fault variants).
- N5: validate_name refuses COM0/LPT0, superscript COM/LPT 1-3 (also with extension), CONIN$, CONOUT$; COM0 assertion flipped; NameProblem::Windows kept.
- CHANGELOG 0.7.0 Breaking bullet with migration; CHECKLIST A8, A8b, N5 ticked.

NOT done
- WriteOpts.generator stays Option<String> (a struct field, not a method parameter); scope compares by as_str.
- Internal fake helpers (free_name, write_file ...) keep &str (names there are already checked or come from existing entries).
- No other repo checked for implementors (none known).

Open questions
- Is a generator name really an EntryName (it accepts file-name rules, e.g. refuses ':')? Done as ordered; a dedicated GeneratorName may be better later.
