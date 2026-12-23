//! The command keys of the catalog module, sources and schedule (own file: `capabilities.rs` is at the file-size limit). Re-exported as `capabilities::name::SOURCE_*` and `SCHEDULE_*`.
//! Pattern: Registry – fixed names of one module, listed beside the one capability list.

/// Adding a catalog source (person only).
pub const SOURCE_ADD: &str = "source.add";
/// Switching a catalog source on or off (person only).
pub const SOURCE_ENABLE: &str = "source.enable";
/// Removing a catalog source (person only).
pub const SOURCE_REMOVE: &str = "source.remove";
/// Reading a catalog source again (person only).
pub const SOURCE_REFRESH: &str = "source.refresh";
/// Reading the catalog sources by itself on a schedule (planned, person only).
pub const SCHEDULE_SET: &str = "schedule.set";
/// Not reading the catalog sources by itself (planned, person only).
pub const SCHEDULE_OFF: &str = "schedule.off";
