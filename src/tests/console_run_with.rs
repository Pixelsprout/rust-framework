//! Tests of `run_with`, which take the command from its arguments, not the process.

use std::io;
use std::process::{Command as Process, ExitCode};

use crate::Application;
use crate::config::Env;
use crate::console::{Console, clap};

#[derive(clap::Parser)]
#[command(name = "probe")]
struct ProbeCommand {
    #[arg(long)]
    fail: bool,
}

#[crate::console::command]
impl ProbeCommand {
    async fn handle(self, _console: &mut Console) -> crate::Result<()> {
        if self.fail {
            return Err(io::Error::other("probe failed").into());
        }
        Ok(())
    }
}

// `run_with` starts a runtime and exports `.env`, so each case runs in a child process. The
// child's own arguments name the test, not `probe`.
#[test]
fn run_with_child() {
    let Ok(case) = std::env::var("LARAVEL_RUN_WITH_CHILD") else {
        return;
    };
    let mut arguments = vec!["probe".into()];
    if case == "failed" {
        arguments.push("--fail".into());
    }
    let code = Application::configure()
        .replace_env(Env::default())
        .with_commands(|commands, _| {
            commands.add::<ProbeCommand>();
        })
        .run_with("child".into(), arguments);
    let expected = if case == "failed" {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    };
    assert_eq!(code, expected);
}

#[test]
fn run_with_runs_the_command_in_its_arguments() {
    for case in ["finished", "failed"] {
        let output = Process::new(std::env::current_exe().unwrap())
            .args(["--exact", "tests::console_run_with::run_with_child", "--nocapture"])
            .env("LARAVEL_RUN_WITH_CHILD", case)
            .output()
            .unwrap();
        assert!(output.status.success(), "{case}: {output:?}");
    }
}
