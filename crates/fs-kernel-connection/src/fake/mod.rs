//! A recorded fake fetch with sample data (feature `fake`).
//!
//! Pattern: Strategy - the fake is one more `Fetch` behind the trait; its data is a TOML import file read once into objects.
//! No network: addresses, redirects and "resolved" addresses are recorded.

mod cache;
mod load;
mod problem;
mod range;
mod raw;
mod recorded;
mod source;

pub use problem::DataProblem;
pub use source::FakeFetch;
