pub use havoc::havoc;

mod havoc;
mod havoc_op;
mod ops;
use havoc::block_len;

const MIN_SPLICE_SOURCE_LEN: usize = 2;
const COPY_BLOCK_WEIGHT: usize = 4;
const COPY_BLOCK_MISS: usize = 0;

fn delete_block(b: &mut Vec<u8>, rng: &mut Rng) {
    let len = b.len();
    if len < MIN_SPLICE_SOURCE_LEN {
        return;
    }
    let del = block_len(len - 1, rng).max(1);
    let from = rng.below(len - del);
    b.drain(from..from + del);
}

fn insert_block(b: &mut Vec<u8>, rng: &mut Rng) {
    let len = b.len();
    let blk = block_len(len, rng).max(1);
    let at = rng.below(len + 1);
    let chunk = if rng.below(COPY_BLOCK_WEIGHT) != COPY_BLOCK_MISS {
        let from = rng.below(len - blk + 1);
        b[from..from + blk].to_vec()
    } else {
        vec![fill_byte(b, rng); blk]
    };
    splice_in(b, at, &chunk);
}

fn overwrite_block(b: &mut [u8], rng: &mut Rng) {
    let blk = block_len(b.len(), rng).max(1);
    let to = rng.below(b.len() - blk + 1);
    if rng.below(COPY_BLOCK_WEIGHT) != COPY_BLOCK_MISS {
        let from = rng.below(b.len() - blk + 1);
        let src = b[from..from + blk].to_vec();
        b[to..to + blk].copy_from_slice(&src);
    } else {
        let val = fill_byte(b, rng);
        for x in &mut b[to..to + blk] {
            *x = val;
        }
    }
}

fn splice_in(b: &mut Vec<u8>, at: usize, chunk: &[u8]) {
    let mut out = Vec::with_capacity(b.len() + chunk.len());
    out.extend_from_slice(&b[..at]);
    out.extend_from_slice(chunk);
    out.extend_from_slice(&b[at..]);
    *b = out;
}

fn fill_byte(b: &[u8], rng: &mut Rng) -> u8 {
    if rng.bool() {
        rng.byte()
    } else {
        b[rng.below(b.len())]
    }
}

fn rd_u16(b: &[u8], p: usize, le: bool) -> u16 {
    let a = [b[p], b[p + 1]];
    if le {
        u16::from_le_bytes(a)
    } else {
        u16::from_be_bytes(a)
    }
}

fn wr_u16(b: &mut [u8], p: usize, v: u16, le: bool) {
    let a = if le { v.to_le_bytes() } else { v.to_be_bytes() };
    b[p] = a[0];
    b[p + 1] = a[1];
}

fn rd_u32(b: &[u8], p: usize, le: bool) -> u32 {
    let a = [b[p], b[p + 1], b[p + 2], b[p + 3]];
    if le {
        u32::from_le_bytes(a)
    } else {
        u32::from_be_bytes(a)
    }
}

fn wr_u32(b: &mut [u8], p: usize, v: u32, le: bool) {
    let a = if le { v.to_le_bytes() } else { v.to_be_bytes() };
    b[p..p + 4].copy_from_slice(&a);
}

const ARITH_MAX: i32 = 35;
const MAX_FILE: usize = 1 << 20;

const HAVOC_STACK_POW2: usize = 7;
const HAVOC_BLK_SMALL: usize = 32;
const MAX_FACTOR: u32 = 32;
const HAVOC_MAX_MULT: u32 = 16;
const PERF_BASE: u32 = 100;

const INTERESTING_8: [i8; 9] = [-128, -1, 0, 1, 16, 32, 64, 100, 127];
const INTERESTING_16: [i16; 19] = [
    -128, -1, 0, 1, 16, 32, 64, 100, 127, -32768, -129, 128, 255, 256, 512, 1000, 1024, 4096, 32767,
];
const INTERESTING_32: [i32; 27] = [
    -128,
    -1,
    0,
    1,
    16,
    32,
    64,
    100,
    127,
    -32768,
    -129,
    128,
    255,
    256,
    512,
    1000,
    1024,
    4096,
    32767,
    -2147483648,
    -100663046,
    -32769,
    32768,
    65535,
    65536,
    100663045,
    2147483647,
];

fn dict_overwrite(b: &mut [u8], dict: &[Vec<u8>], rng: &mut Rng) {
    let d = &dict[rng.below(dict.len())];
    if !d.is_empty() && d.len() <= b.len() {
        let at = rng.below(b.len() - d.len() + 1);
        b[at..at + d.len()].copy_from_slice(d);
    }
}

fn dict_insert(b: &mut Vec<u8>, dict: &[Vec<u8>], rng: &mut Rng) {
    let d = &dict[rng.below(dict.len())];
    if d.is_empty() {
        return;
    }
    let at = rng.below(b.len() + 1);
    let mut out = Vec::with_capacity(b.len() + d.len());
    out.extend_from_slice(&b[..at]);
    out.extend_from_slice(d);
    out.extend_from_slice(&b[at..]);
    *b = out;
}

const MIN_ENERGY: u32 = 1;
const FUZZ_LEVEL_SHIFT_LIMIT: u32 = 16;
const NEXT_POW2_OVERFLOW: u32 = 0x8000_0000;

fn next_pow2(n: u32) -> u32 {
    if n <= MIN_ENERGY {
        MIN_ENERGY
    } else {
        n.checked_next_power_of_two().unwrap_or(NEXT_POW2_OVERFLOW)
    }
}

pub fn energy(seed: &Seed) -> u32 {
    let factor = if seed.fuzz_level < FUZZ_LEVEL_SHIFT_LIMIT {
        (MIN_ENERGY.checked_shl(seed.fuzz_level).unwrap_or(u32::MAX)) / seed.n_fuzz.max(MIN_ENERGY)
    } else {
        MAX_FACTOR / next_pow2(seed.n_fuzz.max(MIN_ENERGY))
    };
    (PERF_BASE * factor.min(MAX_FACTOR)).clamp(MIN_ENERGY, HAVOC_MAX_MULT * PERF_BASE)
}

const SPLITMIX_INCREMENT: u64 = 0x9E3779B97F4A7C15;
const SPLITMIX_MUL_1: u64 = 0xBF58476D1CE4E5B9;
const SPLITMIX_MUL_2: u64 = 0x94D049BB133111EB;
const ROMU_MUL: u64 = 0xD3833E804F4C574B;
const ROMU_ROTATE: u32 = 27;

pub struct Rng {
    x: u64,
    y: u64,
}

impl Rng {
    pub fn seed(mut s: u64) -> Self {
        let mut sm = move || {
            s = s.wrapping_add(SPLITMIX_INCREMENT);
            let mut z = s;
            z = (z ^ (z >> 30)).wrapping_mul(SPLITMIX_MUL_1);
            z = (z ^ (z >> 27)).wrapping_mul(SPLITMIX_MUL_2);
            z ^ (z >> 31)
        };
        Self { x: sm(), y: sm() }
    }

    pub fn draw(&mut self) -> u64 {
        let xp = self.x;
        self.x = ROMU_MUL.wrapping_mul(self.y);
        self.y = self.y.wrapping_sub(xp).rotate_left(ROMU_ROTATE);
        xp
    }

    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.draw() % n as u64) as usize
        }
    }

    pub fn bool(&mut self) -> bool {
        self.draw() & 1 == 1
    }

    pub fn byte(&mut self) -> u8 {
        self.draw() as u8
    }

    pub fn u32(&mut self) -> u32 {
        self.draw() as u32
    }
}

#[derive(Clone)]
pub struct Seed {
    pub buf: Vec<u8>,
    pub fuzz_level: u32,
    pub n_fuzz: u32,
    pub favored: bool,
    pub barren: bool,
}

pub fn splice(a: &[u8], b: &[u8], rng: &mut Rng) -> Option<Vec<u8>> {
    if a.len() < 2 || b.len() < 2 {
        return None;
    }
    let n = a.len().min(b.len());
    let (mut first, mut last) = (None, None);
    for i in 0..n {
        if a[i] != b[i] {
            first.get_or_insert(i);
            last = Some(i);
        }
    }
    let (first, last) = (first?, last?);
    if last < 2 || first == last {
        return None;
    }
    let split = first + rng.below(last - first);
    let mut out = a[..split].to_vec();
    out.extend_from_slice(&b[split..]);
    Some(out)
}

#[cfg(test)]
mod tests;
