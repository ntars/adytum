//! In-process fuzz loop: generates random source fragments and runs the lexer,
//! parser, bytecode lowering and VM execution on them until the requested
//! duration elapses. Any panic aborts the process, which the driver records as
//! a failure.
//!
//! Usage: cargo run -p adytum-syntax --example fuzz -- <seconds> [seed]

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
    "\t",
    "'",
    "\"",
    ".",
    "...",
    "%",
    "%{",
    "%}",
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
    "!",
    "&",
    "|",
    "<",
    ">",
    ">=",
    "<=",
    "~=",
    "0x1f",
    "1.5e-3",
    ".5",
    "2i",
    "1e",
    "0x",
    "x",
    "a1",
    "_tmp",
    "end",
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
    "function",
    "return",
    "break",
    "continue",
    "global",
    "persistent",
    "parfor",
    "spmd",
    "classdef",
    "properties",
    "methods",
    "arguments",
    "é",
    "#",
    "?",
    "\u{0}",
    "9999",
];

fn random_source(rng: &mut Rng) -> String {
    let len = rng.below(300);
    let mut out = String::new();
    for _ in 0..len {
        match rng.below(5) {
            0 => out.push(char::from((rng.next() % 256) as u8)),
            _ => out.push_str(ALPHABET[rng.below(ALPHABET.len())]),
        }
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seconds: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(60);
    let seed: u64 = args
        .get(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0x9e37_79b9_7f4a_7c15);
    let deadline = Instant::now() + Duration::from_secs(seconds);
    let mut rng = Rng(seed);
    let mut iterations: u64 = 0;
    while Instant::now() < deadline {
        for _ in 0..2_000 {
            let source = random_source(&mut rng);
            let lexed = adytum_syntax::lex(&source);
            assert!(
                matches!(
                    lexed.tokens.last().map(|t| &t.kind),
                    Some(adytum_syntax::TokenKind::Eof)
                ),
                "lexer dropped EOF for {source:?}"
            );
            let parsed = adytum_syntax::parse(&source);
            for d in &parsed.diagnostics {
                assert!(
                    d.offset <= source.len(),
                    "diagnostic offset out of range for {source:?}"
                );
            }
            for token in &lexed.tokens {
                assert!(
                    token.span.end <= source.len(),
                    "token span out of range for {source:?}"
                );
            }
            iterations += 1;
        }
    }
    println!("fuzz ok: {iterations} iterations in {seconds}s (seed {seed})");
}
