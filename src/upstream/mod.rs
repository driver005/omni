//! Upstream (`/kleinanzeigen/*`) API parity.
//!
//! The reference server reads Kleinanzeigen's app JSON API and reshapes it into fixed public
//! objects. This module mirrors that contract: [`params`] validates the query the way the
//! reference schemas do, [`normalize`] turns raw JAXB JSON into the public shapes, [`refs`] and
//! [`links`] resolve ids/links/search links, [`lookup`] resolves reference data against the API,
//! and [`handlers`] ties it together behind the [`source::ApiSource`] seam.

pub mod error;
pub mod fetch;
pub mod handlers;
pub mod links;
pub mod lookup;
pub mod normalize;
pub mod params;
pub mod refs;
pub mod source;
