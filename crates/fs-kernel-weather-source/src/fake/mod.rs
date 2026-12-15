//! A fake weather source with sample data (feature `fake`).
//!
//! Pattern: Strategy - the fake is one more source behind the trait; its data is a TOML import file read once into objects.

mod area;
mod load;
mod problem;
mod raw;
mod source;

pub use area::Area;
pub use problem::DataProblem;
pub use source::FakeSource;
