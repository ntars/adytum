//! Deterministic fuzz smoke test: arbitrary bytes never panic or hang the
//! lexer or parser. CI runs this on every push; longer fuzzing runs nightly.

use adytum_syntax::{lex, parse};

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
    "0x1f",
    "1.5e-3",
    ".5",
    "2i",
    "x",
    "a1",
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
];

fn random_source(rng: &mut Rng) -> String {
    let len = rng.below(64);
    let mut out = String::new();
    for _ in 0..len {
        match rng.below(4) {
            0 => out.push(char::from((rng.next() % 128) as u8)),
            _ => out.push_str(ALPHABET[rng.below(ALPHABET.len())]),
        }
    }
    out
}

#[test]
fn random_sources_never_panic() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..2_000 {
        let source = random_source(&mut rng);
        let lexed = lex(&source);
        assert!(matches!(
            lexed.tokens.last().map(|t| &t.kind),
            Some(adytum_syntax::TokenKind::Eof)
        ));
        let parsed = parse(&source);
        for diagnostic in &parsed.diagnostics {
            assert!(
                diagnostic.offset <= source.len(),
                "diagnostic offset out of range for {source:?}",
            );
        }
    }
}

#[test]
fn arbitrary_bytes_never_panic() {
    let mut rng = Rng(0x1234_5678_9abc_def0);
    for _ in 0..500 {
        let len = rng.below(256);
        let bytes: Vec<u8> = (0..len).map(|_| (rng.next() % 256) as u8).collect();
        let source = String::from_utf8_lossy(&bytes);
        let _ = lex(&source);
        let _ = parse(&source);
    }
}
