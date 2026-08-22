use crate::course_tools::M1_TOOL_NAMES;

#[test]
fn course_tool_registry_contains_exactly_the_m1_tools() {
    assert_eq!(
        M1_TOOL_NAMES,
        ["course_create", "course_outline", "course_scene_regenerate"]
    );
}
