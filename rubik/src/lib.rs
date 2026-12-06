/*
 * Copyright 2024 Miklos Vajna
 *
 * SPDX-License-Identifier: MIT
 */

#![deny(warnings)]
#![warn(clippy::all)]
#![warn(missing_docs)]

//! Library, related to <https://en.wikipedia.org/wiki/Rubik%27s_Cube>.

use rand::RngExt;

fn pick_side(index: u8, lang: &str, megaminx: bool, pyraminx: bool) -> String {
    if pyraminx {
        match index {
            1 => "U",
            2 => "R",
            3 => "L",
            4 => "u",
            5 => "r",
            6 => "l",
            _ => {
                unreachable!();
            }
        }
        .to_string()
    } else if lang == "hu" {
        match index {
            1 => "S",
            2 => "T",
            3 => "K",
            4 => "N",
            5 => "F",
            6 => "L",
            _ => {
                unreachable!();
            }
        }
        .to_string()
    } else if megaminx {
        match index {
            1 => "R",
            2 => "D",
            3 => "U",
            _ => {
                unreachable!();
            }
        }
        .to_string()
    } else {
        match index {
            1 => "F",
            2 => "B",
            3 => "R",
            4 => "L",
            5 => "U",
            6 => "D",
            _ => {
                unreachable!();
            }
        }
        .to_string()
    }
}

/// Produces a scramble, i.e. rotate the cube in 24 random steps.
///
/// * `wide` - allow wide turns, useful for 4x4, not relevant for 3x3.
/// * `megaminx` - allow megaminx turns, 3 sides and 2 kind of turns
/// * `pyraminx` - allow pyraminx turns, 3 sides and 3 tips, 2 kind of turns
pub fn shuffle(lang: &str, wide: bool, megaminx: bool, pyraminx: bool) -> anyhow::Result<String> {
    Ok(shuffle_with_rng(
        &mut rand::rng(),
        lang,
        wide,
        megaminx,
        pyraminx,
    ))
}

/// Produces a scramble, using the provided RNG.
///
/// Useful when a reproducible output is wanted, e.g. for testing.
pub fn shuffle_with_rng(
    rng: &mut impl rand::Rng,
    lang: &str,
    wide: bool,
    megaminx: bool,
    pyraminx: bool,
) -> String {
    let mut ret: Vec<String> = Vec::new();
    let mut prev_side = "".to_string();
    let steps = if megaminx { 49 } else { 25 };
    for step in 1..steps {
        let mut side;
        loop {
            // Randomly pick one side of the cube.
            let sides = if megaminx { 4 } else { 7 };
            side = pick_side(rng.random_range(1..sides), lang, megaminx, pyraminx);
            if side != prev_side {
                break;
            }
            // Side would be the same as the previous, try again.
        }
        prev_side = side.to_string();
        // Wide turn?
        let wide = if wide {
            match rng.random_range(1..4) {
                1 => "",
                2 => "w",
                3 => {
                    side = side.to_lowercase();
                    ""
                }
                _ => {
                    unreachable!();
                }
            }
        } else {
            ""
        };
        // Randomly pick a direction.
        let direction = if megaminx {
            match rng.random_range(1..3) {
                1 => {
                    if side == "U" {
                        ""
                    } else {
                        "++"
                    }
                }
                2 => {
                    if side == "U" {
                        "'"
                    } else {
                        "--"
                    }
                }
                _ => {
                    unreachable!();
                }
            }
            .to_string()
        } else if pyraminx {
            match rng.random_range(1..3) {
                1 => "",
                2 => "'",
                _ => {
                    unreachable!();
                }
            }
            .to_string()
        } else {
            match rng.random_range(1..4) {
                1 => "",
                2 => "'",
                3 => "2",
                _ => {
                    unreachable!();
                }
            }
            .to_string()
        };
        let turn = format!("{side}{wide}{direction}");
        ret.push(format!("{turn: <4}"));
        if step % 4 == 0 {
            ret.push(" ".to_string());
        }
        if step % 12 == 0 {
            ret.push("\n".into());
        }
    }
    ret.join("")
}
