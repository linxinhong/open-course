//! Teach mode: a state machine that walks a scene's `Action` stream
//! (speech / spotlight / laser / whiteboard / discussion) one step at a
//! time, exposing discrete operations (`teach_next`, `teach_goto`,
//! `teach_pause`) for agents.
//!
//! Tutor mode: assembles the full tutoring context — course content plus
//! the learner's runtime records (`runtime/*.jsonl`) — so tutoring never
//! starts from zero.
