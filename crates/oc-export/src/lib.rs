//! Course exporters.
//!
//! - `html`: self-contained `.html` with the course JSON injected into a
//!   prebuilt `@openmaic/renderer` viewer bundle (checked in under
//!   `assets/` — never built at compile time).
//! - `pptx`: hand-written OOXML (zip + XML) covering text / shape / image /
//!   table elements first; unsupported element kinds degrade to image
//!   placeholders.
