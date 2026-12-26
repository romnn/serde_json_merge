#![cfg_attr(docsrs, feature(doc_cfg))]
//! Provides traversal, indexing, merging, and sorting for JSON values.
//!
//! The `merge` feature enables merge operations, and the `sort` feature enables
//! key and value ordering operations.
//! `preserve_order` keeps object keys in the order they were added, for the whole program, and
//! `sort` enables it.

pub mod index;
pub mod iter;
#[cfg(feature = "merge")]
pub mod merge;
#[cfg(feature = "sort")]
pub mod sort;
#[cfg(test)]
mod test;
/// Compiles and runs the examples of the README.
#[cfg(all(doctest, feature = "merge", feature = "sort"))]
#[doc = include_str!("../README.md")]
mod readme {}

pub use index::{Index, IndexRef, Path as IndexPath};
pub use iter::Iter;
pub use iter::dfs::{Dfs, Iter as DfsIter};
#[cfg(feature = "merge")]
pub use merge::{Merge, Union};
#[cfg(feature = "sort")]
pub use sort::{Keys as SortKeys, Sort, ValueOrd, Values as SortValues};
