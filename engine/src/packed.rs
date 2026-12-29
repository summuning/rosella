//! Decode the packed weights and populate the inference tables.
//! The eight rANS distributions below match the signed weights in model/rosella.weights.
use super::*;

const D: usize = number(env!("LEX_D"));
/// Choices, summed over groups.
const CX: usize = count(GX)[1];
const CY: usize = count(GY)[1];
const CT: usize = count(GT)[1];
const CS: usize = count(GS)[1];
const CF: usize = count(GF)[1];
const CC: usize = count(GC)[1];
const NEARS: usize = 2 * NEAR + 1;
/// Classes of characters: 0 for blanks and the like, 1 to 31 punctuation, 33 digits, 34 small letters, _ and what is not ASCII, 35 capitals.
const CLASSES: usize = 36;
const BITS: usize = 11;
const SCALE: usize = 1 << BITS;
const LIMIT: usize = 32;
const BOOK_BITS: usize = 3;
const BOOKS: usize = 1 << BOOK_BITS;
/// Unknown words by first character and kinds of characters, then symbols by the class of the next character.
const CHARACTERS: usize = 2048 + 33 * CLASSES;
/// Working memory. The caller hands it over filled with zeros.
#[repr(C, align(16))]
pub struct Work {
    // Each entry packs a signed seven-bit number, an interval start and a frequency.
    entries: [u32; BOOKS * SCALE],
    state: u32,
    words: *const u16,
    steps: [i32; 29],
    characters: [u16; CHARACTERS],
    /// Matrices: those of PARTS in its order, then the ones made from them.
    made: usize,
    used: usize,
    m: [Matrix; 64],
    /// Units of the hidden numbers in work, and what a matrix is multiplied by before it becomes whole numbers.
    unit: [f32; H],
    scale: [f32; H],
    turned: [f32; D * H],
    space: [f32; SPACE],
}
const SPACE: usize = 260000;
/// Minimum bytes that src/engine.js provides after the packed weights.
const MIN_WORK_BYTES: usize = 32 << 16;
const _: () = assert!(core::mem::size_of::<Work>() <= MIN_WORK_BYTES);

impl Work {
    #[inline(always)]
    unsafe fn word(&mut self) -> u32 {
        self.words = self.words.add(1);
        self.words.sub(1).read_unaligned() as u32
    }
    #[optimize(size)]
    unsafe fn start(&mut self, words: *const u16) {
        for b in 0..BOOKS {
            // Geometric frequency ratios chosen for the exported model.
            let q = [223u8, 133, 128, 186, 168, 199, 219, 238][b] as f64 / 256.0;
            let mut tail = [12u8, 67, 154, 113, 201, 201, 240, 243][b] as f64 / 256.0;
            let mut left = SCALE / 2;
            for k in 0..=LIMIT {
                if k != 0 {
                    tail *= q;
                }
                let floor = (tail * ((SCALE / 2) as f64) + 0.5).to_int_unchecked::<usize>();
                let next = if k == LIMIT {
                    0
                } else {
                    floor.min(left - 1).max(LIMIT - k)
                };
                let count = (left - next) << (k == 0) as usize;
                for sign in 0..1 + usize::from(k != 0) {
                    let value = if sign == 0 { k } else { 128 - k };
                    let from = 2 * next + sign * count;
                    let packed = (((count << BITS | from) << 7) | value) as u32;
                    let dest = self.entries.as_mut_ptr().add(b * SCALE + from);
                    for j in 0..count {
                        *dest.add(j) = packed;
                    }
                }
                left = next;
            }
        }
        self.words = words;
        self.state = self.word() << 16;
        self.state |= self.word();
    }
    /// A uniform symbol only consumes low bits of the rANS state.
    #[inline(always)]
    unsafe fn pull(&mut self, bits: u32) -> usize {
        let s = self.state & ((1 << bits) - 1);
        self.state >>= bits;
        if self.state < 65536 {
            self.state = self.state << 16 | self.word();
        }
        s as usize
    }
    /// The next matrix, in steps of size number `step`.
    #[inline(never)]
    unsafe fn read(&mut self, step: usize, rows: usize, columns: usize) {
        let (mut by, n) = (1f64, self.steps[step] - 4096);
        for _ in 0..n & 255 {
            by *= 1.0027112750502025;
        }
        by *= f64::from_bits(((1023 + (n >> 8)) as u64) << 52);
        let m = self.room(rows, columns);
        let (to, by) = (self.at(m).0, by as f32);
        // Tables can be shared across the whole matrix, a row or a column.
        let mode = self.pull(2);
        let (groups, count, stride, advance) = match mode {
            0 => (1, rows * columns, 1, 0),
            1 => (rows, columns, 1, columns),
            _ => (columns, rows, columns, 1),
        };
        for i in 0..groups {
            let b = self.pull(BOOK_BITS as u32);
            let table = self.entries.as_ptr().add(b * SCALE);
            let mut state = self.state;
            let mut out = to.add(i * advance);
            for _ in 0..count {
                let s = state & (SCALE - 1) as u32;
                let entry = *table.add(s as usize);
                let from = entry >> 7 & (SCALE - 1) as u32;
                let freq = entry >> (BITS + 7);
                state = freq * (state >> BITS) + s - from;
                if state < 65536 {
                    state = state << 16 | self.word();
                }
                let mut x = (entry << 25) as i32 >> 25;
                // Values of magnitude 32..63 have five additional bits.
                if x.abs() == LIMIT as i32 {
                    let z = (state & 31) as i32;
                    x += if x < 0 { -z } else { z };
                    state >>= 5;
                    if state < 65536 {
                        state = state << 16 | self.word();
                    }
                }
                *out = x as f32 * by;
                out = out.add(stride);
            }
            self.state = state;
        }
    }
}

/// A matrix: first number, rows, columns. Functions name one by its place in `Work::m`. Columns come in fours, but for biases.
#[derive(Clone, Copy)]
struct Matrix(*mut f32, usize, usize);

/// All of this runs once, before the browser has made fast code of it, so it does four numbers at a time.
impl Work {
    #[inline(never)]
    #[optimize(size)]
    unsafe fn room(&mut self, rows: usize, columns: usize) -> usize {
        let m = Matrix(self.space.as_mut_ptr().add(self.used), rows, columns);
        self.used += rows * columns + 3 & !3;
        *self.m.as_mut_ptr().add(self.made) = m;
        self.made += 1;
        self.made - 1
    }
    #[inline(always)]
    unsafe fn at(&self, m: usize) -> Matrix {
        *self.m.as_ptr().add(m)
    }
    /// a times b, where b is stored turned: b's columns are as long as a's rows. Each is a row here.
    #[inline(never)]
    #[optimize(size)]
    unsafe fn times(&mut self, a: usize, b: usize) -> usize {
        let (a, b) = (self.at(a), self.at(b));
        let out = self.room(a.1, b.1);
        let (to, turned) = (self.at(out).0, self.turned.as_mut_ptr());
        for i in 0..b.1 * D {
            *turned.add(i % D * b.1 + i / D) = *b.0.add(i);
        }
        // The startup compiler does not unroll this inner product. Keep the
        // original order so all 16 floating-point additions round identically.
        const _: () = assert!(D == 16);
        for i in 0..a.1 {
            for j in (0..b.1).step_by(4) {
                let mut sum = f32x4_splat(0.0);
                macro_rules! terms { ($($k:literal)*) => { $(
                let x = v128_load32_splat(a.0.add(i * D + $k) as *const u32);
                sum = f32x4_add(sum, f32x4_mul(x, load(turned.add($k * b.1 + j))));
            )* } }
                terms!(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15);
                put(to.add(i * b.1 + j), sum);
            }
        }
        out
    }
    /// a's row plus b's row, for the columns of a matrix.
    #[inline(never)]
    #[optimize(size)]
    unsafe fn add(a: *const f32, b: *const f32, to: *mut f32, columns: usize) {
        for k in (0..columns).step_by(4) {
            put(to.add(k), f32x4_add(load(a.add(k)), load(b.add(k))));
        }
    }
    /// Adds the row b to every row of a.
    #[inline(never)]
    #[optimize(size)]
    unsafe fn shift(&mut self, a: usize, b: usize) {
        let (a, b) = (self.at(a), self.at(b));
        for i in 0..a.1 {
            let row = a.0.add(i * a.2);
            Self::add(row, b.0, row, a.2);
        }
    }
    #[inline(never)]
    #[optimize(size)]
    unsafe fn largest(&self, m: usize) -> f32 {
        let (m, mut top) = (self.at(m), f32x4_splat(0.0));
        for i in (0..m.1 * m.2).step_by(4) {
            top = f32x4_pmax(top, f32x4_abs(load(m.0.add(i))));
        }
        let x: [f32; 4] = core::mem::transmute(top);
        x[0].max(x[1]).max(x[2]).max(x[3])
    }
    /// The sum of the rows of each combination of choices: all sums of the first groups are there when the next group is added.
    #[inline(never)]
    #[optimize(size)]
    unsafe fn combine(&mut self, m: usize, groups: &Groups) -> usize {
        let (mut all, mut n, m) = (1, 1, self.at(m));
        for g in groups {
            all *= g.max(&1);
        }
        let made = self.room(all, m.2);
        let (out, mut row) = (self.at(made).0, m.0);
        for &g in groups.iter().filter(|&&g| g > 0) {
            for i in (0..n * g).rev() {
                Self::add(out.add(i / g * m.2), row.add(i % g * m.2), out.add(i * m.2), m.2);
            }
            n *= g;
            row = row.add(g * m.2);
        }
        made
    }
    /// The unit of each hidden number: its largest possible sum over the matrices from `first` to `last`, times `room`, is 127 units.
    /// `parts`: how many whole numbers `part` makes of a unit.
    #[inline(never)]
    #[optimize(size)]
    unsafe fn units(&mut self, first: usize, last: usize, room: f32, parts: f32) {
        // Every matrix here has H or R columns. Sweep sixteen columns per pass.
        const _: () = assert!(H % 16 == 0 && R % 16 == 0);
        for i in (0..self.at(first).2).step_by(16) {
            let mut unit = [f32x4_splat(0.0); 4];
            for k in first..last + 1 {
                let m = self.at(k);
                let mut top = [f32x4_splat(f32::NEG_INFINITY); 4];
                for r in 0..m.1 {
                    let row = m.0.add(r * m.2 + i);
                    top[0] = f32x4_pmax(top[0], load(row));
                    top[1] = f32x4_pmax(top[1], load(row.add(4)));
                    top[2] = f32x4_pmax(top[2], load(row.add(8)));
                    top[3] = f32x4_pmax(top[3], load(row.add(12)));
                }
                for j in 0..4 {
                    unit[j] = f32x4_add(unit[j], top[j]);
                }
            }
            for j in 0..4 {
                let v = f32x4_mul(f32x4_pmax(unit[j], f32x4_splat(1e-9)), f32x4_splat(room / 127.0));
                put(self.unit.as_mut_ptr().add(i + j * 4), v);
                put(
                    self.scale.as_mut_ptr().add(i + j * 4),
                    f32x4_div(f32x4_splat(parts), v),
                );
            }
        }
    }
    #[inline(always)]
    unsafe fn four(&self, m: Matrix, i: usize, k: usize) -> v128 {
        i32x4_trunc_sat_f32x4(f32x4_floor(f32x4_add(
            f32x4_mul(load(m.0.add(i * m.2 + k)), load(self.scale.as_ptr().add(k))),
            f32x4_splat(0.5),
        )))
    }
    /// Whole numbers of 16 bits: the numbers times `scale`, by column.
    #[inline(never)]
    #[optimize(size)]
    unsafe fn part(&self, m: usize, to: *mut i16) {
        let m = self.at(m);
        for i in 0..m.1 {
            for k in (0..m.2).step_by(8) {
                put(
                    to.add(i * m.2 + k),
                    i16x8_narrow_i32x4(self.four(m, i, k), self.four(m, i, k + 4)),
                );
            }
        }
    }
    /// The numbers divided by `top`, times `most`.
    #[inline(never)]
    #[optimize(size)]
    unsafe fn whole_part(&mut self, m: usize, top: f32, most: f32, to: *mut i16) {
        self.scale = [most / top; H];
        self.part(m, to);
    }
    /// Weights from hidden numbers to the choices of `outs`, each stored turned, and the biases. A group's outputs start at a whole vector.
    #[inline(never)]
    #[optimize(size)]
    unsafe fn weights(&self, outs: &[(usize, usize, Groups)], to: *mut i8, bias_to: *mut i32) {
        let mut top = 0f32;
        for (m, ..) in outs {
            let m = self.at(*m);
            for i in 0..m.1 * H {
                *m.0.add(i) *= *self.unit.as_ptr().add(i % H);
                top = top.max((*m.0.add(i)).abs());
            }
        }
        let by = 127.0 / top;
        let mut j = 0;
        for (m, b, groups) in outs {
            let (m, b, mut r) = (self.at(*m), self.at(*b), 0);
            for g in groups {
                for k in 0..g + 3 & !3 {
                    *bias_to.add(j) = if k < *g {
                        nearest(*b.0.add(r) * by)
                    } else {
                        -1 << 30
                    };
                    if k < *g {
                        for i in 0..H {
                            *to.add(j / 4 * 4 * H + i / 4 * 16 + j % 4 * 4 + i % 4) =
                                nearest(*m.0.add(r * H + i) * by) as i8;
                        }
                        r += 1;
                    }
                    j += 1;
                }
            }
        }
    }
}
#[inline(always)]
unsafe fn put<T>(to: *mut T, x: v128) {
    (to as *mut v128).write_unaligned(x)
}
/// Nearest whole number, up from the middle, as floor(x + 0.5).
#[inline(never)]
fn nearest(x: f32) -> i32 {
    i32x4_extract_lane::<0>(i32x4_trunc_sat_f32x4(f32x4_floor(f32x4_splat(x + 0.5))))
}

/// The matrices in the order of the file: step, rows, columns.
#[rustfmt::skip]
static PARTS: &[(u8, u16, u8)] = {
    const fn p(step: u8, rows: usize, columns: usize) -> (u8, u16, u8) { (step, rows as u16, columns as u8) }
    &[
        p(0, CODES, D), p(1, GAPS, D), p(2, CC, D), p(20, LOOK, D), p(21, LOOK, D), p(4, H, D), p(13, R, D), p(14, R, D),
        p(22, GAPS, LOOK), p(3, CC, LOOK),
        p(5, CX, H), p(9, CT, H), p(6, CX, H), p(10, CT, H), p(7, CY, H), p(11, CS, H), p(8, CF, H), p(12, CS, H),
        p(17, 32, R), p(18, 35, R), p(15, 35, R), p(16, 43 * NEARS, R), p(19, 9, R),
        p(23, 1, H), p(24, 1, H), p(25, 1, H), p(26, 1, CX), p(27, 1, CY), p(28, 1, R),
    ]
};

/// At least 24 bits, from this one on.
#[inline(always)]
unsafe fn bits(bytes: *const u8, at: usize) -> u32 {
    (bytes.add(at >> 3) as *const u32).read_unaligned() >> (at & 7)
}
/// A distance and a byte: as many ones as the distance has steps of 1 << low, a zero, the rest of the distance, and the byte.
#[inline(never)]
#[optimize(size)]
unsafe fn pair(bytes: *const u8, at: &mut usize, low: usize) -> (usize, u32) {
    let mut far = 0;
    while bits(bytes, *at) & 1 != 0 {
        far += 1 << low;
        *at += 1;
    }
    let x = bits(bytes, *at) >> 1;
    *at += low + 9;
    (far + (x as usize & (1 << low) - 1), x >> low & 255)
}
/// Places of the matrices of PARTS.
#[rustfmt::skip]
const M_CODE: usize = 0;
const M_GAPE: usize = 1;
const M_FILEE: usize = 2;
const M_VP: usize = 3;
const M_VQ: usize = 4;
const M_E1: usize = 5;
const M_QW: usize = 6;
const M_QF: usize = 7;
const M_VG: usize = 8;
const M_V: usize = 9;
const M_E2: usize = 10;
const M_BA: usize = 11;
const M_B1: usize = 12;
const M_BO: usize = 13;
const M_B2: usize = 14;
const M_FA: usize = 15;
const M_F1: usize = 16;
const M_FO: usize = 17;
const M_RT: usize = 18;
const M_RS: usize = 19;
const M_QY: usize = 20;
const M_QX: usize = 21;
const M_O: usize = 22;
const M_EB: usize = 23;
const M_BB: usize = 24;
const M_FB: usize = 25;
const M_XB: usize = 26;
const M_YB: usize = 27;
const M_RB: usize = 28;
/// Reads `bytes` and leaves the engine ready to run.
#[no_mangle]
#[optimize(size)]
pub unsafe extern "C" fn install(bytes: *const u8, w: &mut Work) {
    let (e, mut at, mut hash) = (e(), 0, 0);
    for i in 0..29 {
        w.steps[i] = (bits(bytes, at) & 8191) as i32;
        at += 13;
    }
    for i in 0..V {
        let (far, code) = pair(bytes, &mut at, 7);
        hash += far as u32;
        e.vocab[i] = hash;
        e.word_code[i] = code as u8;
    }
    for first in [768, 2048] {
        let (n, mut i) = (bits(bytes, at) & 2047, first);
        at += 11;
        for _ in 0..n {
            let (far, code) = pair(bytes, &mut at, 1);
            i += far + 1;
            *w.characters.as_mut_ptr().add(i - 1) = code as u16 + 1;
        }
    }
    let (mut last, mut mark) = (0, 0);
    for i in 0..CHARACTERS {
        // Nothing of its own: an unknown word is like the one before, a symbol like the same one before a blank.
        let (c, k) = (w.characters[i], i.wrapping_sub(2048));
        let code = if c > 0 { (c - 1) as u8 } else { last };
        if i < 2048 {
            e.unknown[i] = code;
            last = code
        } else {
            if k % CLASSES == 0 {
                last = code
            }
            e.pair[k / CLASSES][k % CLASSES] = code;
        }
    }
    for i in 0..256 {
        e.class[i] = match class(i as u8) {
            1 | 8 | 16 => 34,
            2 => 35,
            4 => 33,
            _ if i > 32 && i < 127 => {
                mark += 1;
                mark
            }
            _ => 0,
        };
    }
    w.start(bytes.add(at + 7 >> 3) as *const u16);
    for &(step, rows, columns) in PARTS {
        w.read(step as usize, rows as usize, columns as usize);
    }
    // The kind of file. The sums of 384 products must fit 32 bits.
    let (own, before) = (w.times(M_CODE, M_VP), w.times(M_CODE, M_VQ));
    let vg = w.at(M_VG).0;
    for i in 0..GAPS * LOOK {
        *vg.add(i) += 1.0;
    }
    let (own_top, by_top) = (w.largest(own), w.largest(before) + w.largest(M_VG));
    let to = e.look.as_mut_ptr() as *mut i16;
    w.whole_part(own, own_top, 1023.0, to);
    w.whole_part(before, by_top, 4095.0, to.add(CODES * LOOK));
    w.whole_part(M_VG, by_top, 4095.0, e.look_gap.as_mut_ptr() as *mut i16);
    let v = w.at(M_V).0;
    for i in 0..CC * LOOK {
        *(e.votes.as_mut_ptr() as *mut f32).add(i % LOOK * VOTES + i / LOOK) = *v.add(i);
    }
    let filee = w.combine(M_FILEE, &GC);

    // Events. Their tables are made when a kind of file is first met.
    let first = w.times(M_CODE, M_E1);
    let g = w.times(M_GAPE, M_E1);
    let f = w.times(filee, M_E1);
    w.shift(g, M_EB);
    w.units(first, f, 1.0, 16.0);
    w.part(first, e.event_code.as_mut_ptr() as *mut i16);
    w.part(g, e.event_gap.as_mut_ptr() as *mut i16);
    w.part(f, e.event_file.as_mut_ptr() as *mut i16);
    w.weights(
        &[(M_E2, M_XB, GX)],
        e.event_out.as_mut_ptr(),
        e.event_bias.as_mut_ptr(),
    );

    // The machine from the last token, then the one from the first.
    let zero = w.room(256, 1);
    for (k, states, inputs, bias, g, from, outs) in [
        (
            0,
            M_BA,
            M_B1,
            M_BB,
            &GT,
            &GX,
            &[(M_BO, zero, GT), (M_B2, M_YB, GY)][..],
        ),
        (1usize, M_FA, M_F1, M_FB, &GS, &GF, &[(M_FO, zero, GS)]),
    ] {
        let m = &mut *e.machine.as_mut_ptr().add(k);
        let a = w.combine(states, g);
        let b = w.combine(inputs, from);
        w.shift(a, bias);
        w.units(a, b, 1.0, 16.0);
        w.part(a, m.state.as_mut_ptr() as *mut i16);
        w.part(b, m.input.as_mut_ptr() as *mut i16);
        w.weights(outs, m.out.as_mut_ptr(), m.bias.as_mut_ptr());
    }

    // The last network. Its rows in the engine are in this order.
    let first = w.times(M_CODE, M_QW);
    let f = w.times(filee, M_QF);
    w.shift(f, M_RB);
    w.combine(M_RS, &[25, 10, 0, 0]);
    w.combine(M_RT, &[16, 16, 0, 0]);
    let mut last = w.combine(M_QY, &[25, 10, 0, 0]);
    for _ in 0..NEARS {
        last = w.combine(M_QX, &[36, 7, 0, 0]);
        w.m[M_QX].0 = w.m[M_QX].0.add(43 * R);
    }
    w.units(first, last, ROOM, 1.0);
    let unit = w.unit.as_ptr();
    let mut to = e.code_rows.as_mut_ptr() as *mut i8;
    for k in first..last + 1 {
        let m = w.at(k);
        for i in 0..m.1 {
            for h in 0..R / 16 {
                let pair = |k| i16x8_narrow_i32x4(w.four(m, i, 16 * h + k), w.four(m, i, 16 * h + k + 4));
                put(to, i8x16_narrow_i16x8(pair(0), pair(8)));
                to = to.add(16);
            }
        }
        if k > last - NEARS {
            to = to.add(R);
        }
    }
    let ro = w.at(M_O).0;
    let less = |c: usize, i: usize| (*ro.add(c * R + i) - *ro.add(i)) * *unit.add(i);
    let mut top = 0f32;
    for i in 0..8 * R {
        top = top.max(less(1 + i / R, i % R).abs());
    }
    for i in 0..8 * R {
        let (c, i) = (i / R, i % R);
        *e.o.as_mut_ptr().add(i / 4 * 32 + c / 4 * 16 + c % 4 * 4 + i % 4) =
            nearest(less(1 + c, i) / top * 127.0) as i8;
    }
    init();
}
/// The share of the largest possible sum that is not cut.
const ROOM: f32 = 0.6;
