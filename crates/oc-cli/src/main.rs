//! Thin CLI over deterministic `oc-mcp` authoring tools.

use std::{fs, path::Path, process::ExitCode};

use oc_mcp::{
    Container, CourseGetRequest, CourseOperation, CourseToolError, CourseTools, FileHost,
    FormatError, McpServer, Stage,
};
use thiserror::Error;

const HELP: &str = "opencourse create --stage <stage.json> -o <file.cr> [--force]\n\
opencourse get <file.cr> --outline|--stage|--scene <id> [--scene <id> ...]\n\
opencourse apply <file.cr> --operations <operations.json>\n\
opencourse validate <file.cr>\n\
opencourse mcp <file.cr>";

#[derive(Debug, Error)]
enum CliError {
    #[error("opencourse: {0}")]
    Usage(&'static str),
    #[error("opencourse: failed to {action} {path}: {source}")]
    Io {
        action: &'static str,
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("opencourse: MCP stdio server failed: {source}")]
    McpStdio {
        #[source]
        source: std::io::Error,
    },
    #[error("opencourse: invalid course file")]
    Format(#[from] FormatError),
    #[error("opencourse: invalid JSON input in {path}")]
    Json {
        path: String,
        #[source]
        source: serde_json::Error,
    },
    #[error(transparent)]
    Course(#[from] CourseToolError),
}

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(output) => {
            if !output.is_empty() {
                println!("{output}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{}", render_error(&error));
            ExitCode::FAILURE
        }
    }
}

fn run(args: Vec<String>) -> Result<String, CliError> {
    match args.first().map(String::as_str) {
        Some("--help") | Some("help") => Ok(HELP.into()),
        Some("create") => create(&args[1..]),
        Some("get") => get(&args[1..]),
        Some("apply") => apply(&args[1..]),
        Some("validate") if args.len() == 2 => validate(&args[1]),
        Some("mcp") => mcp(&args[1..]),
        _ => Err(CliError::Usage("use --help for authoring commands")),
    }
}

fn mcp(args: &[String]) -> Result<String, CliError> {
    let [path] = args else {
        return Err(CliError::Usage("mcp <file.cr>"));
    };
    let server = McpServer::new();
    let mut host = FileHost::new(path);
    oc_mcp::serve_stdio(&server, &mut host).map_err(|source| CliError::McpStdio { source })?;
    Ok(String::new())
}

fn create(args: &[String]) -> Result<String, CliError> {
    let (stage_path, output, force) = match args {
        [stage_flag, stage, output_flag, output]
            if stage_flag == "--stage" && output_flag == "-o" =>
        {
            (stage, output, false)
        }
        [stage_flag, stage, output_flag, output, force]
            if stage_flag == "--stage" && output_flag == "-o" && force == "--force" =>
        {
            (stage, output, true)
        }
        _ => {
            return Err(CliError::Usage(
                "create --stage <stage.json> -o <file.cr> [--force]",
            ))
        }
    };
    if !force && Path::new(output).exists() {
        return Err(CliError::Usage("target exists; pass --force to replace it"));
    }
    let stage: Stage = read_json(stage_path, "read stage JSON")?;
    let bytes = CourseTools::new().course_create(stage)?.apply()?.save()?;
    atomic_write(output, &bytes)?;
    Ok(serde_json::json!({ "path": output, "revision": 1 }).to_string())
}

fn get(args: &[String]) -> Result<String, CliError> {
    let Some(path) = args.first() else {
        return Err(CliError::Usage(
            "get <file.cr> --outline|--stage|--scene <id>",
        ));
    };
    let request = match args.get(1).map(String::as_str) {
        Some("--outline") if args.len() == 2 => CourseGetRequest::Outline,
        Some("--stage") if args.len() == 2 => CourseGetRequest::Stage,
        Some("--scene") => CourseGetRequest::Scenes(parse_scene_ids(&args[1..])?),
        _ => {
            return Err(CliError::Usage(
                "get <file.cr> --outline|--stage|--scene <id>",
            ))
        }
    };
    let container = load(path)?;
    let result = CourseTools::new().course_get(&container, request)?;
    serde_json::to_string(&result).map_err(|source| CliError::Json {
        path: "course_get result".into(),
        source,
    })
}

fn apply(args: &[String]) -> Result<String, CliError> {
    let (path, operations_path) = match args {
        [path, flag, operations] if flag == "--operations" => (path, operations),
        _ => {
            return Err(CliError::Usage(
                "apply <file.cr> --operations <operations.json>",
            ))
        }
    };
    let operations: Vec<CourseOperation> = read_json(operations_path, "read operations JSON")?;
    let container = load(path)?;
    let affected: Vec<String> = operations
        .iter()
        .map(|operation| match operation {
            CourseOperation::AddScene { scene } => scene.id.clone(),
            CourseOperation::ReplaceScene { scene_id, .. } => scene_id.clone(),
        })
        .collect();
    let updated = CourseTools::new()
        .course_apply(&container, operations)?
        .apply()?;
    let revision = updated.manifest().revision;
    atomic_write(path, &updated.save()?)?;
    Ok(serde_json::json!({
        "path": path,
        "revision": revision,
        "affectedSceneIds": affected,
    })
    .to_string())
}

fn validate(path: &str) -> Result<String, CliError> {
    let container = load(path)?;
    let result = CourseTools::new().course_validate(&container)?;
    serde_json::to_string(&result).map_err(|source| CliError::Json {
        path: "course_validate result".into(),
        source,
    })
}

fn load(path: &str) -> Result<Container, CliError> {
    Ok(Container::load(&read_file(path, "read course file")?)?)
}

fn read_json<T: serde::de::DeserializeOwned>(
    path: &str,
    action: &'static str,
) -> Result<T, CliError> {
    serde_json::from_slice(&read_file(path, action)?).map_err(|source| CliError::Json {
        path: path.into(),
        source,
    })
}

fn read_file(path: &str, action: &'static str) -> Result<Vec<u8>, CliError> {
    fs::read(path).map_err(|source| file_error(action, Path::new(path), source))
}

fn parse_scene_ids(args: &[String]) -> Result<Vec<String>, CliError> {
    if args.len() < 2 || !args.len().is_multiple_of(2) {
        return Err(CliError::Usage("each --scene needs an id"));
    }
    let mut ids = Vec::with_capacity(args.len() / 2);
    for pair in args.chunks_exact(2) {
        if pair[0] != "--scene" || pair[1].trim().is_empty() {
            return Err(CliError::Usage("each --scene needs an id"));
        }
        ids.push(pair[1].clone());
    }
    Ok(ids)
}

fn atomic_write(path: &str, bytes: &[u8]) -> Result<(), CliError> {
    let target = Path::new(path);
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let temp = parent.join(format!(
        ".{}.tmp",
        target
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("opencourse")
    ));
    fs::write(&temp, bytes)
        .map_err(|source| file_error("write temporary course file for", target, source))?;
    if let Err(source) = fs::rename(&temp, target) {
        let _ = fs::remove_file(&temp);
        return Err(file_error("replace course file", target, source));
    }
    Ok(())
}

fn file_error(action: &'static str, path: &Path, source: std::io::Error) -> CliError {
    CliError::Io {
        action,
        path: path.display().to_string(),
        source,
    }
}

fn render_error(error: &CliError) -> String {
    let issues = match error {
        CliError::Course(CourseToolError::InvalidStage { issues })
        | CliError::Course(CourseToolError::InvalidOperations { issues }) => Some(issues),
        _ => None,
    };
    match issues {
        Some(issues) => serde_json::json!({
            "error": error.to_string(),
            "issues": issues,
        })
        .to_string(),
        None => error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::{run, CliError, HELP};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    fn test_dir() -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "opencourse-agent-authoring-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn help_exposes_only_agent_owned_authoring_commands() {
        let help = run(vec!["--help".into()]).unwrap();
        assert_eq!(help, HELP);
        assert!(!help.contains("provider"));
        assert!(!help.contains("regen"));
    }

    #[test]
    fn mcp_subcommand_is_discoverable_without_provider_setup() {
        // The subcommand must be discoverable from --help alone and must
        // never require provider environment variables.
        assert!(HELP.contains("mcp <file.cr>"));
        assert!(!HELP.to_lowercase().contains("key"));
        assert!(matches!(run(vec!["mcp".into()]), Err(CliError::Usage(_))));
    }

    #[test]
    fn missing_command_is_a_stable_usage_error() {
        assert!(matches!(run(vec![]), Err(CliError::Usage(_))));
    }

    #[test]
    fn missing_file_errors_name_the_action_and_path_without_side_effects() {
        let dir = test_dir();
        let missing_stage = dir.join("missing-stage.json");
        let course_path = dir.join("course.cr");
        let error = run(vec![
            "create".into(),
            "--stage".into(),
            missing_stage.display().to_string(),
            "-o".into(),
            course_path.display().to_string(),
        ])
        .unwrap_err();
        assert_file_error(&error, "read stage JSON", &missing_stage);
        assert!(!course_path.exists());

        let stage_path = dir.join("stage.json");
        std::fs::write(
            &stage_path,
            include_str!("../../oc-dsl/tests/fixtures/dsl/stage.json"),
        )
        .unwrap();
        run(vec![
            "create".into(),
            "--stage".into(),
            stage_path.display().to_string(),
            "-o".into(),
            course_path.display().to_string(),
        ])
        .unwrap();
        let before = std::fs::read(&course_path).unwrap();

        let missing_operations = dir.join("missing-operations.json");
        let error = run(vec![
            "apply".into(),
            course_path.display().to_string(),
            "--operations".into(),
            missing_operations.display().to_string(),
        ])
        .unwrap_err();
        assert_file_error(&error, "read operations JSON", &missing_operations);
        assert_eq!(std::fs::read(&course_path).unwrap(), before);

        let empty_operations = dir.join("empty-operations.json");
        std::fs::write(&empty_operations, "[]").unwrap();
        let missing_course = dir.join("missing-course.cr");
        let error = run(vec![
            "apply".into(),
            missing_course.display().to_string(),
            "--operations".into(),
            empty_operations.display().to_string(),
        ])
        .unwrap_err();
        assert_file_error(&error, "read course file", &missing_course);
        assert!(!missing_course.exists());

        std::fs::remove_dir_all(dir).unwrap();
    }

    fn assert_file_error(error: &CliError, action: &str, path: &std::path::Path) {
        let message = error.to_string();
        assert!(message.contains(action), "missing action in {message:?}");
        assert!(
            message.contains(&path.display().to_string()),
            "missing path in {message:?}"
        );
    }

    #[test]
    fn cli_agent_authoring_create_apply_get_validate_round_trip() {
        let dir = test_dir();
        let stage_path = dir.join("stage.json");
        let operations_path = dir.join("operations.json");
        let course_path = dir.join("course.cr");
        std::fs::write(
            &stage_path,
            include_str!("../../oc-dsl/tests/fixtures/dsl/stage.json"),
        )
        .unwrap();
        let slide = include_str!("../../oc-dsl/tests/fixtures/dsl/scene-slide.json");
        let quiz = include_str!("../../oc-dsl/tests/fixtures/dsl/scene-quiz.json");
        std::fs::write(
            &operations_path,
            format!(
                r#"[{{"op":"add_scene","scene":{slide}}},{{"op":"add_scene","scene":{quiz}}}]"#
            ),
        )
        .unwrap();

        run(vec![
            "create".into(),
            "--stage".into(),
            stage_path.display().to_string(),
            "-o".into(),
            course_path.display().to_string(),
        ])
        .unwrap();
        run(vec![
            "apply".into(),
            course_path.display().to_string(),
            "--operations".into(),
            operations_path.display().to_string(),
        ])
        .unwrap();
        let outline = run(vec![
            "get".into(),
            course_path.display().to_string(),
            "--outline".into(),
        ])
        .unwrap();
        assert!(outline.contains("scene-slide-1"));
        assert!(outline.contains("scene-quiz-1"));
        let validation = run(vec!["validate".into(), course_path.display().to_string()]).unwrap();
        assert!(validation.contains(r#""valid":true"#));

        let container = oc_mcp::Container::load(&std::fs::read(&course_path).unwrap()).unwrap();
        assert!(container.course().unwrap().validate().valid);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn failed_batch_keeps_existing_course_bytes() {
        let dir = test_dir();
        let stage_path = dir.join("stage.json");
        let operations_path = dir.join("bad-operations.json");
        let course_path = dir.join("course.cr");
        std::fs::write(
            &stage_path,
            include_str!("../../oc-dsl/tests/fixtures/dsl/stage.json"),
        )
        .unwrap();
        run(vec![
            "create".into(),
            "--stage".into(),
            stage_path.display().to_string(),
            "-o".into(),
            course_path.display().to_string(),
        ])
        .unwrap();
        let before = std::fs::read(&course_path).unwrap();
        let mut bad: serde_json::Value = serde_json::from_str(include_str!(
            "../../oc-dsl/tests/fixtures/dsl/scene-slide.json"
        ))
        .unwrap();
        bad["stageId"] = "wrong-stage".into();
        std::fs::write(
            &operations_path,
            serde_json::json!([{ "op": "add_scene", "scene": bad }]).to_string(),
        )
        .unwrap();
        let result = run(vec![
            "apply".into(),
            course_path.display().to_string(),
            "--operations".into(),
            operations_path.display().to_string(),
        ]);
        assert!(matches!(
            result,
            Err(CliError::Course(
                oc_mcp::CourseToolError::InvalidOperations { .. }
            ))
        ));
        assert_eq!(std::fs::read(&course_path).unwrap(), before);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
