use std::path::PathBuf;

use clap::Parser;

/// Simple program to emulate a gamepad in linux.
#[derive(Parser, Debug)]
#[command(version, about)]
pub enum CliCommands {
    /// List the mouse and keyboard devices.
    ListDevices,
    /// Emulate a vurtual gamepad.
    Emulate {
        /// Path to the mapping config.
        #[arg(short, long)]
        config: PathBuf,
    },
}
