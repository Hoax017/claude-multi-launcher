//! Command-line grammar of `claude-launcher`.

/// What the user asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliCommand {
    /// No argument: the interactive menu.
    Interactive,
    Help,
    Version,
    List { json: bool },
    /// Start Claude Code with a profile; `claude_args` come after `--`.
    Start { profile: String, claude_args: Vec<String> },
    Path(PathAction),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathAction {
    Install,
    Uninstall,
    Status,
}

/// Usage errors (exit code 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArgError {
    MissingProfileName,
    UnknownCommand(String),
    UnknownOption(String),
    UnexpectedArgument(String),
}

fn is_help(arg: &str) -> bool {
    matches!(arg, "-h" | "--help")
}

/// Parses the arguments that follow the program name.
pub fn parse_args<I, S>(args: I) -> Result<CliCommand, ArgError>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let args: Vec<String> = args.into_iter().map(Into::into).collect();
    let Some((first, rest)) = args.split_first() else {
        return Ok(CliCommand::Interactive);
    };
    match first.as_str() {
        "-h" | "--help" | "help" => Ok(CliCommand::Help),
        "-V" | "--version" | "version" => Ok(CliCommand::Version),
        "list" | "ls" => parse_list(rest),
        "start" | "run" => parse_start(rest),
        "path" => parse_path(rest),
        other if other.starts_with('-') => Err(ArgError::UnknownOption(other.to_string())),
        other => Err(ArgError::UnknownCommand(other.to_string())),
    }
}

fn parse_list(rest: &[String]) -> Result<CliCommand, ArgError> {
    let mut json = false;
    for arg in rest {
        match arg.as_str() {
            "--json" => json = true,
            a if is_help(a) => return Ok(CliCommand::Help),
            a if a.starts_with('-') => return Err(ArgError::UnknownOption(a.to_string())),
            a => return Err(ArgError::UnexpectedArgument(a.to_string())),
        }
    }
    Ok(CliCommand::List { json })
}

/// `start <name words...> [-- <claude args...>]`. A name with spaces may be
/// quoted or typed as several words.
fn parse_start(rest: &[String]) -> Result<CliCommand, ArgError> {
    let split = rest.iter().position(|a| a == "--");
    let (name_parts, claude_args) = match split {
        Some(i) => (&rest[..i], rest[i + 1..].to_vec()),
        None => (rest, Vec::new()),
    };
    for part in name_parts {
        if is_help(part) {
            return Ok(CliCommand::Help);
        }
        if part.starts_with('-') {
            return Err(ArgError::UnknownOption(part.clone()));
        }
    }
    let profile = name_parts
        .iter()
        .flat_map(|p| p.split_whitespace())
        .collect::<Vec<_>>()
        .join(" ");
    if profile.is_empty() {
        return Err(ArgError::MissingProfileName);
    }
    Ok(CliCommand::Start {
        profile,
        claude_args,
    })
}

fn parse_path(rest: &[String]) -> Result<CliCommand, ArgError> {
    let action = match rest.first().map(String::as_str) {
        None | Some("status") => PathAction::Status,
        Some("install" | "add") => PathAction::Install,
        Some("uninstall" | "remove") => PathAction::Uninstall,
        Some(a) if is_help(a) => return Ok(CliCommand::Help),
        Some(a) => return Err(ArgError::UnexpectedArgument(a.to_string())),
    };
    if let Some(extra) = rest.get(1) {
        return Err(ArgError::UnexpectedArgument(extra.clone()));
    }
    Ok(CliCommand::Path(action))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<CliCommand, ArgError> {
        parse_args(args.iter().copied())
    }

    fn start(profile: &str, claude_args: &[&str]) -> CliCommand {
        CliCommand::Start {
            profile: profile.to_string(),
            claude_args: claude_args.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn no_argument_opens_the_menu() {
        assert_eq!(parse(&[]), Ok(CliCommand::Interactive));
    }

    #[test]
    fn help_and_version() {
        for a in ["-h", "--help", "help"] {
            assert_eq!(parse(&[a]), Ok(CliCommand::Help));
        }
        for a in ["-V", "--version", "version"] {
            assert_eq!(parse(&[a]), Ok(CliCommand::Version));
        }
        assert_eq!(parse(&["start", "--help"]), Ok(CliCommand::Help));
        assert_eq!(parse(&["list", "-h"]), Ok(CliCommand::Help));
    }

    #[test]
    fn list_with_and_without_json() {
        assert_eq!(parse(&["list"]), Ok(CliCommand::List { json: false }));
        assert_eq!(parse(&["ls", "--json"]), Ok(CliCommand::List { json: true }));
        assert_eq!(
            parse(&["list", "--yaml"]),
            Err(ArgError::UnknownOption("--yaml".into()))
        );
        assert_eq!(
            parse(&["list", "work"]),
            Err(ArgError::UnexpectedArgument("work".into()))
        );
    }

    #[test]
    fn start_takes_one_or_several_words() {
        assert_eq!(parse(&["start", "work"]), Ok(start("work", &[])));
        // Quoted by the shell: one argument with a space.
        assert_eq!(parse(&["start", "Compte Perso"]), Ok(start("Compte Perso", &[])));
        // Unquoted: several arguments joined with single spaces.
        assert_eq!(parse(&["start", "Compte", "Perso"]), Ok(start("Compte Perso", &[])));
        assert_eq!(parse(&["start", "  Compte   Perso "]), Ok(start("Compte Perso", &[])));
    }

    #[test]
    fn start_passes_arguments_after_double_dash() {
        assert_eq!(
            parse(&["start", "work", "--", "--resume", "-p", "hi there"]),
            Ok(start("work", &["--resume", "-p", "hi there"]))
        );
        assert_eq!(parse(&["start", "work", "--"]), Ok(start("work", &[])));
    }

    #[test]
    fn start_errors() {
        assert_eq!(parse(&["start"]), Err(ArgError::MissingProfileName));
        assert_eq!(parse(&["start", "--", "--resume"]), Err(ArgError::MissingProfileName));
        assert_eq!(parse(&["start", "  "]), Err(ArgError::MissingProfileName));
        assert_eq!(
            parse(&["start", "work", "--resume"]),
            Err(ArgError::UnknownOption("--resume".into()))
        );
    }

    #[test]
    fn unknown_command_or_option() {
        assert_eq!(parse(&["lunch"]), Err(ArgError::UnknownCommand("lunch".into())));
        assert_eq!(parse(&["--json"]), Err(ArgError::UnknownOption("--json".into())));
    }

    #[test]
    fn path_actions() {
        assert_eq!(parse(&["path"]), Ok(CliCommand::Path(PathAction::Status)));
        assert_eq!(parse(&["path", "status"]), Ok(CliCommand::Path(PathAction::Status)));
        assert_eq!(parse(&["path", "install"]), Ok(CliCommand::Path(PathAction::Install)));
        assert_eq!(parse(&["path", "add"]), Ok(CliCommand::Path(PathAction::Install)));
        assert_eq!(parse(&["path", "uninstall"]), Ok(CliCommand::Path(PathAction::Uninstall)));
        assert_eq!(
            parse(&["path", "nuke"]),
            Err(ArgError::UnexpectedArgument("nuke".into()))
        );
        assert_eq!(
            parse(&["path", "install", "now"]),
            Err(ArgError::UnexpectedArgument("now".into()))
        );
    }
}
