//! `leaf completion <shell>`: prints the shell completion scripts in
//! `completions/`. They're embedded at build time, so an installed leaf always
//! prints the completions that match it, and package managers such as Homebrew
//! can write them in place with one command.

use std::process::ExitCode;

const HELP: &str = "Print shell completion scripts for leaf.

Usage:
  leaf completion <shell>

Shells:
  fish        leaf completion fish > ~/.config/fish/completions/leaf.fish
  zsh         source <(leaf completion zsh)   (add to ~/.zshrc, after compinit)
  nushell     leaf completion nushell | save -f ($nu.user-autoload-dirs | first | path join leaf.nu)
  powershell  leaf completion powershell | Out-String | Invoke-Expression   (add to $PROFILE)
";

/// A shell leaf has a completion script for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    Fish,
    Zsh,
    Nushell,
    Powershell,
}

impl Shell {
    /// The shell a name means. Takes the names Homebrew's
    /// `generate_completions_from_executable` passes (`fish`, `zsh`, `pwsh`)
    /// as well as the full names.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "fish" => Some(Self::Fish),
            "zsh" => Some(Self::Zsh),
            "nu" | "nushell" => Some(Self::Nushell),
            "pwsh" | "powershell" => Some(Self::Powershell),
            _ => None,
        }
    }

    pub fn script(self) -> &'static str {
        match self {
            Self::Fish => include_str!("../completions/leaf.fish"),
            Self::Zsh => include_str!("../completions/_leaf"),
            Self::Nushell => include_str!("../completions/leaf.nu"),
            Self::Powershell => include_str!("../completions/leaf.ps1"),
        }
    }
}

pub fn command(args: &[String]) -> ExitCode {
    match args {
        [] => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        [flag] if flag == "-h" || flag == "--help" => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        [name] => match Shell::from_name(name) {
            Some(shell) => {
                print!("{}", shell.script());
                ExitCode::SUCCESS
            }
            None => {
                eprintln!(
                    "leaf: leaf has no completions for {name}. Name fish, zsh, nushell or powershell, as in `leaf completion fish`."
                );
                ExitCode::from(2)
            }
        },
        _ => {
            eprintln!("Usage: leaf completion <fish | zsh | nushell | powershell>");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_shell_prints_its_own_script() {
        assert!(Shell::Fish.script().contains("complete -c leaf"));
        assert!(Shell::Zsh.script().starts_with("#compdef leaf"));
        assert!(Shell::Nushell.script().contains("export extern \"leaf\""));
        assert!(
            Shell::Powershell
                .script()
                .contains("Register-ArgumentCompleter")
        );
    }

    #[test]
    fn the_zsh_script_registers_itself_when_sourced() {
        // `source <(leaf completion zsh)` runs the file outside completion, so
        // it has to call compdef; autoloaded from $fpath it runs _leaf instead.
        let script = Shell::Zsh.script();
        assert!(script.contains("compdef _leaf leaf"));
        assert!(script.contains("if [[ $funcstack[1] == _leaf ]]; then"));
    }

    #[test]
    fn homebrew_shell_names_are_understood() {
        assert_eq!(Shell::from_name("fish"), Some(Shell::Fish));
        assert_eq!(Shell::from_name("zsh"), Some(Shell::Zsh));
        assert_eq!(Shell::from_name("pwsh"), Some(Shell::Powershell));
    }

    #[test]
    fn full_shell_names_are_understood() {
        assert_eq!(Shell::from_name("nushell"), Some(Shell::Nushell));
        assert_eq!(Shell::from_name("nu"), Some(Shell::Nushell));
        assert_eq!(Shell::from_name("powershell"), Some(Shell::Powershell));
    }

    #[test]
    fn a_shell_without_a_script_is_refused() {
        assert_eq!(Shell::from_name("bash"), None);
        assert_eq!(Shell::from_name(""), None);
    }

    /// The command words `leaf --help` lists, such as `diff` and `config`.
    fn usage_commands() -> Vec<&'static str> {
        let mut commands: Vec<&str> = crate::USAGE_COMMANDS
            .iter()
            .filter_map(|(_, line)| line.split_whitespace().next())
            .filter(|word| word.chars().all(|c| c.is_ascii_lowercase()))
            .collect();
        commands.dedup();
        commands
    }

    fn fish_offers(script: &str, command: &str) -> bool {
        script.lines().any(|line| {
            line.strip_prefix("complete -c leaf -n __fish_use_subcommand -a ")
                .and_then(|rest| rest.split(" -d ").next())
                .is_some_and(|words| {
                    words
                        .trim_matches('\'')
                        .split(' ')
                        .any(|word| word == command)
                })
        })
    }

    #[test]
    fn every_script_offers_every_command_in_the_usage() {
        let commands = usage_commands();
        assert!(commands.contains(&"diff") && commands.contains(&"config"));
        for command in commands {
            assert!(
                fish_offers(Shell::Fish.script(), command),
                "fish lacks {command}"
            );
            assert!(
                Shell::Zsh.script().contains(&format!("'{command}:")),
                "zsh lacks {command}"
            );
            assert!(
                Shell::Nushell
                    .script()
                    .contains(&format!("extern \"leaf {command}\"")),
                "nushell lacks {command}"
            );
            assert!(
                Shell::Powershell.script().contains(&format!("'{command}'")),
                "powershell lacks {command}"
            );
        }
    }

    #[test]
    fn every_script_offers_the_completion_command() {
        let offers = [
            (Shell::Fish, "-a completion"),
            (Shell::Zsh, "'completion:"),
            (Shell::Nushell, "export extern \"leaf completion\""),
            (Shell::Powershell, "'completion'"),
        ];
        for (shell, offer) in offers {
            assert!(
                shell.script().contains(offer),
                "{shell:?} doesn't complete `leaf completion`"
            );
        }
    }
}
