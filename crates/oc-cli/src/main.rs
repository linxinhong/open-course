use oc_mcp::course_tools::CourseTools;
use oc_mcp::{Container, OpenAiCompatibleConfig, OpenAiCompatibleProvider};
use std::{env, fs, process::ExitCode, time::Duration};
use thiserror::Error;
#[derive(Debug, Error)]
enum CliError {
    #[error("opencourse: {0}")]
    Usage(&'static str),
    #[error("opencourse: {0}")]
    Io(#[from] std::io::Error),
    #[error("opencourse: invalid course file")]
    Format(#[from] oc_mcp::FormatError),
    #[error("opencourse: provider configuration is missing or invalid")]
    ProviderConfig,
    #[error("opencourse: course operation failed")]
    Course,
}
fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
fn run(args: Vec<String>) -> Result<(), CliError> {
    match args.first().map(String::as_str) {
        Some("--help") | Some("help") => {
            println!("opencourse create <topic> -o <file.cr> [--force]\nopencourse outline <file.cr>\nopencourse scene regen <file.cr> <scene-id>");
            Ok(())
        }
        Some("outline") if args.len() == 2 => outline(&args[1]),
        Some("create") => create(&args[1..]),
        Some("scene") if args.get(1).map(String::as_str) == Some("regen") && args.len() == 4 => {
            regen(&args[2], &args[3])
        }
        _ => Err(CliError::Usage("use --help for M1 commands")),
    }
}
fn provider() -> Result<CourseTools<OpenAiCompatibleProvider>, CliError> {
    let endpoint =
        env::var("OPENCOURSE_PROVIDER_ENDPOINT").map_err(|_| CliError::ProviderConfig)?;
    let model = env::var("OPENCOURSE_PROVIDER_MODEL").map_err(|_| CliError::ProviderConfig)?;
    let key = env::var("OPENCOURSE_PROVIDER_API_KEY").map_err(|_| CliError::ProviderConfig)?;
    let config =
        OpenAiCompatibleConfig::new(endpoint, model, key, Duration::from_secs(30), 256 * 1024)
            .map_err(|_| CliError::ProviderConfig)?;
    Ok(CourseTools::new(OpenAiCompatibleProvider::production(
        config,
    )))
}
fn create(args: &[String]) -> Result<(), CliError> {
    let (topic, path, force) = match args {
        [topic, flag, path] if flag == "-o" => (topic, path, false),
        [topic, flag, path, force] if flag == "-o" && force == "--force" => (topic, path, true),
        _ => return Err(CliError::Usage("create <topic> -o <file.cr> [--force]")),
    };
    if !force && std::path::Path::new(path).exists() {
        return Err(CliError::Usage("target exists; pass --force to replace it"));
    }
    let bytes = provider()?
        .course_create(topic.clone())
        .map_err(|_| CliError::Course)?
        .apply()
        .map_err(|_| CliError::Course)?
        .save()?;
    atomic_write(path, &bytes)
}
fn outline(path: &str) -> Result<(), CliError> {
    let c = Container::load(&fs::read(path)?)?;
    for s in c.course()?.ordered_scenes() {
        println!("{}\t{}\t{}", s.order, s.id, s.title);
    }
    Ok(())
}
fn regen(path: &str, id: &str) -> Result<(), CliError> {
    let c = Container::load(&fs::read(path)?)?;
    let bytes = provider()?
        .course_scene_regenerate(&c, id, 1)
        .map_err(|_| CliError::Course)?
        .apply()
        .map_err(|_| CliError::Course)?
        .save()?;
    atomic_write(path, &bytes)
}
fn atomic_write(path: &str, bytes: &[u8]) -> Result<(), CliError> {
    let target = std::path::Path::new(path);
    let parent = target.parent().unwrap_or_else(|| std::path::Path::new("."));
    let temp = parent.join(format!(
        ".{}.tmp",
        target
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("opencourse")
    ));
    fs::write(&temp, bytes)?;
    fs::rename(temp, target)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{run, CliError};
    #[test]
    fn missing_command_is_a_stable_usage_error() {
        assert!(matches!(run(vec![]), Err(CliError::Usage(_))));
    }
    #[test]
    fn create_without_provider_config_does_not_create_a_target() {
        let path = std::env::temp_dir().join("opencourse-cli-no-provider.cr");
        let _ = std::fs::remove_file(&path);
        let result = run(vec![
            "create".into(),
            "topic".into(),
            "-o".into(),
            path.display().to_string(),
        ]);
        assert!(matches!(result, Err(CliError::ProviderConfig)));
        assert!(!path.exists());
    }
}
