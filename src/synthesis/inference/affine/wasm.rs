//! Compute four output channels per vector using the shared row-major weights.

use super::DenseMatrix;
use std::arch::wasm32::{
    f32x4, f32x4_add, f32x4_mul, f32x4_splat, i32x4_shuffle, v128, v128_load, v128_store,
};

#[inline]
pub(super) fn execute<const ACCUMULATE: bool>(
    matrix: &DenseMatrix,
    bias: Option<&[f32]>,
    input: &[f32],
    output: &mut [f32],
) -> usize {
    if input.len() < 4 {
        return 0;
    }
    let (blocks, _) = output.as_chunks_mut::<4>();
    let bias = bias.map(|bias| bias.as_chunks::<4>().0);
    for (block, target) in blocks.iter_mut().enumerate() {
        let first = block * 4;
        let rows = [first, first + 1, first + 2, first + 3].map(|index| matrix.row(index));
        let initial = if ACCUMULATE {
            load(target)
        } else {
            f32x4_splat(0.0)
        };
        let mut sum = dot(rows, input, initial);
        if let Some(bias) = bias {
            sum = f32x4_add(sum, load(&bias[block]));
        }
        // SAFETY: target contains four writable floats. SIMD permits unaligned access.
        unsafe { v128_store(target.as_mut_ptr().cast(), sum) };
    }
    blocks.len() * 4
}

#[inline]
fn dot(rows: [&[f32]; 4], input: &[f32], mut sum: v128) -> v128 {
    let (input, tail) = input.as_chunks::<4>();
    let [(a, a_tail), (b, b_tail), (c, c_tail), (d, d_tail)] = rows.map(|row| row.as_chunks::<4>());
    for ((((input, a), b), c), d) in input.iter().zip(a).zip(b).zip(c).zip(d) {
        let values = load(input);
        let a = f32x4_mul(load(a), values);
        let b = f32x4_mul(load(b), values);
        let c = f32x4_mul(load(c), values);
        let d = f32x4_mul(load(d), values);

        // Transpose the products so each lane follows its own scalar reduction.
        let ab01 = i32x4_shuffle::<0, 4, 1, 5>(a, b);
        let cd01 = i32x4_shuffle::<0, 4, 1, 5>(c, d);
        let ab23 = i32x4_shuffle::<2, 6, 3, 7>(a, b);
        let cd23 = i32x4_shuffle::<2, 6, 3, 7>(c, d);
        let p0 = i32x4_shuffle::<0, 1, 4, 5>(ab01, cd01);
        let p1 = i32x4_shuffle::<2, 3, 6, 7>(ab01, cd01);
        let p2 = i32x4_shuffle::<0, 1, 4, 5>(ab23, cd23);
        let p3 = i32x4_shuffle::<2, 3, 6, 7>(ab23, cd23);
        sum = f32x4_add(p3, f32x4_add(f32x4_add(p2, p1), f32x4_add(p0, sum)));
    }
    for (index, &value) in tail.iter().enumerate() {
        let weights = f32x4(a_tail[index], b_tail[index], c_tail[index], d_tail[index]);
        sum = f32x4_add(sum, f32x4_mul(weights, f32x4_splat(value)));
    }
    sum
}

#[inline]
fn load(values: &[f32; 4]) -> v128 {
    // SAFETY: the array contains four readable floats. SIMD permits unaligned access.
    unsafe { v128_load(values.as_ptr().cast()) }
}
