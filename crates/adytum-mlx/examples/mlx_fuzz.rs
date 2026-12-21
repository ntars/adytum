//! MLX reader fuzz loop: writes random bytes to a temp file and calls
//! `adytum_mlx::read_mlx` until the duration elapses. Panics are failures;
//! errors are expected for malformed zips.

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
        .unwrap_or(0xfeed_face_cafe_1234);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(seconds);
    let mut rng = Rng(seed);
    let path = std::env::temp_dir().join(format!("adytum_mlx_fuzz_{}.mlx", std::process::id()));
    let mut iterations = 0u64;
    while std::time::Instant::now() < deadline {
        for _ in 0..200 {
            let len = rng.below(256);
            let bytes: Vec<u8> = (0..len).map(|_| (rng.next() & 0xFF) as u8).collect();
            if std::fs::write(&path, &bytes).is_ok() {
                let _ = adytum_mlx::read_mlx(&path);
                iterations += 1;
            }
        }
    }
    let _ = std::fs::remove_file(&path);
    println!("mlx_fuzz ok: {iterations} inputs in {seconds}s (seed {seed})");
}
