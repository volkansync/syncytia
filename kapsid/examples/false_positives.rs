//! How often does a random number pass as a real one?
//!
//! Run: cargo run --release -p kapsid --example false_positives

use kapsid::scan;

const SAMPLES: u32 = 10_000_000;

/// SplitMix64 with a fixed seed, so every run gives the same numbers.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn digit(&mut self, from: u64, to: u64) -> char {
        char::from(b'0' + (from + self.next() % (to - from + 1)) as u8)
    }
}

fn measure(name: &str, expected: f64, prefix: &str, first: (u64, u64), len: usize) {
    let mut random = Random(1);
    let mut text = String::new();
    let mut hits = 0;
    for _ in 0..SAMPLES {
        text.clear();
        text.push_str(prefix);
        text.push(random.digit(first.0, first.1));
        text.extend((1..len).map(|_| random.digit(0, 9)));
        hits += u32::from(!scan(&text).is_empty());
    }
    let measured = f64::from(hits) / f64::from(SAMPLES) * 100.0;
    println!("{name:6} expected {expected:.3}%  measured {measured:.3}%");
}

fn main() {
    measure("TR_ID", 1.0, "", (1, 9), 11);
    measure("IBAN", 100.0 / 97.0, "TR", (0, 9), 24);
    measure("CARD", 10.0, "", (2, 6), 16);
}
