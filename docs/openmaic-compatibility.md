# OpenMAIC Compatibility Reference

> Generated: 2026-08-22
> Upstream: [THU-MAIC/OpenMAIC](https://github.com/THU-MAIC/OpenMAIC)
> Upstream tag: `v0.3.2` (commit `673af15`)
> Upstream DSL package: `@openmaic/dsl@0.7.0` (npm: `0.10.0`)
> License: MIT

## 1. Upstream Source Identification

| Item | Value |
|------|-------|
| Repository | `https://github.com/THU-MAIC/OpenMAIC` |
| Release | `v0.3.2` (2026-08-14) |
| Target commit | `673af15` (the annotated `v0.3.2` release tag) |
| DSL package | `packages/@openmaic/dsl` |
| DSL package version | `0.10.0` (npm) / `0.7.0` (git tag) |
| License | MIT (Copyright (c) 2026 THU-MAIC) |
| License file | `packages/@openmaic/dsl/LICENSE` |
| Retrieval date | 2026-08-21 |

The upstream does not ship pre-built JSON Schema files in the source tree. They
are generated at build time by `ts-json-schema-generator` from the TypeScript
contract types. The schema files copied into this project were obtained from the
published npm package `@openmaic/dsl@0.10.0` (dist/schema/*.json), which is
built from the same MIT-licensed source.

## 2. Copied Assets

### Schema Files

| File | Upstream Path | SHA-256 |
|------|---------------|---------|
| `stage.schema.json` | `packages/@openmaic/dsl/dist/schema/stage.schema.json` | `7b56c569239f317c9f351a554d0da17f08adf0ba10a6d83ed37597109f341143` |
| `scene.schema.json` | `packages/@openmaic/dsl/dist/schema/scene.schema.json` | `22e472d2998be1756c525540e2821a354e5a752100ae1c978000253d5d94c6cb` |
| `action.schema.json` | `packages/@openmaic/dsl/dist/schema/action.schema.json` | `048fc1f4cbbf753cb2ac48e21ff18b164d9325a8825a1cf18db17d0108ab4e7b` |

### Classroom Fixtures

| File | Source | SHA-256 | Description |
|------|--------|---------|-------------|
| `stage.json` | Project compatibility fixture synthesized from `@openmaic/dsl` Stage type + eval scenarios | `ef69ad92050c08c3b2703a3b905825e555746c79d00c44f1eff066a79c38f03f` | A complete Stage with 3 agents (teacher, assistant, student) |
| `scene-slide.json` | Project compatibility fixture derived from `eval/orchestration/scenarios/answer-content.json`, case `opening_lecture_override_math` | `1db1c527d17723e432391f80ac913ec4f56fa369e5436f5f9a96bdb9a493f9b0` | Slide scene with text + LaTeX elements and speech/spotlight actions |
| `scene-quiz.json` | Project compatibility fixture synthesized from `@openmaic/dsl` QuizContent type + test patterns | `cb6cd83a8c2e197f9380f39d69635842bcfd0f53949f79669d6fd6594d48b88b` | Quiz scene with single-choice, multiple-choice, and short-answer questions |

**Fixture classification:** The upstream repository does not contain
standalone `.json` classroom fixture files. Classroom data is embedded inline in
TypeScript test files (`packages/@openmaic/dsl/test/*.test.ts`) and eval
scenarios (`eval/orchestration/scenarios/*.json`). The slide scene is derived
from the eval scenario data (which carries real slide content used in production
eval runs). The quiz scene is synthesized from the upstream DSL types and test
patterns because no standalone quiz JSON fixture exists in the upstream.
These are therefore **project compatibility fixtures**, not claimed to be
verbatim upstream classroom fixtures. Required structural fields absent from
the source data (e.g., `stageId`,
`order`, `viewportSize`, `theme`) were added with reasonable defaults consistent
with the upstream schema; all field names and enum tags match the upstream wire
format exactly.

## 3. MVP Support Matrix

### Scene Types

| Scene Type | M0 Support | Notes |
|------------|------------|-------|
| `slide` | ✅ Full | All PPTist element types supported |
| `quiz` | ✅ Full | single, multiple, short_answer question types |
| `interactive` | ❌ Not in M0 | Contract-owned type; deserialization fails with typed error |
| `pbl` | ❌ Not in M0 | Contract-owned type; deserialization fails with typed error |

### Action Types (MVP)

| Action Type | M0 Support | Category |
|-------------|------------|----------|
| `speech` | ✅ | Sync |
| `spotlight` | ✅ | Fire-and-forget, slide-only |
| `laser` | ✅ | Fire-and-forget, slide-only |
| `wb_open` | ✅ | Sync (whiteboard) |
| `wb_draw_text` | ✅ | Sync (whiteboard) |
| `wb_draw_shape` | ✅ | Sync (whiteboard) |
| `wb_draw_chart` | ✅ | Sync (whiteboard) |
| `wb_draw_latex` | ✅ | Sync (whiteboard) |
| `wb_draw_table` | ✅ | Sync (whiteboard) |
| `wb_draw_line` | ✅ | Sync (whiteboard) |
| `wb_draw_code` | ✅ | Sync (whiteboard) |
| `wb_edit_code` | ✅ | Sync (whiteboard) |
| `wb_clear` | ✅ | Sync (whiteboard) |
| `wb_delete` | ✅ | Sync (whiteboard) |
| `wb_close` | ✅ | Sync (whiteboard) |
| `play_video` | ✅ | Sync |
| `discussion` | ✅ | Sync |
| `widget_highlight` | ✅ | Sync (widget) |
| `widget_setState` | ✅ | Sync (widget) |
| `widget_annotation` | ✅ | Sync (widget) |
| `widget_reveal` | ✅ | Sync (widget) |

All 21 action types from the upstream contract are implemented.

## 4. Upstream Types Not Supported in M0

| Type | Reason |
|------|--------|
| `InteractiveContent` | M1 feature; contract-owned in `@openmaic/dsl` but not in MVP scope |
| `PBLContent` / `PBLProject` | M1 feature; contract-owned but not in MVP scope |
| `AssetManifest` | M1 feature (media asset management) |
| `SlideMediaSlots` | M1 feature (media slot allocation) |
| `Storage` types | M1+ feature (server-backed persistence) |

When an unsupported content type is encountered during deserialization, serde
returns a typed error (unknown variant). The raw JSON bytes survive untouched at
the `oc-format` layer (raw-preserving invariant).

## 5. JSON Field Naming Conventions

The upstream uses **camelCase** for all JSON field names. Key naming rules:

| Pattern | Example |
|---------|---------|
| Regular fields | `stageId`, `createdAt`, `updatedAt` |
| Enum discriminators | `type` (on Action, Scene, SceneContent, SlideBackground, etc.) |
| Boolean fields | `interactiveMode`, `taskEngineMode`, `hasAnswer`, `fixedRatio` |
| Optional fields | `contentRev`, `schemaVersion`, `description` |
| Nested objects | `voiceDesign`, `multiAgent`, `generatedAgentConfigs` |

### Discriminant Fields

| Object | Discriminant Field | Values |
|--------|-------------------|--------|
| `Action` | `type` | `spotlight`, `laser`, `speech`, `wb_open`, `wb_draw_text`, `wb_draw_shape`, `wb_draw_chart`, `wb_draw_latex`, `wb_draw_table`, `wb_draw_line`, `wb_draw_code`, `wb_edit_code`, `wb_clear`, `wb_delete`, `wb_close`, `play_video`, `discussion`, `widget_highlight`, `widget_setState`, `widget_annotation`, `widget_reveal` |
| `Scene` | `type` | `slide`, `quiz`, `interactive`, `pbl` |
| `SceneContent` | `type` | `slide`, `quiz` (MVP); `interactive`, `pbl` (future) |
| `PPTElement` | `type` | `text`, `image`, `shape`, `line`, `chart`, `table`, `latex`, `code`, `audio`, `video` |

### Version Fields

| Field | Line | Required |
|-------|------|----------|
| `dslVersion` | Document | No (absent → `0.0.0` legacy) |
| `runtimeDslVersion` | Runtime | Yes (no unversioned epoch) |

### Content Revision

| Field | Wire Name | Type | Required |
|-------|-----------|------|----------|
| `contentRev` | `contentRev` | `i64` | No (absent → `None`, treated as revision 0 by normalize) |

## 6. Unknown Field Handling

Following the raw-preserving invariant (workspace invariant 3):

- `oc-dsl` deserializes only known fields; unknown fields are silently ignored
  by serde (default behaviour with `#[serde(rename_all = "camelCase")]`).
- `oc-format` retains the raw JSON DOM (`serde_json::Value`) alongside the
  parsed typed view, preserving all unknown fields through load/save cycles.
- Unknown enum variants (scene types, action types, element types) produce
  typed deserialization errors, never silent downgrades.

## 7. Version Compatibility Strategy

| Document Version | Behavior |
|-----------------|----------|
| No `dslVersion` | Treated as `0.0.0` (legacy), migratable to `0.1.0` |
| `0.1.0` (current) | Fully supported |
| `> 0.1.0` (newer) | Read-only diagnosis allowed; save/rewrite rejected with typed error |

The migration ladder is explicit and pure: each step is a registered function
from one version to the next. No implicit migration occurs on load.

## 8. License & Attribution

The OpenMAIC DSL contract (`@openmaic/dsl`) is MIT-licensed:

```
MIT License
Copyright (c) 2026 THU-MAIC
```

This project includes schema files and fixture data derived from OpenMAIC
(v0.3.2, MIT). Attribution is recorded in the repository `NOTICE` file as
required by `docs/design.md` §11.

The project does NOT use the "OpenMAIC" name or logo as branding; compatibility
is described as "compatible with the OpenMAIC DSL" per the license terms.
