//! Minimal command-line interface for the Clickteam Fusion 2 5 Developer helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Clickteam Fusion 2 5 Developer v3.4.17 - Windows helper\n\
     \n\
     USAGE:\n\
         clickteam-fusion-2-5-developer-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Clickteam Fusion 2 5 Developer\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Clickteam Fusion 2 5 Developer and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
