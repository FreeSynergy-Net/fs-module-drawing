//! Helpers of the tests: a reading under a time limit, and what a proposal made.

#![allow(dead_code)]

pub mod tree;

use std::sync::mpsc;
use std::time::Duration;

use fs_format_svg::SvgFormat;
use fs_kernel_formats::{CheckedName as _, KindKey};
use fs_kernel_interfaces::object::{Format, FormatProblem, ReadLimits, Reading};

/// Reads `bytes` as a drawing, ending the test if it takes longer than 60 seconds (a hang is a failure).
pub fn read(bytes: Vec<u8>) -> Result<Reading, FormatProblem> {
    read_under(bytes, ReadLimits::new(u64::MAX, usize::MAX))
}

pub fn read_under(bytes: Vec<u8>, limits: ReadLimits) -> Result<Reading, FormatProblem> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let kind = KindKey::parse("drawing").unwrap();
        let _ = tx.send(SvgFormat::standard().read(&mut bytes.as_slice(), &kind, limits));
    });
    rx.recv_timeout(Duration::from_secs(60))
        .expect("the reading ended in time")
}

pub fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!(
        "{}/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

/// Everything a reading made, as one text (to look for what must never be in it).
pub fn made_text(reading: &Reading) -> String {
    reading
        .made
        .iter()
        .flat_map(|m| m.values.iter().map(|v| format!("{}={}", v.path, v.text)))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn left_out_names(reading: &Reading) -> Vec<String> {
    reading.left_out.iter().map(|l| l.what.clone()).collect()
}

pub fn shapes(reading: &Reading) -> usize {
    reading.made.len().saturating_sub(1)
}

pub fn refused(result: &Result<Reading, FormatProblem>) -> bool {
    matches!(
        result,
        Err(FormatProblem::TooLarge | FormatProblem::Broken(_) | FormatProblem::NotThisFormat)
    )
}
