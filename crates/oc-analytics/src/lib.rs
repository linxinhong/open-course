//! Learning-behavior analytics.
//!
//! Computes reports on demand from the append-only `runtime/*.jsonl` event
//! streams inside a `.cr` file — the JSONL is the single source of truth; a
//! materialized `analytics/report.json` is only a cache, recomputed when
//! stale.
//!
//! Report dimensions:
//!
//! - **completion**: scene coverage, course progress, unvisited content
//! - **engagement**: dwell-time distribution, session cadence, streaks
//! - **mastery**: quiz accuracy per scene / knowledge point, error clusters
//! - **participation**: question volume and topics, discussion rounds
//!
//! Events carry `sceneId` + `contentRev`, so records survive content
//! updates: analysis can filter to the current revision or include history.
//! All data stays local inside the `.cr` file — nothing is reported off
//! device.
