//! Hrafnix command-line application.

use clap::{FromArgMatches, error::ErrorKind};
use hrafnix::{
    Action, Cli, build_command, check::run_check, localized_error, new::run_new, selected_language,
    simulate::run_simulate, test::run_test,
};
use std::io::Write;
use std::process::ExitCode;

/// Counting global allocator used when `hotpath-alloc` profiling is enabled.
#[cfg(feature = "hotpath-alloc")]
#[global_allocator]
static GLOBAL_ALLOCATOR: hotpath::CountingAllocator<std::alloc::System> =
    hotpath::CountingAllocator::with(std::alloc::System);

/// Returns whether `hotpath` will write its summary report to stdout on exit.
#[cfg(feature = "hotpath")]
fn hotpath_writes_to_stdout() -> bool {
    if std::env::var_os("HOTPATH_OUTPUT_PATH").is_some() {
        return false;
    }
    !std::env::var("HOTPATH_OUTPUT_FORMAT").is_ok_and(|value| value.eq_ignore_ascii_case("none"))
}

fn main() -> ExitCode {
    let language = selected_language();
    let mut command = build_command(language);
    let matches = match command.clone().try_get_matches() {
        Ok(matches) => matches,
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            ) =>
        {
            if error.print().is_err() {
                return ExitCode::FAILURE;
            }
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            eprint!("{}", localized_error(&error, &mut command, language));
            return ExitCode::from(2);
        }
    };
    let cli = match Cli::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(error) => {
            eprint!("{}", localized_error(&error, &mut command, language));
            return ExitCode::from(2);
        }
    };

    #[cfg(feature = "hotpath")]
    if matches!(
        cli.command,
        Some(Action::Simulate(ref args)) if args.print_result_path
    ) && hotpath_writes_to_stdout()
    {
        let diagnostics = hrafnix_message::message_collector::MessageCollector::from(
            hrafnix_message::message::MessageBuilder::new(
                hrafnix_message::message::MessageLevel::Error,
                hrafnix_message::message::MessageCategory::Project,
                "hrafnix_simulate_hotpath_stdout_conflict",
            )
            .build(),
        );
        let mut stderr = std::io::stderr().lock();
        let _ = hrafnix::diagnostics::write_diagnostics(&diagnostics, language, &mut stderr);
        return ExitCode::from(2);
    }

    #[cfg(feature = "hotpath")]
    let _hotpath_guard = hotpath::HotpathGuardBuilder::new("hrafnix").build();

    match cli.command {
        Some(Action::New(args)) => return run_new(&args, language),
        Some(Action::Check(args)) => return run_check(&args, language),
        Some(Action::Simulate(args)) => return run_simulate(&args, language),
        Some(Action::Test(args)) => return run_test(&args, language),
        Some(Action::Format) => {}
        None => {
            if command.print_long_help().is_err() || writeln!(std::io::stdout()).is_err() {
                return ExitCode::FAILURE;
            }
        }
    }

    ExitCode::SUCCESS
}
