/*
 * Copyright 2023 Miklos Vajna
 *
 * SPDX-License-Identifier: MIT
 */

//! Commandline interface to tpconv.

#![deny(warnings)]
#![warn(clippy::all)]
#![warn(missing_docs)]

use anyhow::Context as _;

struct StdContext {}

impl tpconv::Context for StdContext {
    fn command_output(&self, command: &str, args: &[&str]) -> anyhow::Result<String> {
        let output = std::process::Command::new(command).args(args).output()?;
        String::from_utf8(output.stdout).context("from_utf8() failed")
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    std::process::exit(tpconv::main(args, &mut std::io::stdout(), &StdContext {}))
}
