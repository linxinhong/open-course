//! Tool descriptors for the MCP course tools.
//!
//! `stage`/`scene` subschemas embed the upstream `@openmaic/dsl` JSON
//! Schemas verbatim (see `crates/oc-mcp/schemas/README.md` for provenance),
//! so the published `inputSchema` is same-source with the serde types the
//! requests deserialize into. The upstream documents keep their
//! `definitions` map at our schema root, which keeps every internal
//! `#/definitions/...` reference resolvable. A contract test locks the
//! bundled copies against the fixtures our DSL compatibility tests use.

use std::sync::OnceLock;

use serde_json::{json, Value};

use crate::course_tools::M1_TOOL_NAMES;

/// Verbatim upstream Stage schema (tag v0.3.2, MIT).
const STAGE_SCHEMA_JSON: &str = include_str!("../schemas/stage.schema.json");
/// Verbatim upstream Scene schema (tag v0.3.2, MIT).
const SCENE_SCHEMA_JSON: &str = include_str!("../schemas/scene.schema.json");

/// One entry of the `tools/list` result.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolDescriptor {
    /// Tool name.
    pub name: &'static str,
    /// Agent-facing description.
    pub description: &'static str,
    /// JSON Schema for the tool's `arguments` object.
    pub input_schema: Value,
}

/// The `definitions` map of the bundled upstream Stage schema.
fn stage_definitions() -> &'static Value {
    static CACHE: OnceLock<Value> = OnceLock::new();
    CACHE.get_or_init(|| parse_definitions(STAGE_SCHEMA_JSON))
}

/// The `definitions` map of the bundled upstream Scene schema.
fn scene_definitions() -> &'static Value {
    static CACHE: OnceLock<Value> = OnceLock::new();
    CACHE.get_or_init(|| parse_definitions(SCENE_SCHEMA_JSON))
}

/// Extract the `definitions` map from a bundled upstream schema document.
fn parse_definitions(schema_json: &str) -> Value {
    let doc: Value =
        serde_json::from_str(schema_json).expect("bundled upstream schema is valid JSON");
    doc.get("definitions")
        .cloned()
        .expect("bundled upstream schema carries definitions")
}

/// Input schema for `course_create`: `{ "stage": <Stage> }`.
fn course_create_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "stage": {
                "$ref": "#/definitions/Stage",
                "description": "Course skeleton metadata, aligned with the OpenMAIC Stage contract."
            }
        },
        "required": ["stage"],
        "additionalProperties": false,
        "definitions": stage_definitions().clone(),
    })
}

/// Input schema for `course_get`: a single read selector.
fn course_get_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "selector": {
                "type": "string",
                "enum": ["outline", "stage", "scenes"],
                "description": "Read selector: outline (compact course summary), stage (full Stage document), scenes (selected scenes)."
            },
            "sceneIds": {
                "type": "array",
                "items": { "type": "string", "minLength": 1 },
                "minItems": 1,
                "description": "Scene ids to fetch. Required when selector is \"scenes\"."
            }
        },
        "required": ["selector"],
        "additionalProperties": false
    })
}

/// Input schema for `course_apply`: an all-or-nothing operations batch.
fn course_apply_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "operations": {
                "type": "array",
                "minItems": 1,
                "description": "Authoring batch applied as one transaction: on any issue nothing is written.",
                "items": {
                    "anyOf": [
                        {
                            "type": "object",
                            "properties": {
                                "op": { "const": "add_scene" },
                                "scene": {
                                    "$ref": "#/definitions/SerializedScene",
                                    "description": "Scene to add, aligned with the OpenMAIC Scene contract."
                                }
                            },
                            "required": ["op", "scene"],
                            "additionalProperties": false
                        },
                        {
                            "type": "object",
                            "properties": {
                                "op": { "const": "replace_scene" },
                                "sceneId": {
                                    "type": "string",
                                    "minLength": 1,
                                    "description": "Id of the scene being replaced."
                                },
                                "scene": {
                                    "$ref": "#/definitions/SerializedScene",
                                    "description": "Replacement scene; its id must equal sceneId."
                                }
                            },
                            "required": ["op", "sceneId", "scene"],
                            "additionalProperties": false
                        }
                    ]
                }
            }
        },
        "required": ["operations"],
        "additionalProperties": false,
        "definitions": scene_definitions().clone(),
    })
}

/// Input schema for `course_validate`: no arguments.
fn course_validate_schema() -> Value {
    json!({
        "type": "object",
        "properties": {},
        "additionalProperties": false,
        "description": "Takes no arguments; the server validates its bound course."
    })
}

/// The four MCP tools, in stable order.
pub fn tool_descriptors() -> Vec<ToolDescriptor> {
    vec![
        ToolDescriptor {
            name: "course_create",
            description: "Create a new course from a Stage document. Returns the initial revision.",
            input_schema: course_create_schema(),
        },
        ToolDescriptor {
            name: "course_get",
            description: "Read the bound course: compact outline, the full Stage, or selected scenes.",
            input_schema: course_get_schema(),
        },
        ToolDescriptor {
            name: "course_apply",
            description: "Apply an all-or-nothing batch of scene operations to the bound course. On any issue the course is left untouched.",
            input_schema: course_apply_schema(),
        },
        ToolDescriptor {
            name: "course_validate",
            description: "Run structural validation over the bound course and return structured issues.",
            input_schema: course_validate_schema(),
        },
    ]
}

/// Serialize one descriptor to its MCP `tools/list` entry.
pub fn descriptor_to_json(descriptor: &ToolDescriptor) -> Value {
    json!({
        "name": descriptor.name,
        "description": descriptor.description,
        "inputSchema": descriptor.input_schema,
    })
}

/// Expose the embedded upstream schema sources for contract tests.
pub fn bundled_schema_sources() -> (&'static str, &'static str) {
    (STAGE_SCHEMA_JSON, SCENE_SCHEMA_JSON)
}

/// The exact tool names exposed over MCP, asserted against the M1 contract.
pub fn tool_names() -> Vec<&'static str> {
    M1_TOOL_NAMES.to_vec()
}
