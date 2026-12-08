//! Test cases of the command key and kind key in the contract (0.7.0 #1 package 2). Interface only: the list, the bodies
//! follow with the port of the existing tests. The form of the two names is tested in `fs-types` (`contract_keys`).
//!
//! Pattern: Specification (one case per promise of a signature).
//!
//! 1. `Command::new` and `Object::command` put exactly the key text into `Invocation.command`.
//! 2. `Declaration::get`, `admit` and `Permit::lists` find a declared key by the caller's text; an unknown, upper-case or
//!    overlong text is `unknown-command` (shown cut at `KEY_SHOWN_MAX`), never a panic and never `bad-arguments`.
//! 3. `Declaration::of` refuses a key twice and an empty activity.
//! 4. `Permit::of` refuses a `profile.` key and accepts every other key; `meet` and `lists` are unchanged.
//! 5. `Reading::checked`: a word that makes no key (`Create`, empty, `a..b`) is `WordNotAllowed`; `member.add` stays
//!    `WordNeverImported`.
//! 6. `read_commands`: a `capability` that is no command key refuses the file without repeating the text; a `revert`
//!    that is none is `None`.
//! 7. `read_kinds`: a `kind` that is no kind key refuses the file without repeating the text.
//! 8. `check_sets`: the same faults with the same `about` text as before; `revert` is compared as a key; a kind with a
//!    dot (`note.document`) matches its own commands.
//! 9. `OnSignal::command_for` sends the key of the line.
//! 10. `fs_kernel_formats::KindKey` and `fs_interfaces::object::KindKey` are the same type (a value of one fills a
//!     `FormatSpec.shapes`).
