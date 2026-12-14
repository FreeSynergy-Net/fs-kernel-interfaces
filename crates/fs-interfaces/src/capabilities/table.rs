//! The command keys of the table module (own file: `capabilities.rs` is at the file-size limit). Re-exported as `capabilities::name::TABLE_*`.
//! Pattern: Registry – fixed names of one module, listed beside the one capability list.

/// Listing the records of one kind one page at a time (read).
pub const TABLE_RECORD_LIST: &str = "table.record.list";
/// Looking up one record of a kind by its id (read).
pub const TABLE_RECORD_GET: &str = "table.record.get";
/// Adding a record of a kind, every value checked (write).
pub const TABLE_RECORD_ADD: &str = "table.record.add";
/// Changing the values of a record at the revision that was seen (write).
pub const TABLE_RECORD_EDIT: &str = "table.record.edit";
/// Deleting a record at the revision that was seen (write).
pub const TABLE_RECORD_DELETE: &str = "table.record.delete";
/// Listing the person-defined kinds one page at a time (read).
pub const TABLE_KIND_LIST: &str = "table.kind.list";
/// Looking up one kind by its name (read).
pub const TABLE_KIND_GET: &str = "table.kind.get";
