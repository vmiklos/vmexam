/*
 * Copyright 2023 Miklos Vajna
 *
 * SPDX-License-Identifier: MIT
 */

//! Tests the tpconv library crate.

use super::*;
use std::str::FromStr as _;

const XRANDR_OUTPUT: &str = "eDP-1 connected primary 1920x1200+0+0 (normal left inverted right x axis y axis) 301mm x 188mm\n";

struct TestContext {
    output: &'static str,
}

impl Context for TestContext {
    fn command_output(&self, command: &str, args: &[&str]) -> anyhow::Result<String> {
        assert_eq!(command, "xrandr");
        assert!(args.is_empty());
        Ok(self.output.to_string())
    }
}

fn test_context() -> TestContext {
    TestContext {
        output: XRANDR_OUTPUT,
    }
}

#[test]
fn test_happy() {
    let args: Vec<String> = vec![
        "".to_string(),
        "2".to_string(),
        "inches".to_string(),
        "in".to_string(),
        "cm".to_string(),
    ];
    let mut buf: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(Vec::new());

    assert_eq!(main(args, &mut buf, &TestContext { output: "" }), 0);

    let buf_vec = buf.into_inner();
    let buf_string = String::from_utf8(buf_vec).unwrap();
    assert_eq!(buf_string, "5.08\n");
}

#[test]
fn test_invalid_float_literal() {
    let args: Vec<String> = vec![
        "".to_string(),
        "x".to_string(),
        "inches".to_string(),
        "in".to_string(),
        "cm".to_string(),
    ];
    let mut buf: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(Vec::new());

    assert_eq!(main(args, &mut buf, &test_context()), 1);
}

#[test]
fn test_error() {
    let args: Vec<String> = vec![
        "".to_string(),
        "2".to_string(),
        "yards".to_string(),
        "in".to_string(),
        "cm".to_string(),
    ];
    let mut buf: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(Vec::new());

    assert_eq!(main(args, &mut buf, &test_context()), 1);

    let buf_vec = buf.into_inner();
    let buf_string = String::from_utf8(buf_vec).unwrap();
    assert_eq!(buf_string, "invalid unit value: yards\n");
}

#[test]
fn test_units() {
    assert_eq!(Unit::from_str("point").unwrap(), Unit::Point);
    assert_eq!(Unit::from_str("twip").unwrap(), Unit::Twip);
    assert_eq!(Unit::from_str("m").unwrap(), Unit::M);
    assert_eq!(Unit::from_str("mm").unwrap(), Unit::Mm);
    assert_eq!(Unit::from_str("mm100").unwrap(), Unit::Mm100);
    assert_eq!(Unit::from_str("emu").unwrap(), Unit::Emu);
    assert_eq!(Unit::from_str("pixel").unwrap(), Unit::Pixel);
    assert_eq!(Unit::from_str("dpixel").unwrap(), Unit::Dpixel);
    assert_eq!(Unit::from_str("dpixels").unwrap(), Unit::Dpixel);
    assert!(Unit::from_str("yard").is_err());
}

#[test]
fn test_unit_clone() {
    let pixel = Unit::from_str("pixel").unwrap();
    assert_eq!(pixel.clone(), Unit::Pixel);
}

#[test]
fn test_unit_debug() {
    let pixel = Unit::from_str("pixel").unwrap();
    let ret = format!("{pixel:?}");
    assert_eq!(ret, "Pixel");
}

#[test]
fn test_dpi() {
    assert_eq!(get_dpi(&test_context()).unwrap(), 162.0);
    assert!(get_dpi(&TestContext { output: "" }).is_err());
    assert!(get_dpi(&TestContext {
        output: "eDP-1 disconnected\n",
    })
    .is_err());
    assert!(get_dpi(&TestContext {
        output: "eDP-1 connected primary\n",
    })
    .is_err());
    assert!(get_dpi(&TestContext {
        output: "eDP-1 connected primary 1abx1200+0+0 301mm x 188mm\n",
    })
    .is_err());
    assert!(get_dpi(&TestContext {
        output: "eDP-1 connected primary 1920x1200+0+0\n",
    })
    .is_err());
    assert!(get_dpi(&TestContext {
        output: "eDP-1 connected primary 1920x1200+0+0 abcmm x 188mm\n",
    })
    .is_err());
}

#[test]
fn test_dpixel_from_inch() {
    let args: Vec<String> = vec![
        "".to_string(),
        "1".to_string(),
        "inch".to_string(),
        "in".to_string(),
        "dpixels".to_string(),
    ];
    let mut buf: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(Vec::new());

    assert_eq!(main(args, &mut buf, &test_context()), 0);

    let buf_vec = buf.into_inner();
    let buf_string = String::from_utf8(buf_vec).unwrap();
    assert_eq!(buf_string, "162\n");
}

#[test]
fn test_dpixel_to_inch() {
    let args: Vec<String> = vec![
        "".to_string(),
        "162".to_string(),
        "dpixels".to_string(),
        "in".to_string(),
        "inch".to_string(),
    ];
    let mut buf: std::io::Cursor<Vec<u8>> = std::io::Cursor::new(Vec::new());

    assert_eq!(main(args, &mut buf, &test_context()), 0);

    let buf_vec = buf.into_inner();
    let buf_string = String::from_utf8(buf_vec).unwrap();
    assert_eq!(buf_string, "1\n");
}
