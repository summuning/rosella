//! Decode the packed weights and populate the inference tables.
use super::*;

const D: usize = number(env!("LEX_D"));
/// Rows of the largest matrix.
const ROWS: usize = CODES;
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
/// The largest weight, the tables, and the first of them.
const TOP: usize = 63;
const SIZES: usize = 48;
const FIRST: i32 = 122 << 2;
const START: f64 = 12.0;
/// Unknown words by first character and kinds of characters, then symbols by the class of the next character.
const CHARACTERS: usize = 2048 + 33 * CLASSES;
/// Working memory. The caller hands it over filled with zeros.
#[repr(C, align(16))]
pub struct Work {
    /// Of 32,768, how many belong to numbers of size k or more: 65 for each table.
    share: [u32; SIZES * (TOP + 2)],
    /// Sums of the sizes so far, by row.
    size: [f64; ROWS],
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
/// Bytes of memory that src/engine.js provides after the packed weights.
const WORK: usize = 40 << 16;
const _: () = assert!(core::mem::size_of::<Work>() <= WORK);

impl Work {
    #[inline(always)]
    unsafe fn word(&mut self) -> u32 {
        self.words = self.words.add(1);
        self.words.sub(1).read_unaligned() as u32
    }
    #[optimize(size)]
    unsafe fn start(&mut self, words: *const u16) {
        for b in 0..SIZES {
            let m = f32::from_bits((FIRST as u32 + b as u32) << 21 | 1 << 20) as f64;
            let q = (f64x2_extract_lane::<0>(f64x2_sqrt(f64x2_splat(1.0 + m * m))) - 1.0) / m;
            let (mut tail, share) = (2.0 / (1.0 + q), self.share.as_mut_ptr().add((TOP + 2) * b));
            *share = 32768;
            for k in 1..=TOP {
                tail *= q;
                *share.add(k) = 2 * ((tail * 16320.0).to_int_unchecked::<u32>() + 64 - k as u32);
            }
        }
        self.words = words;
        self.state = self.word() << 16;
        self.state |= self.word();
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
        let (to, size, by) = (self.at(m).0, self.size.as_mut_ptr(), by as f32);
        for r in 0..rows {
            *size.add(r) = START;
        }
        let (mut a, mut g, mut state) = (2.0, START, self.state);
        let w = (4.0 / rows as f64).min(1.0);
        for c in 0..columns {
            let (mut sum, mut all) = (0.0, 0.0);
            for r in 0..rows {
                let own = *size.add(r);
                let expected = (own * (a + sum) / (g + all)) as f32;
                let b = ((expected.to_bits() >> 21) as i32 - FIRST)
                    .max(0)
                    .min(SIZES as i32 - 1);
                let share = self.share.as_ptr().add((TOP + 2) * b as usize);
                let s = state & 32767;
                let mut k = 0;
                while s < *share.add(k + 1) {
                    k += 1;
                }
                let (mut from, mut n, mut x) = (*share.add(k + 1), *share.add(k), k as f32);
                n -= from;
                if k > 0 {
                    n /= 2;
                    if s >= from + n {
                        from += n;
                        x = -x;
                    }
                }
                state = n * (state >> 15) + s - from;
                if state < 65536 {
                    state = state << 16 | self.word();
                }
                *to.add(r * columns + c) = x * by;
                let k = k as f64;
                sum += k;
                all += own;
                *size.add(r) = own + k;
            }
            a = (a + sum) * w;
            g = (g + all + sum) * w;
        }
        self.state = state;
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
        for i in 0..a.1 {
            for j in (0..b.1).step_by(4) {
                let mut sum = f32x4_splat(0.0);
                for k in 0..D {
                    sum = f32x4_add(
                        sum,
                        f32x4_mul(
                            v128_load32_splat(a.0.add(i * D + k) as *const u32),
                            load(turned.add(k * b.1 + j)),
                        ),
                    );
                }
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
                Self::add(
                    out.add(i / g * m.2),
                    row.add(i % g * m.2),
                    out.add(i * m.2),
                    m.2,
                );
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
        for i in (0..self.at(first).2).step_by(4) {
            let mut unit = f32x4_splat(0.0);
            for k in first..last + 1 {
                let (m, mut top) = (self.at(k), f32x4_splat(f32::NEG_INFINITY));
                for r in 0..m.1 {
                    top = f32x4_pmax(top, load(m.0.add(r * m.2 + i)));
                }
                unit = f32x4_add(unit, top);
            }
            let unit = f32x4_mul(
                f32x4_pmax(unit, f32x4_splat(1e-9)),
                f32x4_splat(room / 127.0),
            );
            put(self.unit.as_mut_ptr().add(i), unit);
            put(
                self.scale.as_mut_ptr().add(i),
                f32x4_div(f32x4_splat(parts), unit),
            );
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

/// The matrices in the order of the file: quantization step, rows, columns.
#[rustfmt::skip]
static PARTS: &[(u8, u16, u8)] = {
    const fn p(step: u8, rows: usize, columns: usize) -> (u8, u16, u8) { (step, rows as u16, columns as u8) }
    &[
        p(0, CODES, D), p(1, GAPS, D), p(2, CC, D), p(20, LOOK, D), p(21, LOOK, D), p(4, H, D), p(13, R, D), p(14, R, D),
        p(22, GAPS, LOOK), p(3, CC, LOOK),
        p(5, CX, H), p(9, CT, H), p(6, CX, H), p(10, CT, H), p(7, CY, H), p(11, CS, H), p(8, CF, H), p(12, CS, H),
        p(17, CT, R), p(18, CS, R), p(15, CY, R), p(16, CX * NEARS, R), p(19, 9, R),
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
        let (far, code) = pair(bytes, &mut at, 6);
        hash += far as u32;
        e.vocab[i] = hash;
        e.word_code[i] = code as u8;
    }
    for first in [0, 2048] {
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
    w.combine(M_RS, &GS);
    w.combine(M_RT, &GT);
    let mut last = w.combine(M_QY, &GY);
    for _ in 0..NEARS {
        last = w.combine(M_QX, &GX);
        w.m[M_QX].0 = w.m[M_QX].0.add(CX * R);
    }
    w.units(first, last, ROOM, 1.0);
    let unit = w.unit.as_ptr();
    let mut to = e.code_rows.as_mut_ptr() as *mut i8;
    for k in first..last + 1 {
        let m = w.at(k);
        for i in 0..m.1 {
            for h in 0..R / 16 {
                let pair =
                    |k| i16x8_narrow_i32x4(w.four(m, i, 16 * h + k), w.four(m, i, 16 * h + k + 4));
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
        *e.o.as_mut_ptr()
            .add(i / 4 * 32 + c / 4 * 16 + c % 4 * 4 + i % 4) =
            nearest(less(1 + c, i) / top * 127.0) as i8;
    }
    init();
}
/// The share of the largest possible sum that is not cut.
const ROOM: f32 = 0.6;
