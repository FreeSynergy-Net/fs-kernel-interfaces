//! The command keys of the board module for free placement (own file: `capabilities.rs` is at the file-size limit). Re-exported as `capabilities::name::BOARD_*`.
//! Pattern: Registry – fixed names of one module, listed beside the one capability list.

/// Putting a card at a place on a board with free placement (write, module right Move).
pub const BOARD_PLACE_SET: &str = "board.place.set";
/// Adding a connector between two cards of a board (write, right Edit).
pub const BOARD_CONNECTOR_ADD: &str = "board.connector.add";
/// Changing the label or style of a connector (write, right Edit).
pub const BOARD_CONNECTOR_EDIT: &str = "board.connector.edit";
/// Removing a connector of a board (write, right Edit).
pub const BOARD_CONNECTOR_REMOVE: &str = "board.connector.remove";
