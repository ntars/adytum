//! MAT reader fuzz loop: feeds random byte buffers (some with a valid MAT
//! header prefix) to `adytum_mat::read_bytes` until the duration elapses.
//! A panic is a failure; every error is acceptable.
//!
//! Usage: cargo run -p adytum-mat --example mat_fuzz -- <seconds> [seed]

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
    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next() % n as u64) as usize
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seconds: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(30);
    let seed: u64 = args
        .get(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0x1234_5678_9abc_def0);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(seconds);
    let mut rng = Rng(seed);
    let mut iterations = 0u64;
    // A valid header prefix makes the fuzzer reach the element parser.
    let mut header = vec![b' '; 128];
    let sig = b"MATLAB 5.0 MAT-file, fuzz";
    header[..sig.len()].copy_from_slice(sig);
    header[124..128].copy_from_slice(&[0x00, 0x01, b'I', b'M']);
    while std::time::Instant::now() < deadline {
        for _ in 0..1_000 {
            let len = rng.below(512);
            let mut buf: Vec<u8> = Vec::with_capacity(128 + len);
            if rng.below(3) != 0 {
                buf.extend_from_slice(&header);
            }
            for _ in 0..len {
                buf.push((rng.next() & 0xFF) as u8);
            }
            let _ = adytum_mat::read_bytes(&buf);
            iterations += 1;
        }
    }
    println!("mat_fuzz ok: {iterations} inputs in {seconds}s (seed {seed})");
}
