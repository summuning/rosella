//! Token boundaries and word features shared with the trained model.
use core::arch::wasm32::*;
pub const fn class(b: u8) -> u8 {
    match b {
        b'a'..=b'z' => 1,
        b'A'..=b'Z' => 2,
        b'0'..=b'9' => 4,
        b'_' => 8,
        128.. => 16,
        _ => 0,
    }
}

pub const SEED: u32 = 0x811c_9dc5;
pub const PRIME: u32 = 0x0100_0193;

/// Tokens handled together, so that the lists of words stay in the L1 cache.
pub const WINDOW: usize = 1024;
pub const BLOCK: usize = 64;
/// Where the scan stands between blocks.
pub struct Scan {
    pub at: usize,
    pub in_word: u64,
    pub after_blank: u64,
    pub after_line: bool,
}
#[inline(always)]
pub unsafe fn load<T>(p: *const T) -> v128 {
    v128_load(p as *const v128)
}

/// Halves two vectors of partial bit masks into one: neighbouring bytes are merged.
#[inline(always)]
unsafe fn squeeze(a: v128, b: v128) -> v128 {
    v128_or(
        i8x16_shuffle::<0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30>(a, b),
        i8x16_shuffle::<1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31>(a, b),
    )
}

/// Bit masks of one 64-byte block: word bytes, newlines, blanks (newline included).
/// Built with shuffles, because V8 needs ten instructions for each `bitmask` on Arm.
#[inline(always)]
pub unsafe fn masks(p: *const u8) -> [u64; 3] {
    let bit = u8x16(1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128);
    let kinds = |k: usize| {
        let x = load(p.add(16 * k));
        let low = v128_or(x, u8x16_splat(0x20));
        let word = v128_or(
            v128_or(
                u8x16_lt(u8x16_sub(low, u8x16_splat(b'a')), u8x16_splat(26)),
                u8x16_lt(u8x16_sub(x, u8x16_splat(b'0')), u8x16_splat(10)),
            ),
            v128_or(u8x16_eq(x, u8x16_splat(b'_')), i8x16_shr(x, 7)),
        );
        let blank = v128_or(
            u8x16_eq(x, u8x16_splat(b' ')),
            u8x16_lt(u8x16_sub(x, u8x16_splat(9)), u8x16_splat(5)),
        );
        [
            v128_and(word, bit),
            v128_and(u8x16_eq(x, u8x16_splat(b'\n')), bit),
            v128_and(blank, bit),
        ]
    };
    let (a, b, c, d) = (kinds(0), kinds(1), kinds(2), kinds(3));
    let half = |i: usize| squeeze(squeeze(a[i], b[i]), squeeze(c[i], d[i]));
    let (word, line, blank) = (half(0), half(1), half(2));
    let both = squeeze(word, blank);
    [
        u64x2_extract_lane::<0>(both),
        u64x2_extract_lane::<0>(squeeze(line, line)),
        u64x2_extract_lane::<1>(both),
    ]
}

/// Position of the lowest set bit. V8 calls out to C for `ctz` on Arm, but `clz` is one instruction.
#[inline(always)]
fn lowest(x: u64) -> u32 {
    63u32.wrapping_sub((x & x.wrapping_neg()).leading_zeros())
}

/// Calls `write(k, position)` for each set bit and returns their number.
#[inline(always)]
pub fn each(mut mask: u64, mut write: impl FnMut(usize, u32)) -> usize {
    let mut k = 0;
    while mask != 0 {
        write(k, lowest(mask));
        mask &= mask - 1;
        k += 1;
    }
    k
}

#[inline(always)]
fn mix(a: u64, b: u64) -> u64 {
    let x = (a ^ 0x9E37_79B9_7F4A_7C15).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    let y = (b ^ x ^ (x >> 32)).wrapping_mul(0xA076_1D64_78BD_642F);
    y ^ (y >> 29)
}
#[inline(always)]
unsafe fn u64_at(p: *const u8) -> u64 {
    (p as *const u64).read_unaligned()
}

#[inline(always)]
pub unsafe fn word_hash(p: *const u8, n: usize) -> u64 {
    if n <= 8 {
        return mix(u64_at(p) << (64 - 8 * n), n as u64);
    }
    let mut h = mix(u64_at(p), u64_at(p.add(n - 8)) ^ n as u64);
    let mut i = 8;
    while i + 8 < n {
        h = mix(h, u64_at(p.add(i)));
        i += 8;
    }
    h
}

/// First token of a line, at `to`: 7 after a blank line, else 2.. by indent.
#[inline(always)]
pub unsafe fn line_gap(text: *const u8, to: usize) -> u8 {
    // The 16 bytes before `to`; the text has that much room in front of it.
    let x = load(text.add(to).sub(16));
    let line = u8x16_bitmask(u8x16_eq(x, u8x16_splat(b'\n'))) as u32;
    let mut indent = (line << 16 | 1 << 15).leading_zeros();
    let spaces = (u8x16_bitmask(u8x16_eq(x, u8x16_splat(b' '))) as u32) << 16;
    let mut i = to - indent as usize; // just after the newline
    if line == 0 || spaces.leading_ones() < indent {
        (i, indent) = (to, 0);
        while *text.add(i - 1) != b'\n' {
            i -= 1;
            indent += if *text.add(i) == 9 { 4 } else { 1 };
        }
    }
    i -= 1;
    while i > 0 {
        i -= 1;
        let b = *text.add(i);
        if b == b'\n' {
            return 7;
        }
        if b != b' ' && !(9..=13).contains(&b) {
            break;
        }
    }
    ramp(indent)
}
#[inline(always)]
fn ramp(indent: u32) -> u8 {
    [2, 3, 3, 4, 4, 5, 5, 5, 5, 6][if indent < 9 { indent } else { 9 } as usize]
}
