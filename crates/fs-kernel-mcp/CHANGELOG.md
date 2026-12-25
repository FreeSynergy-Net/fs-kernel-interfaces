# Changelog

This crate is not published (`publish = false`); its entries before the per-crate change are in the root CHANGELOG.md.

## Unreleased

- Changed (wording only; AI-written, Claude Sonnet 5.5): the two vault reasons in `marks/vault.toml` no longer end in "only a person writes"; they say the vault checks the peer identity before every method and that a program of the same OS user is no border yet.

- Changed (wording only; AI-written, Claude Sonnet 5.5; vault TAG gate c): the vault reasons of the MCP face (`fs-mcp` marks/vault.toml, blocklist.rs) say "the MCP tool face offers no tool for ..." instead of "no agent reaches ...", and vault.toml says once that this is a rule of the tool face, not a border against a program or AI helper running as the same OS user.

- Added (additive; AI-written, Claude Sonnet 5.5): the MCP tool `types.describe` (`fs-mcp`, generated `tasks_mcp.rs` / `tasks_cli.rs`) may now report the basic types `line` and `prose` (fs-kernel-types 0.2.5 adds them); its output schema gains these two enum values.
