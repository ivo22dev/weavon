//! The jobs of the corpus index: the commands `index`, `grep` and `read`,
//! and the modes `build DIR --to vault`, `inspect DIR --citations` and
//! `extract --schema` of other commands. A program without the `index`
//! feature has the command words, and each job gives one error line.

#[cfg(feature = "index")]
mod corpus;
#[cfg(feature = "index")]
mod find;
#[cfg(feature = "index")]
mod outputs;

use weavon::Result;

use super::Subcommand;

/// A job of the index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Index,
    Grep,
    Read,
    Vault,
    Citations,
    Schema,
}

impl Mode {
    /// The command line that starts the job, for messages.
    #[cfg(not(feature = "index"))]
    fn command(self) -> &'static str {
        match self {
            Mode::Index => "weavon index",
            Mode::Grep => "weavon grep",
            Mode::Read => "weavon read",
            Mode::Vault => "weavon build --to vault",
            Mode::Citations => "weavon inspect --citations",
            Mode::Schema => "weavon extract --schema",
        }
    }
}

/// Returns the summary of a command of the index.
pub(super) fn summary(command: Subcommand) -> Option<&'static str> {
    Some(match command {
        Subcommand::Index => "Build or update the search index of a folder",
        Subcommand::Grep => "Find the documents and blocks that hold words",
        Subcommand::Read => "Read a document or one part of it in a token limit",
        _ => return None,
    })
}

/// Tells if this program can run `command`. Without the `index` feature,
/// the commands of the index give only an error.
pub(super) fn built(command: Subcommand) -> bool {
    cfg!(feature = "index") || summary(command).is_none()
}

/// Returns the job of the index that an option of `build`, `inspect` or
/// `extract` asks for.
pub(super) fn option_mode(command: Subcommand, arguments: &[String]) -> Option<Mode> {
    let mut options = arguments.iter().take_while(|arg| *arg != "--");
    match command {
        Subcommand::Build => asks_for_vault(options).then_some(Mode::Vault),
        Subcommand::Inspect => options
            .any(|arg| arg == "--citations")
            .then_some(Mode::Citations),
        Subcommand::Extract => options
            .any(|arg| arg == "--schema" || arg.starts_with("--schema="))
            .then_some(Mode::Schema),
        _ => None,
    }
}

fn asks_for_vault<'a>(mut options: impl Iterator<Item = &'a String>) -> bool {
    while let Some(arg) = options.next() {
        let format = match arg.as_str() {
            "-t" | "--to" => options.next().map(String::as_str),
            arg if arg.starts_with("--") => arg.strip_prefix("--to="),
            arg => arg.strip_prefix("-t"),
        };
        if format == Some("vault") {
            return true;
        }
    }
    false
}

/// Runs a job of the index and returns the exit code.
///
/// # Errors
///
/// A bad option, a read or write error, or an error of the index.
pub(super) fn run(mode: Mode, arguments: &[String]) -> Result<i32> {
    #[cfg(feature = "index")]
    return match mode {
        Mode::Index => find::index(arguments),
        Mode::Grep => find::grep(arguments),
        Mode::Read => find::read(arguments),
        Mode::Vault => outputs::vault(arguments),
        Mode::Citations => outputs::citations(arguments),
        Mode::Schema => outputs::schema(arguments),
    };
    #[cfg(not(feature = "index"))]
    {
        let _ = arguments;
        Err(crate::opt_err_fmt(format_args!(
            "{} needs the `index` feature, and this weavon program has no `index` feature.\nBuild weavon with `cargo install weavon-cli --features index`.",
            mode.command()
        )))
    }
}

/// Returns the help text of a job of the index.
pub(super) fn usage(mode: Mode) -> &'static str {
    #[cfg(feature = "index")]
    return find::usage(mode);
    #[cfg(not(feature = "index"))]
    {
        let _ = mode;
        "This weavon program has no `index` feature.\nBuild weavon with `cargo install weavon-cli --features index`.\n"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn only_the_vault_format_of_build_is_a_job_of_the_index() {
        for line in [
            "docs --to vault",
            "docs --to=vault",
            "docs -t vault",
            "docs -tvault",
            "-t vault docs",
        ] {
            assert_eq!(
                option_mode(Subcommand::Build, &words(line)),
                Some(Mode::Vault),
                "{line}"
            );
        }
        for line in ["docs --to html", "docs --toc", "-- --to vault", "vault"] {
            assert_eq!(option_mode(Subcommand::Build, &words(line)), None, "{line}");
        }
    }

    #[test]
    fn citations_and_schema_are_jobs_of_their_commands_only() {
        let citations = words("docs --citations");
        let schema = words("--schema=s.json a.md");
        assert_eq!(
            option_mode(Subcommand::Inspect, &citations),
            Some(Mode::Citations)
        );
        assert_eq!(
            option_mode(Subcommand::Extract, &schema),
            Some(Mode::Schema)
        );
        assert_eq!(option_mode(Subcommand::Extract, &citations), None);
        assert_eq!(option_mode(Subcommand::Inspect, &words("a.md")), None);
        assert_eq!(
            option_mode(Subcommand::Inspect, &words("-- --citations")),
            None
        );
    }
}
