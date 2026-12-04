//! `claude-launcher`: terminal command that starts Claude Code (CLI) with a
//! Claude Launcher profile in the current terminal. A console program on
//! every OS, separate from the app (see `claude_multi_launcher_lib::cli`).

fn main() {
    std::process::exit(claude_multi_launcher_lib::cli::main());
}
