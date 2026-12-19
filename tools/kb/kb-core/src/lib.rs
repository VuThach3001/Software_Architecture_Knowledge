//! Reading, checking and summarising the knowledge files of this repo. The
//! formats are described in docs/FORMAT.md.

pub mod check;
pub mod diag;
pub mod index;
pub mod model;
pub mod practice;
pub mod repo;
pub mod scaffold;
pub mod scan;
pub mod site;
pub mod stats;
pub mod text;

#[cfg(test)]
mod testdir;
#[cfg(test)]
mod tests;

pub use check::check;
pub use diag::{Diagnostic, Report, Severity};
pub use kb_sched;
pub use repo::{Repo, find_root};
