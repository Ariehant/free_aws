//! Catalog model, validation and the deterministic learning-path engine.
//!
//! Everything here is pure: no I/O, no clock, no randomness. The same catalog
//! and request always give the same plan, natively and in WebAssembly.

pub mod classify;
pub mod coverage;
pub mod date;
pub mod engine;
pub mod graph;
pub mod ics;
pub mod layout;
pub mod model;
pub mod validate;

pub use engine::{Plan, PlanError, Request, plan};
pub use model::Catalog;
