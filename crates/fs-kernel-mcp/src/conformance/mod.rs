//! The conformance kits of `fs-kernel-mcp`: one kit per trait (`Grants`, `Calls`, `RiskSource`), each run by every implementor.
//!
//! Pattern: Template method (each kit is a fixed list of rules over a fixture trait; the fakes in [`crate::fake`] pass them).
//! The kits share the one `fs_kernel_fixture_kit::Report`, a small context (`cx.rs`) and the near misses of a text (`near.rs`).
//! Feature `conformance`; the kits of `Grants` and `Calls` also need `generated` (they use `serve`).

#[cfg(feature = "generated")]
pub mod calls;
mod cx;
#[cfg(feature = "generated")]
pub mod grants;
mod near;
pub mod risk;
