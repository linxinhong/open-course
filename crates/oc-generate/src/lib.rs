//! Course generation pipeline: provider-agnostic LLM seam (`GenerateFn`,
//! the counterpart of OpenMAIC's `AICallFn`), prompt templates ported from
//! `@openmaic/generation` (embedded via `include_str!`), and an explicit
//! state machine replacing the original LangGraph orchestration, with a
//! validate/repair retry loop against `oc-dsl`.

pub mod pipeline;
pub mod provider;

#[cfg(test)]
mod pipeline_tests;
#[cfg(test)]
mod provider_tests;
