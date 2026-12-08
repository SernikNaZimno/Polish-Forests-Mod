//! Shared helpers of the golden tests: reading the files written by `rust/golden/java/golden/GoldenDump.java`.
#![allow(dead_code)]

use std::path::PathBuf;

pub fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden").join(name)
}

/// Lines of a golden file without comments; `None` when the file is missing (the test then says how to make it).
pub fn lines(name: &str) -> Option<Vec<String>> {
    let p = golden_path(name);
    let text = std::fs::read_to_string(&p).ok()?;
    Some(text.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(str::to_owned).collect())
}

pub fn require(name: &str) -> Vec<String> {
    lines(name).unwrap_or_else(|| panic!("golden file {name} is missing: run `bash rust/golden/regen.sh`"))
}

/// Tokens of a line with typed readers; Java's `Double.toString` output parses back to the same bits.
pub struct Fields<'a> {
    it: std::str::SplitWhitespace<'a>,
}

impl<'a> Fields<'a> {
    pub fn new(line: &'a str) -> Self {
        Fields { it: line.split_whitespace() }
    }

    pub fn word(&mut self) -> &'a str {
        self.it.next().expect("golden line too short")
    }

    pub fn f(&mut self) -> f64 {
        let w = self.word();
        w.parse::<f64>().unwrap_or_else(|_| panic!("bad double {w}"))
    }

    pub fn i(&mut self) -> i32 {
        self.word().parse().unwrap()
    }

    pub fn l(&mut self) -> i64 {
        self.word().parse().unwrap()
    }

    pub fn u(&mut self) -> usize {
        self.word().parse().unwrap()
    }

    pub fn b(&mut self) -> bool {
        self.i() != 0
    }

    pub fn rest(&mut self) -> String {
        self.it.clone().collect::<Vec<_>>().join(" ")
    }
}

/// Equal bits, or both NaN.
pub fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}
