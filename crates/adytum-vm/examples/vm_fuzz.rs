//! Lowering + VM fuzz loop: parses random source fragments, lowers them to
//! bytecode and executes them with a bounded instruction budget, catching
//! runtime errors. Any panic aborts (failure). Complements the lexer/parser
//! fuzz example in `adytum-syntax`.
//!
//! Usage: cargo run -p adytum-vm --example vm_fuzz -- <seconds> [seed]

use std::time::{Duration, Instant};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }
}

const ALPHABET: &[&str] = &[
    "(",
    ")",
    "[",
    "]",
    "{",
    "}",
    ",",
    ";",
    "\n",
    " ",
    "'",
    "\"",
    ".",
    "...",
    "%",
    "=",
    "==",
    "+",
    "-",
    "*",
    "/",
    "\\",
    "^",
    ":",
    "@",
    "&&",
    "||",
    "~",
    "&",
    "|",
    "<",
    ">",
    "<=",
    ">=",
    "~=",
    "0",
    "1",
    "2",
    ".5",
    "2i",
    "x",
    "y",
    "k",
    "if",
    "else",
    "elseif",
    "for",
    "while",
    "switch",
    "case",
    "otherwise",
    "try",
    "catch",
    "end",
    "function",
    "return",
    "break",
    "continue",
    "global",
    "persistent",
    "1:5",
    "zeros(1,2)",
    "ones(2)",
    "'ab'",
];

fn random_source(rng: &mut Rng) -> String {
    let len = rng.below(40);
    let mut out = String::new();
    for _ in 0..len {
        out.push_str(ALPHABET[rng.below(ALPHABET.len())]);
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seconds: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(60);
    let seed: u64 = args
        .get(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0xabcdef12_34567890);
    let deadline = Instant::now() + Duration::from_secs(seconds);
    let mut rng = Rng(seed);
    let mut executed: u64 = 0;
    let mut ok: u64 = 0;
    while Instant::now() < deadline {
        for _ in 0..50 {
            let source = random_source(&mut rng);
            let _ = adytum_vm::eval_capture_bounded(&source, "fuzz", "x", 20_000);
            if adytum_vm::eval_bounded(&source, 20_000).is_ok() {
                ok += 1;
            }
            executed += 1;
        }
    }
    println!(
        "vm_fuzz ok: {executed} programs ({ok} evaluated cleanly) in {seconds}s (seed {seed})"
    );
}
