//! Platform-independent logic for EmailSnap. Everything here is pure and unit-tested natively;
//! the worker crate only wires it to Cloudflare bindings.

pub mod addr;
pub mod codes;
pub mod gate;
pub mod inject;
pub mod jwt;
pub mod pattern;
pub mod prompts;
pub mod sanitize;
