//! Runtime launch and model-route options shared by both native frontends.

use crate::transport::LaunchConfig;

/// Parsed frontend options.
#[derive(Debug, Clone)]
pub struct Options {
    /// How to launch the runtime.
    pub launch: LaunchConfig,
    /// Provider route sent in `initialize`.
    pub provider: String,
    /// Model sent in `initialize`.
    pub model: String,
    /// Session id prompts are submitted to.
    pub session: String,
    /// Optional adapter reasoning effort.
    pub reasoning_effort: Option<String>,
    /// Optional output-token cap.
    pub max_tokens: Option<u32>,
}

/// Option reference printed by `--help` and on a parse failure.
pub const RUNTIME_USAGE: &str = "\
  --dsh-home <path>          Harness home (default: $DSH_HOME)
  --dsh-bin <path>           Runtime executable (default: dsh)
  --dsh-arg <arg>            Extra runtime argument; repeatable
  --cwd <path>               Workspace directory (default: current directory)
  --provider <id>            Provider route (default: deepseek-official)
  --model <id>               Model (default: deepseek-v4-flash)
  --reasoning-effort <id>    Adapter reasoning effort
  --max-tokens <n>           Output-token cap
  --session <id>             Session id (default: main)";

/// Set by `--help` so a frontend can exit successfully after printing usage.
#[derive(Debug)]
pub enum ParseOutcome {
    /// Options are usable.
    Run(Options),
    /// Usage was requested.
    Help,
}

/// Parse frontend arguments; the iterator must not include the program name.
pub fn parse(arguments: impl Iterator<Item = String>) -> Result<ParseOutcome, String> {
    let mut dsh_home = std::env::var("DSH_HOME").ok();
    let mut dsh_bin = "dsh".to_string();
    let mut dsh_args: Vec<String> = Vec::new();
    let mut cwd = None;
    let mut provider = "deepseek-official".to_string();
    let mut model = "deepseek-v4-flash".to_string();
    let mut session = "main".to_string();
    let mut reasoning_effort = None;
    let mut max_tokens = None;

    let mut arguments = arguments.peekable();
    while let Some(flag) = arguments.next() {
        let mut value = || {
            arguments
                .next()
                .ok_or_else(|| format!("{flag} needs a value"))
        };
        match flag.as_str() {
            "--help" | "-h" => return Ok(ParseOutcome::Help),
            "--dsh-home" => dsh_home = Some(value()?),
            "--dsh-bin" => dsh_bin = value()?,
            "--dsh-arg" => dsh_args.push(value()?),
            "--cwd" => cwd = Some(value()?),
            "--provider" => provider = value()?,
            "--model" => model = value()?,
            "--session" => session = value()?,
            "--reasoning-effort" => reasoning_effort = Some(value()?),
            "--max-tokens" => {
                max_tokens = Some(
                    value()?
                        .parse()
                        .map_err(|_| "--max-tokens needs a positive number")?,
                )
            }
            other => return Err(format!("unknown option {other}")),
        }
    }
    let dsh_home = dsh_home.ok_or("set DSH_HOME or pass --dsh-home")?;
    // `--dsh-arg` carries the runtime's own arguments, which may start with an
    // interpreter script path; the profile flags belong after them.
    dsh_args.push("--profile".into());
    dsh_args.push("sdk".into());
    Ok(ParseOutcome::Run(Options {
        launch: LaunchConfig {
            program: dsh_bin,
            args: dsh_args,
            env: vec![("DSH_HOME".into(), dsh_home)],
            cwd,
        },
        provider,
        model,
        session,
        reasoning_effort,
        max_tokens,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn unknown_option_is_rejected() {
        let error = parse(args(&["--nope"]).into_iter()).expect_err("unknown flag");
        assert!(error.contains("--nope"));
    }

    #[test]
    fn route_and_runtime_arguments_are_parsed() {
        let parsed = parse(
            args(&[
                "--dsh-home",
                "/tmp/home",
                "--dsh-bin",
                "node",
                "--dsh-arg",
                "dsh.js",
                "--model",
                "deepseek-v4-pro",
            ])
            .into_iter(),
        )
        .expect("parse");
        let ParseOutcome::Run(options) = parsed else {
            panic!("expected runnable options");
        };
        assert_eq!(options.launch.program, "node");
        assert_eq!(options.launch.args, ["dsh.js", "--profile", "sdk"]);
        assert_eq!(options.model, "deepseek-v4-pro");
        assert_eq!(options.launch.env[0].0, "DSH_HOME");
    }
}
