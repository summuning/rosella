//! Finds tokens, gives each a one-byte code, runs two machines that are byte tables, and lets a small network
//! pick each token's class. Integer scoring, floating-point file vote.
//!
//!   file  = argmax V * sum over a sample of P[code] * (1 + Q[code before] + G[gap])
//!   x     = event[file][gap][code]
//!   t', y = back[t][x]         from the last token to the first
//!   s'    = fore[s][y or x]    from the first token to the last
//!   class = argmax(0, O max(0, row(code) + row(file) + row(s) + row(t) + row(y) + rows of x from i - NEAR to i + NEAR))
#![feature(optimize_attribute)]
#![no_std]
use core::arch::wasm32::*;

include!("router.rs");
mod packed;
mod text;
use text::*;

const fn number(s: &str) -> usize {
    let (b, mut i, mut n) = (s.as_bytes(), 0, 0);
    while i < b.len() {
        n = n * 10 + (b[i] - b'0') as usize;
        i += 1;
    }
    n
}
/// An event or a state is made of up to N choices, for example one of 16 and one of 15: "16.15". Groups that are not there have size 0.
const N: usize = number(env!("LEX_N"));
type Groups = [usize; N];
const fn groups(s: &str) -> Groups {
    let (b, mut i, mut g, mut n) = (s.as_bytes(), 0, 0, [0; N]);
    while i < b.len() {
        if b[i] == b'.' {
            g += 1
        } else {
            n[g] = n[g] * 10 + (b[i] - b'0') as usize
        }
        i += 1;
    }
    n
}
/// How many combinations, choices, and choices when the outputs of each group fill whole vectors.
const fn count(g: Groups) -> [usize; 3] {
    let (mut i, mut n) = (0, [1, 0, 0]);
    while i < N && g[i] > 0 {
        n = [n[0] * g[i], n[1] + g[i], n[2] + (g[i] + 3) / 4 * 4];
        i += 1;
    }
    n
}
/// Events, and states of the machine from the last token and of the one from the first.
const GX: Groups = groups(env!("LEX_X"));
const GY: Groups = groups(env!("LEX_Y"));
const GT: Groups = groups(env!("LEX_T"));
const GS: Groups = groups(env!("LEX_S"));
/// Kinds of file.
const GC: Groups = groups(env!("LEX_C"));
/// What the machine from the first token reads: x, or y.
const READS_X: bool = number(env!("LEX_WIRE")) == 1;
const GF: Groups = if READS_X { GX } else { GY };
const X: usize = count(GX)[0];
const Y: usize = count(GY)[0];
const T: usize = count(GT)[0];
const S: usize = count(GS)[0];
const XOUT: usize = count(GX)[2];
/// Known words, and hidden numbers of the tables' own networks.
const V: usize = number(env!("LEX_V"));
const H: usize = number(env!("LEX_H"));
/// Bits kept of a word's hash, and what it is multiplied by first: chosen so that common other words are not mistaken for known ones.
const BITS: usize = number(env!("LEX_BITS"));
const MULTIPLY: u32 = number(env!("LEX_SEED")) as u32;
const NEAR: usize = number(env!("LEX_NEAR"));
const SAMPLES: usize = number(env!("LEX_SAMPLES"));
const CODES: usize = 256;
const ROW: usize = 256;
const KINDS: usize = count(GC)[0];
/// Choices of the kind of file, in whole vectors.
const VOTES: usize = count(GC)[1] + 3 & !3;
/// Numbers that a token adds to choose it.
const LOOK: usize = number(env!("LEX_LOOK"));
const GAPS: usize = 9;
/// Hidden numbers of the last network.
const R: usize = 32;
const _: () = assert!(X < 256 && Y < 256 && S < 256 && T <= 256);

type Row = [i8; R];
/// Slots of the table of words seen before. A new word replaces the one in its slot.
const SLOTS: usize = 32768;
const _: () = assert!(BITS <= 18);

#[repr(C, align(16))]
pub struct Engine {
    code_rows: [Row; CODES],
    file_rows: [Row; KINDS],
    s_rows: [Row; S],
    t_rows: [Row; T],
    y_rows: [Row; Y],
    /// The last row of each is for a token that does not exist, and stays zero.
    x_rows: [[Row; X + 1]; 2 * NEAR + 1],
    /// [R / 4][2][4 classes * 4 hidden numbers]: classes 1 to 8, less class 0.
    o: [i8; 8 * R],
    /// t' << 8 | y, at [t][x]. ROW entries to a row. An entry of this and the next tables is made when a text first needs it; until then it is NEW.
    back: [u16; T * ROW],
    /// s', at [s][y or x].
    fore: [u8; S * ROW],
    /// Positions and counts of word ends in an eight-byte mask.
    ends: [[u32; 4]; 256],
    rank: [u8; 256],
    /// Character flags of a word, then the class of each character for a pair.
    word_flags: [u8; 256],
    class: [u8; 256],
    pair: [[u8; 64]; 64],
    /// Expanded pair lookup, indexed by the next two bytes, in little endian order.
    raw: [u8; 65536],
    /// Code of an unknown word: 16 times its first character, plus the kinds of all.
    unknown: [u8; 2048],
    /// P, then Q, by code, and 1 + G by gap. And V.
    look: [[[i16; LOOK]; CODES]; 2],
    look_gap: [[i16; LOOK]; GAPS],
    votes: [[f32; VOTES]; LOOK],
    /// Parts of the event network: hidden numbers from the code, and from the gap and the file with the bias.
    event_code: [[i16; H]; CODES],
    event_gap: [[i16; H]; GAPS],
    event_file: [[i16; H]; KINDS],
    /// [XOUT / 4][H / 4][4 choices * 4 hidden numbers], and the bias of each choice.
    event_out: [i8; XOUT * H],
    event_bias: [i32; XOUT],
    /// Events for each kind of file.
    event: [[[u8; CODES]; GAPS]; KINDS],
    /// The networks that make `back` and `fore`.
    machine: [Machine; 2],
    /// Sums of rows that belong together: code and kind of file, made when a kind is first met; and state, event and message
    /// of the right-to-left machine, made with their entry of `back`.
    kind_rows: [[Row; CODES]; KINDS],
    kind_met: [bool; KINDS],

    step_rows: [Row; 256 * 256],
    /// Top BITS bits of each known word hash, and its code.
    vocab: [u32; V],
    word_code: [u8; V],
    /// Word code plus one indexed by the hash used when exporting the vocabulary.
    direct: [u16; 1 << BITS],
    /// Hash without its low byte, and the word's code there.
    seen: [u64; SLOTS],
    word_at: [u32; WINDOW + 80],
    word_end: [u32; WINDOW + 80],
    line_at: [u32; WINDOW + 80],
}
/// Marks an entry not made yet. No event or state has this number.
const NEW: usize = 255;
/// Hidden numbers of each state (bias included) and of each input, weights to the choices of the state and then of y, and their biases.
#[repr(C, align(16))]
struct Machine {
    state: [[i16; H]; 256],
    input: [[i16; H]; 256],
    out: [i8; OUT * H],
    bias: [i32; OUT],
}
const TOUT: usize = count(GT)[2];
const OUT: usize = TOUT + count(GY)[2] + count(GS)[2];
static mut E: core::mem::MaybeUninit<Engine> = core::mem::MaybeUninit::zeroed();
pub unsafe fn e() -> &'static mut Engine {
    &mut *(&raw mut E as *mut Engine)
}
/// Handed back to `run`: an address the compiler cannot see through stays in a register.
#[no_mangle]
pub unsafe extern "C" fn engine() -> *mut u8 {
    &raw mut E as *mut u8
}

/// Code plus one for this word, zero if unknown.
#[inline(always)]
unsafe fn known(e: &Engine, hash: u32) -> usize {
    let h = (hash ^ (hash >> 15)).wrapping_mul(MULTIPLY) >> (32 - BITS);
    *e.direct.as_ptr().add(h as usize) as usize
}
/// Call once, with the rest in place.
unsafe fn init() {
    let e = e();
    (&raw mut e.event as *mut u8).write_bytes(NEW as u8, core::mem::size_of_val(&e.event));
    (&raw mut e.back as *mut u8).write_bytes(NEW as u8, core::mem::size_of_val(&e.back));
    (&raw mut e.fore as *mut u8).write_bytes(NEW as u8, core::mem::size_of_val(&e.fore));
    for b in 0..256 {
        e.word_flags[b] = class(b as u8) & 15;
        if b & (b << 1) == 0 {
            e.rank[b] = each(b as u64, |k, bit| e.ends[b][k] = bit) as u8;
        }
    }
    // Non-ASCII bytes start words, whose temporary codes are replaced later.
    for b in 0..128 {
        for a in 0..128 {
            e.raw[b * 256 + a] = e.pair[e.class[a] as usize][e.class[b] as usize];
        }
    }
    // As the second byte, every non-ASCII byte has the class of a lowercase letter.
    for b in 128..256 {
        core::ptr::copy_nonoverlapping(
            e.raw.as_ptr().add(b'a' as usize * 256),
            e.raw.as_mut_ptr().add(b * 256),
            128,
        );
    }
    for i in 0..V {
        e.direct[e.vocab[i] as usize] = e.word_code[i] as u16 + 1;
    }
}

/// Code of a word that is not in `seen`: its own, else that of its lower case, else that of its first character.
#[cold]
#[inline(never)]
#[optimize(size)]
unsafe fn describe(e: &Engine, word: &[u8]) -> u8 {
    let (mut hash, mut lower, mut kinds) = (SEED, SEED, 0);
    for &b in word {
        kinds |= e.word_flags[b as usize];
        hash = (hash ^ b as u32).wrapping_mul(PRIME);
        lower = (lower ^ b.to_ascii_lowercase() as u32).wrapping_mul(PRIME);
    }
    let mut i = known(e, hash);
    if i == 0 {
        i = known(e, lower);
    }
    if i == 0 {
        e.unknown[word[0].min(127) as usize * 16 + kinds as usize]
    } else {
        (i - 1) as u8
    }
}

#[inline(always)]
unsafe fn dot(acc: v128, w: v128, x: v128) -> v128 {
    #[cfg(target_feature = "relaxed-simd")]
    {
        i32x4_relaxed_dot_i8x16_i7x16_add(w, x, acc)
    }
    // LLVM can fold extmul and pairwise sums into a relaxed dot even on the
    // SIMD128 target. Widen both inputs before taking the standard dot product.
    #[cfg(not(target_feature = "relaxed-simd"))]
    {
        let lo = i32x4_dot_i16x8(i16x8_extend_low_i8x16(w), i16x8_extend_low_i8x16(x));
        let hi = i32x4_dot_i16x8(i16x8_extend_high_i8x16(w), i16x8_extend_high_i8x16(x));
        let even = i32x4_shuffle::<0, 2, 4, 6>(lo, hi);
        let odd = i32x4_shuffle::<1, 3, 5, 7>(lo, hi);
        i32x4_add(acc, i32x4_add(even, odd))
    }
}

/// Numbers of seven bits: the sum of the parts, less four bits.
#[inline(never)]
#[optimize(size)]
unsafe fn hidden(parts: &[*const i16], to: &mut [v128; H / 4]) {
    for i in 0..H / 16 {
        let (mut lo, mut hi) = (i16x8_splat(0), i16x8_splat(0));
        for p in parts {
            lo = i16x8_add_sat(lo, load(p.add(16 * i)));
            hi = i16x8_add_sat(hi, load(p.add(16 * i + 8)));
        }
        let x = i8x16_max(
            i8x16_narrow_i16x8(i16x8_shr(lo, 4), i16x8_shr(hi, 4)),
            i8x16_splat(0),
        );
        // All the output groups read these same four broadcasts.
        to[4 * i] = i32x4_shuffle::<0, 0, 0, 0>(x, x);
        to[4 * i + 1] = i32x4_shuffle::<1, 1, 1, 1>(x, x);
        to[4 * i + 2] = i32x4_shuffle::<2, 2, 2, 2>(x, x);
        to[4 * i + 3] = i32x4_shuffle::<3, 3, 3, 3>(x, x);
    }
}
/// Largest output of a small network for these hidden numbers.
#[inline(always)]
unsafe fn largest(w: *const i8, bias: *const i32, x: &[v128; H / 4], outputs: usize) -> usize {
    let (mut best, mut at, mut k) = (i32x4_splat(i32::MIN), i32x4_splat(0), i32x4(0, 1, 2, 3));
    for j in 0..outputs / 4 {
        let w = w.add(j * 4 * H);
        let mut sum = load(bias.add(4 * j));
        for g in (0..H / 4).step_by(4) {
            sum = dot(sum, load(w.add(16 * g)), x[g]);
            sum = dot(sum, load(w.add(16 * g + 16)), x[g + 1]);
            sum = dot(sum, load(w.add(16 * g + 32)), x[g + 2]);
            sum = dot(sum, load(w.add(16 * g + 48)), x[g + 3]);
        }
        let wins = i32x4_gt(sum, best);
        best = i32x4_max(best, sum);
        at = v128_bitselect(k, at, wins);
        k = i32x4_add(k, i32x4_splat(4));
    }
    // Broadcast the largest value, then break ties by the smallest index.
    let max = i32x4_max(best, i32x4_shuffle::<2, 3, 0, 1>(best, best));
    let max = i32x4_max(max, i32x4_shuffle::<1, 0, 3, 2>(max, max));
    let labels = v128_or(at, i32x4_ne(best, max));
    let lo = u32x4_min(labels, i32x4_shuffle::<2, 3, 0, 1>(labels, labels));
    u32x4_extract_lane::<0>(u32x4_min(lo, i32x4_shuffle::<1, 0, 3, 2>(lo, lo))) as usize
}

/// The combination of the largest outputs of each group.
#[inline(never)]
unsafe fn choose(w: *const i8, bias: *const i32, hidden: &[v128; H / 4], groups: Groups) -> usize {
    let (mut n, mut from, mut i) = (0, 0, 0);
    while i < N && groups[i] > 0 {
        n = n * groups[i] + largest(w.add(from * H), bias.add(from), hidden, groups[i] + 3 & !3);
        from += groups[i] + 3 & !3;
        i += 1;
    }
    n
}

#[cold]
#[inline(never)]
#[optimize(size)]
unsafe fn new_event(e: &mut Engine, kind: usize, at: usize) -> u8 {
    let (g, c, mut h) = (at >> 8, at & 255, [i32x4_splat(0); H / 4]);
    hidden(
        &[
            e.event_code[c].as_ptr(),
            e.event_gap[g].as_ptr(),
            e.event_file[kind].as_ptr(),
        ],
        &mut h,
    );
    let x = choose(e.event_out.as_ptr(), e.event_bias.as_ptr(), &h, GX) as u8;
    e.event[kind][g][c] = x;
    x
}
/// The entry `at` of `back`, or of `fore`.
#[cold]
#[inline(never)]
#[optimize(size)]
unsafe fn new_step(e: &mut Engine, fore: bool, at: usize) -> usize {
    let (m, mut h) = (&e.machine[fore as usize], [i32x4_splat(0); H / 4]);
    hidden(&[m.state[at >> 8].as_ptr(), m.input[at & 255].as_ptr()], &mut h);
    let (w, b) = (m.out.as_ptr(), m.bias.as_ptr());
    let next = choose(w, b, &h, if fore { GS } else { GT });
    if fore {
        e.fore[at] = next as u8;
        return next;
    }
    let r = next << 8 | choose(w.add(TOUT * H), b.add(TOUT), &h, GY);
    e.back[at] = r as u16;
    e.step_rows[at] = sum(&[&e.t_rows[at >> 8], &e.y_rows[r & 255], &e.x_rows[NEAR][at & 255]]);
    r
}
#[inline(never)]
#[optimize(size)]
unsafe fn sum(rows: &[&Row]) -> Row {
    let mut to: Row = core::mem::zeroed();
    for h in 0..R / 16 {
        let mut x = i8x16_splat(0);
        for &r in rows {
            x = i8x16_add_sat(x, load((r as *const Row as *const i8).add(16 * h)));
        }
        ((&raw mut to as *mut v128).add(h)).write_unaligned(x);
    }
    to
}

/// The kind of file: every token of a short one votes, else the first third of the sample in order and the rest spread out.
#[inline(never)]
unsafe fn kind(e: &Engine, a: &Arrays, n: usize) -> usize {
    const K: usize = SAMPLES / 3;
    let mut sums = [i32x4_splat(0); LOOK / 4];
    for j in 0..n.min(SAMPLES) {
        let at = if n <= SAMPLES || j < K {
            j
        } else {
            K + ((j - K) as u32 * (n - K) as u32 / (SAMPLES - K) as u32) as usize
        };
        let own = e.look[0][*a.code.add(at) as usize].as_ptr();
        let before = e.look[1][*a.code.add(at.max(1) - 1) as usize].as_ptr();
        let gap = e.look_gap[*a.event.add(at) as usize].as_ptr();
        for k in 0..LOOK / 8 {
            let mut by = load(gap.add(8 * k));
            if at > 0 {
                by = i16x8_add(by, load(before.add(8 * k)));
            }
            let own = load(own.add(8 * k));
            sums[2 * k] = i32x4_add(sums[2 * k], i32x4_extmul_low_i16x8(own, by));
            sums[2 * k + 1] = i32x4_add(sums[2 * k + 1], i32x4_extmul_high_i16x8(own, by));
        }
    }
    let sums = &*(sums.as_ptr() as *const [i32; LOOK]);
    let mut v = [f32x4_splat(0.0); VOTES / 4];
    for k in 0..LOOK {
        let by = f32x4_splat(sums[k] as f32);
        for c in 0..VOTES / 4 {
            v[c] = f32x4_add(v[c], f32x4_mul(by, load(e.votes[k].as_ptr().add(4 * c))));
        }
    }
    let v = &*(v.as_ptr() as *const [f32; VOTES]);
    let (mut kind, mut from, mut i) = (0, 0, 0);
    while i < N && GC[i] > 0 {
        let mut best = from;
        for k in from..from + GC[i] {
            if v[k] > v[best] {
                best = k;
            }
        }
        kind = kind * GC[i] + best - from;
        from += GC[i];
        i += 1;
    }
    kind
}

/// Scores of classes 1 to 8 for token `i`. `s` is the state of the machine from the first token to the last.
#[inline(always)]
unsafe fn score(
    e: &mut Engine,
    a: &Arrays,
    codes: *const Row,
    w: &[v128; 16],
    s: &mut usize,
    i: usize,
    states: *mut u8,
) -> v128 {
    *states.add(i) = *s as u8;
    let row = |row: *const Row| [load(row), load((row as *const i8).add(16))];
    // Added in pairs: a chain would make the processor wait.
    let add = |a: [v128; 2], b: [v128; 2]| [i8x16_add_sat(a[0], b[0]), i8x16_add_sat(a[1], b[1])];
    let events = e.x_rows.as_ptr();
    let near = |k: usize| {
        if k < 2 * NEAR + 1 {
            row((*events.add(k)).as_ptr().add(*a.event.add(i + k - NEAR) as usize))
        } else {
            [i32x4_splat(0); 2]
        }
    };
    let ty = *a.right.add(i) as usize;
    let state = row(e.s_rows.as_ptr().add(*s));
    let at = *s << 8
        | if READS_X {
            *a.event.add(i) as usize
        } else {
            ty & 255
        };
    *s = *e.fore.as_ptr().add(at) as usize;
    if *s == NEW {
        *s = new_step(e, true, at);
    }
    let own = add(
        row(e.step_rows.as_ptr().add(ty & 0xff00 | *a.event.add(i) as usize)),
        row(codes.add(*a.code.add(i) as usize)),
    );
    let mut around = add(near(NEAR - 1), near(NEAR + 1));
    if NEAR == 2 {
        around = add(around, add(near(0), near(4)));
    }
    let h = add(add(own, state), around);
    let mut sum = [i32x4_splat(0); 4];
    for half in 0..2 {
        let x = i8x16_max(h[half], i8x16_splat(0));
        macro_rules! group { ($($k:literal)*) => { $(
            let g = i32x4_shuffle::<$k, $k, $k, $k>(x, x);
            sum[2 * half] = dot(sum[2 * half], w[8 * half + 2 * $k], g);
            sum[2 * half + 1] = dot(sum[2 * half + 1], w[8 * half + 2 * $k + 1], g);
        )* } }
        group!(0 1 2 3);
    }
    i16x8_narrow_i32x4(
        i32x4_shr(i32x4_add(sum[0], sum[2]), 3),
        i32x4_shr(i32x4_add(sum[1], sum[3]), 3),
    )
}

/// Winning classes of eight tokens. Class 0 has a fixed score of zero.
#[inline(always)]
unsafe fn classify(r: [v128; 8]) -> u64 {
    let [a, b, c, d, e, f, g, h] = r;
    let lo = |x, y| i16x8_shuffle::<0, 8, 1, 9, 2, 10, 3, 11>(x, y);
    let hi = |x, y| i16x8_shuffle::<4, 12, 5, 13, 6, 14, 7, 15>(x, y);
    let (a, e, b, f, c, g, d, h) = (
        lo(a, e),
        hi(a, e),
        lo(b, f),
        hi(b, f),
        lo(c, g),
        hi(c, g),
        lo(d, h),
        hi(d, h),
    );
    let (a, c, b, d, e, g, f, h) = (
        lo(a, c),
        hi(a, c),
        lo(b, d),
        hi(b, d),
        lo(e, g),
        hi(e, g),
        lo(f, h),
        hi(f, h),
    );
    let rows = [
        lo(a, b),
        hi(a, b),
        lo(c, d),
        hi(c, d),
        lo(e, f),
        hi(e, f),
        lo(g, h),
        hi(g, h),
    ];
    // A tie always goes left, matching the scalar first-maximum rule.
    let play = |l: (v128, v128), r: (v128, v128)| {
        (i16x8_max(l.0, r.0), v128_bitselect(r.1, l.1, i16x8_gt(r.0, l.0)))
    };
    let group = |k: usize| (rows[k], i16x8_splat(k as i16 + 1));
    let (best, kind) = play(
        play(play(group(0), group(1)), play(group(2), group(3))),
        play(play(group(4), group(5)), play(group(6), group(7))),
    );
    let kind = v128_and(kind, i16x8_gt(best, i16x8_splat(0)));
    u64x2_extract_lane::<0>(u8x16_narrow_i16x8(kind, kind))
}

/// One entry per token, with 64 spare bytes after each array.
struct Arrays {
    /// First byte. The spans are written over it.
    start: *mut u32,
    code: *mut u8,
    /// First the gap, then the event.
    event: *mut u8,
    /// t << 8 | y.
    right: *mut u16,
    states: *mut u8,
    labels: *mut u8,
}

/// Tokens of the whole text: start, code and gap.
#[inline(never)]
unsafe fn tokens(e: &mut Engine, text: *const u8, len: usize, a: &Arrays) -> usize {
    let mut n = 0;
    let mut at = 0;
    let mut gap = 8;
    let mut stop = len;
    // Prefix and suffix can split words. Only reuse complete token runs.
    let mut resume = 0;
    if let Some(h) = HISTORY.as_ref().filter(|h| len <= TEXT_LIMIT && h.len != 0) {
        resume = h.n;
        let mut same = 0;
        while same + 16 <= len.min(h.len)
            && !v128_any_true(v128_xor(load(text.add(same)), load(h.source.as_ptr().add(same))))
        {
            same += 16;
        }
        let mut tail = 0;
        while tail + 16 + same <= len.min(h.len)
            && !v128_any_true(v128_xor(
                load(text.add(len - tail - 16)),
                load(h.source.as_ptr().add(h.len - tail - 16)),
            ))
        {
            tail += 16;
        }
        if tail >= 128 {
            // Two entire token starts inside the suffix settle any word
            // continuation and the line's preceding whitespace.
            let mut lo = 0;
            while lo < resume {
                let m = (lo + resume) >> 1;
                if (*h.starts.as_ptr().add(m) as usize) < h.len - tail {
                    lo = m + 1;
                } else {
                    resume = m;
                }
            }
            resume = (resume + 2).min(h.n);
            if resume < h.n {
                stop = *h.starts.as_ptr().add(resume) as usize + len - h.len;
            }
        }
        if same != 0 {
            // Restart on a token whose first byte is unchanged. Its predecessor's
            // two-byte lookahead and the whitespace before this token remain valid.
            let mut hi = h.n;
            while n < hi {
                let mid = (n + hi) >> 1;
                if (*h.starts.as_ptr().add(mid) as usize) < same {
                    n = mid + 1;
                } else {
                    hi = mid;
                }
            }
            if n > 1 {
                n -= 1;
                at = *h.starts.as_ptr().add(n) as usize;
                gap = *h.gaps.as_ptr().add(n);
                core::ptr::copy_nonoverlapping(h.codes.as_ptr(), a.code, n);
                core::ptr::copy_nonoverlapping(h.gaps.as_ptr(), a.event, n);
                core::ptr::copy_nonoverlapping(h.starts.as_ptr(), a.start, n);
            } else {
                n = 0;
            }
        }
    }
    let first = n;
    let mut s = Scan {
        at,
        in_word: 0,
        after_blank: 0,
        after_line: false,
    };
    while s.at < stop {
        let (words, lines);
        (n, words, lines) = scan(e, text, stop, &mut s, a, n);
        let (at, end, seen) = (e.word_at.as_ptr(), e.word_end.as_ptr(), e.seen.as_mut_ptr());
        for i in 0..words {
            let t = *at.add(i) as usize;
            let from = *a.start.add(t) as usize;
            let size = *end.add(i) as usize - from;
            let hash = word_hash(text.add(from), size);
            let slot = seen.add((hash >> 40) as usize % SLOTS);
            let mut x = *slot;
            if (x ^ hash) >> 8 != 0 {
                x = hash >> 8 << 8 | describe(e, core::slice::from_raw_parts(text.add(from), size)) as u64;
                *slot = x;
            }
            *a.code.add(t) = x as u8;
        }
        for i in 0..lines {
            let t = *e.line_at.as_ptr().add(i) as usize;
            *a.event.add(t) = line_gap(text, *a.start.add(t) as usize);
        }
    }
    if let Some(h) = HISTORY.as_ref().filter(|_| stop < len) {
        while n > 0 && (*a.start.add(n - 1) as usize) >= stop {
            n -= 1;
        }
        let count = h.n - resume;
        let delta = (len as u32).wrapping_sub(h.len as u32);
        for k in 0..count {
            *a.start.add(n + k) = (*h.starts.as_ptr().add(resume + k)).wrapping_add(delta);
        }
        core::ptr::copy_nonoverlapping(h.codes.as_ptr().add(resume), a.code.add(n), count);
        core::ptr::copy_nonoverlapping(h.gaps.as_ptr().add(resume), a.event.add(n), count);
        n += count;
    }
    *a.event.add(first) = gap;
    let Some(h) = HISTORY.as_mut() else { return n };
    h.len = 0;
    if n > 0 && n <= LIMIT && len <= TEXT_LIMIT {
        core::ptr::copy_nonoverlapping(text.add(at), h.source.as_mut_ptr().add(at), len - at);
        core::ptr::copy_nonoverlapping(a.start.add(first), h.starts.as_mut_ptr().add(first), n - first);
        h.len = len;
    }
    n
}

/// Finds the tokens of the next blocks. Writes everything but the codes of words and the gaps at line starts, and lists those.
#[inline(always)]
unsafe fn scan(
    e: &mut Engine,
    text: *const u8,
    len: usize,
    s: &mut Scan,
    a: &Arrays,
    mut n: usize,
) -> (usize, usize, usize) {
    let (word_at, word_end, line_at) = (
        e.word_at.as_mut_ptr(),
        e.word_end.as_mut_ptr(),
        e.line_at.as_mut_ptr(),
    );
    let (mut words, mut ends, mut lines) = (0usize, 0usize, 0usize);
    let Scan {
        mut at,
        mut in_word,
        mut after_blank,
        mut after_line,
    } = *s;
    // The previous window already found the end of the word this one starts in.
    let mut known = in_word != 0;
    let full = n + WINDOW;
    while at < len && n < full {
        let [word, line, blank] = masks(text.add(at));
        let starts = !blank & !(word & (word << 1 | in_word));
        let mut stops = !word & (word << 1 | in_word);
        let spaced = blank << 1 | after_blank;
        // Adding a newline to the gap it lies in carries into the next token's bit.
        let (sum, over) = (!starts).overflowing_add(line | after_line as u64);
        let first = sum & starts;
        (in_word, after_blank, after_line) = (word >> 63, blank >> 63, over);
        if known && stops != 0 {
            stops &= stops - 1;
            known = false;
        }
        // Only line starts need a rank among all starts in the block.
        lines += each(first, |k, bit| {
            *line_at.add(lines + k) = n as u32 + (starts & ((1u64 << bit) - 1)).count_ones();
        });
        n += each(starts, |k, bit| {
            let (t, start) = (n + k, at + bit as usize);
            *a.start.add(t) = start as u32;
            *a.code.add(t) = *e
                .raw
                .as_ptr()
                .add((text.add(start) as *const u16).read_unaligned() as usize);
            *a.event.add(t) = (spaced >> bit) as u8 & 1;
            // Overwritten by the next token unless this one belongs in the list.
            *word_at.add(words) = t as u32;
            words += (word >> bit) as usize & 1;
        });
        // A word end must be preceded by a word byte, so eight consecutive
        // bytes contain at most four ends. The next store replaces the padding.
        for j in 0..8 {
            let group = (stops >> (8 * j)) as u8 as usize;
            let offsets = load(e.ends.as_ptr().add(group));
            let absolute = u32x4_add(offsets, u32x4_splat((at + j * 8) as u32));
            v128_store(word_end.add(ends) as *mut v128, absolute);
            ends += e.rank[group] as usize;
        }
        at += BLOCK;
    }
    if ends < words {
        let mut end = at;
        while class(*text.add(end)) != 0 {
            end += 1;
        }
        *word_end.add(ends) = end as u32;
    }
    *s = Scan {
        at,
        in_word,
        after_blank,
        after_line,
    };
    (n, words, lines)
}

// A single bounded snapshot for incremental edits. Never retain JS results.
const TEXT_LIMIT: usize = 1 << 20;
const LIMIT: usize = 1 << 19;
static mut HISTORY: *mut History = core::ptr::null_mut();
struct History {
    len: usize,
    starts: [u32; LIMIT],
    source: [u8; TEXT_LIMIT],
    kind: usize,
    n: usize,
    codes: [u8; LIMIT],
    gaps: [u8; LIMIT],
    x: [u8; LIMIT + 32],
    right: [u16; LIMIT + 8],
    states: [u8; LIMIT + 8],
    outputs: [u64; LIMIT / 8],
}

struct Dirty {
    start: usize,
    end: usize,
}

// Compare tokenizer outputs only. Token offsets are always rebuilt, even if
// two different identifiers produce the same code. Scratch becomes the
// previous inference tape for bounded documents.
#[inline(never)]
unsafe fn update(e: &mut Engine, a: &mut Arrays, kind: usize, n: usize) -> Dirty {
    let (mut p, mut end) = (0, n);
    if let Some(h) = HISTORY.as_mut().filter(|_| n <= LIMIT) {
        if h.kind == kind {
            let equal = |i, j| {
                let codes = v128_xor(load(a.code.add(i)), load(h.codes.as_ptr().add(j)));
                let gaps = v128_xor(load(a.event.add(i)), load(h.gaps.as_ptr().add(j)));
                !v128_any_true(v128_or(codes, gaps))
            };
            let mut last = h.n;
            while p + 16 <= n.min(last) && equal(p, p) {
                p += 16;
            }
            while end >= p + 16 && last >= p + 16 && equal(end - 16, last - 16) {
                end -= 16;
                last -= 16;
            }
            if last != end && end < n {
                // Recompute one extra token so the reverse entry state is available.
                macro_rules! shift {
                    ($addr:expr) => {{
                        let raw = $addr;
                        core::ptr::copy(raw.add(last), raw.add(end), n - end);
                    }};
                }
                shift!(h.codes.as_mut_ptr());
                shift!(h.gaps.as_mut_ptr());
                shift!(h.x.as_mut_ptr().add(8));
                shift!(h.right.as_mut_ptr());
                shift!(h.states.as_mut_ptr());
                shift!(h.outputs.as_mut_ptr() as *mut u8);
                end += 1;
            }
        }
        h.kind = kind;
        h.n = n;
        let gaps = a.event;
        a.event = h.x.as_mut_ptr().add(8);
        a.right = h.right.as_mut_ptr();
        a.states = h.states.as_mut_ptr();
        a.labels = h.outputs.as_mut_ptr().cast();
        core::ptr::copy_nonoverlapping(a.code.add(p), h.codes.as_mut_ptr().add(p), end - p);
        core::ptr::copy_nonoverlapping(gaps.add(p), h.gaps.as_mut_ptr().add(p), end - p);
        if p > 0 || end < n {
            let mut t = if end == n {
                0
            } else {
                *a.right.add(end - 1) as usize & 0xff00
            };
            for i in (0..end).rev() {
                let mut x = *a.event.add(i);
                if i < p {
                    if *a.right.add(i) as usize & 0xff00 == t {
                        break;
                    }
                    p = i;
                } else {
                    let at = (*gaps.add(i) as usize) << 8 | *a.code.add(i) as usize;
                    x = *(e.event[kind].as_ptr() as *const u8).add(at);
                    if x as usize == NEW {
                        x = new_event(e, kind, at);
                    }
                    *a.event.add(i) = x;
                }
                let entry = t | x as usize;
                let mut r = *e.back.as_ptr().add(entry) as usize;
                if r & 255 == NEW {
                    r = new_step(e, false, entry);
                }
                *a.right.add(i) = (t | (r & 255)) as u16;
                t = r & 0xff00;
            }
            return Dirty {
                start: p.saturating_sub(NEAR),
                end: end + NEAR,
            };
        }
        core::ptr::copy_nonoverlapping(gaps, a.event, n);
    } else if let Some(h) = HISTORY.as_mut() {
        h.n = 0;
    }
    backward(e, a, kind, n);
    Dirty { start: 0, end: n }
}

/// Run three independent portions of the reverse machine on one CPU thread.
/// Only the last portion knows its true initial state. Repair the others in
/// order until their stored states agree. All later transitions then agree too.
#[inline(never)]
unsafe fn backward(e: &mut Engine, a: &Arrays, kind: usize, n: usize) {
    let (event, back) = (e.event[kind].as_ptr() as *const u8, e.back.as_ptr());
    let Arrays {
        code,
        event: x,
        right,
        ..
    } = *a;

    let stride = n / 3;
    let step = |e: &mut Engine, i: usize, t: usize| -> usize {
        let at = (*x.add(i) as usize) << 8 | *code.add(i) as usize;
        let mut v = *event.add(at);
        if v as usize == NEW {
            v = new_event(e, kind, at);
        }
        *x.add(i) = v;
        let mut r = *back.add(v as usize).add(t) as usize;
        if r & 255 == NEW {
            r = new_step(e, false, t | v as usize);
        }
        *right.add(i) = (r & 255 | t) as u16;
        r & 0xff00
    };
    let mut state = [0; 3];
    for i in (stride * 3..n).rev() {
        state[2] = step(e, i, state[2]);
    }
    for i in (0..stride).rev() {
        state[0] = step(e, i, state[0]);
        state[1] = step(e, i + stride, state[1]);
        state[2] = step(e, i + stride * 2, state[2]);
    }
    for j in (1..3).rev() {
        let mut i = j * stride;
        let end = i - stride;
        let mut t = state[j];
        while i > end && (*right.add(i - 1) as usize & 0xff00) != t {
            i -= 1;
            let at = t | *x.add(i) as usize;
            let mut r = *back.add(at) as usize;
            if r & 255 == NEW {
                r = new_step(e, false, at);
            }
            *right.add(i) = (t | (r & 255)) as u16;
            t = r & 0xff00;
        }
        if i == end {
            state[j - 1] = t;
        }
    }
}

/// Classes of all tokens, as spans: `end << 4 | class`; a span ends where a token of another class starts.
#[inline(never)]
unsafe fn network(e: &mut Engine, a: &Arrays, kind: usize, n: usize, len: usize, dirty: Dirty) -> usize {
    let codes = &raw mut e.kind_rows[kind] as *mut Row;
    if !e.kind_met[kind] {
        e.kind_met[kind] = true;
        for c in 0..CODES {
            *codes.add(c) = sum(&[&e.code_rows[c], &e.file_rows[kind]]);
        }
    }
    // In registers for the whole loop.
    let mut w = [i32x4_splat(0); 16];
    for k in 0..16 {
        w[k] = load(e.o.as_ptr().add(16 * k));
    }
    a.right.add(n).write_bytes(0, 8);
    a.event.add(n).write_bytes(0, 8 + NEAR);
    for k in 0..NEAR {
        (*a.event.sub(k + 1), *a.event.add(n + k)) = (X as u8, X as u8);
    }
    let (states, labels) = (a.states, a.labels);
    let mut i = dirty.start & !7;
    // Rounding down preserves the entry state of the affected block.
    let mut s = if i == 0 { 0 } else { *states.add(i) as usize };
    // At the first matching forward state the suffix is deterministic.
    while i < n && (i < dirty.end || s != *states.add(i) as usize) {
        let mut r = [i16x8_splat(0); 8];
        for k in 0..8 {
            r[k] = score(e, a, codes, &w, &mut s, i + k, states);
        }
        (labels.add(i) as *mut u64).write_unaligned(classify(r));
        i += 8;
    }
    let (mut out, mut last) = (a.start, 15u32);
    let mut i = 0;
    while i < n {
        let mut classes = (labels.add(i) as *const u64).read_unaligned();
        // Pad the final group with copies of the last label, adding no span.
        if i + 8 > n {
            let last_bit = (n - i - 1) * 8;
            let lastc = ((classes >> last_bit) & 255) * 0x0101010101010101;
            classes = (classes & ((1u64 << last_bit) - 1)) | (lastc << last_bit);
        }
        for k in i..i + 8 {
            let c = classes as u32 & 255;
            classes >>= 8;
            let start = *a.start.add(k);
            *out = start << 4 | last;
            out = out.add(((c != last) & (k != 0)) as usize);
            last = c;
        }
        i += 8;
    }
    *out = (len as u32) << 4 | last;
    out.add(1).offset_from(a.start) as usize
}

/// `text` needs 64 spare bytes before and after it, and `out` eight bytes for each of `text`'s and 640 more.
/// Returns the number of spans at `out`; ends are byte offsets.
#[no_mangle]
pub unsafe extern "C" fn run(engine: *mut u8, text: *mut u8, len: usize, out: *mut u32) -> usize {
    let e = &mut *(engine as *mut Engine);
    for i in 0..BLOCK {
        *text.add(len + i) = b' ';
    }
    let room = len + 80 & !15;
    let bytes = out.add(room) as *mut u8;
    let code = bytes.add(2 * room);
    let mut a = Arrays {
        start: out,
        right: bytes as *mut u16,
        code,
        // Start in the padding so each state write trails the two-byte right reads.
        states: bytes.sub(8),
        labels: code,
        event: bytes.add(3 * room + 8),
    };
    let n = tokens(e, text, len, &a);
    if n == 0 {
        *out = (len as u32) << 4;
        return (len > 0) as usize;
    }
    let kind = {
        // Only short fragments. Fall back to the full vote if no cue is strong.
        let mut chosen = KINDS;
        if (3..=64).contains(&n) {
            for &(position, code, context) in ROUTES {
                if *a.code.add(position) == code {
                    chosen = context;
                    break;
                }
            }
        }
        if chosen == KINDS {
            kind(e, &a, n)
        } else {
            chosen
        }
    };

    let dirty = update(e, &mut a, kind, n);
    network(e, &a, kind, n, len, dirty)
}

/// Rewrites span ends from byte offsets to UTF-16 offsets.
#[no_mangle]
#[optimize(size)]
pub unsafe extern "C" fn utf16(text: *const u8, out: *mut u32, n: usize) {
    let (mut byte, mut lost) = (0usize, 0i32);
    for i in 0..n {
        let r = *out.add(i);
        let end = (r >> 4) as usize;
        // Continuation bytes add no unit; the lead of a four-byte character adds one more.
        while byte + 16 <= end {
            let x = load(text.add(byte));
            lost += i8x16_bitmask(i8x16_lt(x, i8x16_splat(-64))).count_ones() as i32
                - u8x16_bitmask(u8x16_ge(x, u8x16_splat(0xf0))).count_ones() as i32;
            byte += 16;
        }
        while byte < end {
            let b = *text.add(byte);
            lost += (b & 0xc0 == 0x80) as i32 - (b >= 0xf0) as i32;
            byte += 1;
        }
        *out.add(i) = (end as i32 - lost) as u32 * 16 + (r & 15);
    }
}

/// Reserve the optional snapshot in fresh, zero-filled memory before JS grows
/// the instance to fit the returned offset and the scratch space that follows.
#[no_mangle]
pub unsafe extern "C" fn heap(incremental: bool) -> usize {
    extern "C" {
        static __heap_base: u8;
    }
    let base = (&raw const __heap_base as usize + 15) & !15;
    if incremental {
        HISTORY = base as *mut History;
        (base + core::mem::size_of::<History>() + 15) & !15
    } else {
        base
    }
}
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}
