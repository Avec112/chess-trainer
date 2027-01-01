//! The few kinds of sums the model is made of.

/// The smallest number that is added so that nothing is divided by 0. Both are
/// PyTorch's own, which the model was made with.
const LEAST: f32 = 1e-5;

const LANES: usize = 8;

/// The sum of the products. In lanes, since the compiler may not change the order
/// of a sum by itself.
pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    let ((a, a_rest), (b, b_rest)) = (a.as_chunks::<LANES>(), b.as_chunks::<LANES>());
    let mut sums = [0.0; LANES];
    for (a, b) in a.iter().zip(b) {
        for lane in 0..LANES {
            sums[lane] += a[lane] * b[lane];
        }
    }
    let rest: f32 = a_rest.iter().zip(b_rest).map(|(a, b)| a * b).sum();
    sums.iter().sum::<f32>() + rest
}

/// Multiplies each row of `width` numbers in `input` with a matrix, and adds
/// `bias`. The matrix has a row for each number that comes out.
pub fn multiply(matrix: &[f32], bias: Option<&[f32]>, input: &[f32], width: usize) -> Vec<f32> {
    let mut output = Vec::with_capacity(input.len() / width * (matrix.len() / width));
    for input in input.chunks_exact(width) {
        let start = output.len();
        output.extend(matrix.chunks_exact(width).map(|row| dot(row, input)));
        if let Some(bias) = bias {
            let sums = output[start..].iter_mut().zip(bias);
            sums.for_each(|(one, bias)| *one += bias);
        }
    }
    output
}

/// LayerNorm.
pub fn normalize(numbers: &mut [f32], scale: &[f32], bias: &[f32]) {
    let count = numbers.len() as f32;
    let average = numbers.iter().sum::<f32>() / count;
    let squares = numbers.iter().map(|one| (one - average).powi(2));
    let spread = (squares.sum::<f32>() / count + LEAST).sqrt();
    for ((one, scale), bias) in numbers.iter_mut().zip(scale).zip(bias) {
        *one = (*one - average) / spread * scale + bias;
    }
}

/// RMSNorm.
pub fn normalize_root(numbers: &mut [f32], scale: &[f32]) {
    let size = (dot(numbers, numbers) / numbers.len() as f32 + f32::EPSILON).sqrt();
    let both = numbers.iter_mut().zip(scale);
    both.for_each(|(one, scale)| *one = *one / size * scale);
}

/// Makes the numbers into chances that add up to 1.
pub fn softmax(numbers: &mut [f32]) {
    let highest = numbers.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    numbers
        .iter_mut()
        .for_each(|one| *one = (*one - highest).exp());
    let sum: f32 = numbers.iter().sum();
    numbers.iter_mut().for_each(|one| *one /= sum);
}

/// GELU.
pub fn gelu(numbers: &mut [f32]) {
    for one in numbers {
        *one *= 0.5 * (1.0 + erf(*one * std::f32::consts::FRAC_1_SQRT_2));
    }
}

/// The error function, by formula 7.1.26 in Abramowitz and Stegun: at most
/// 0.00000015 off.
fn erf(x: f32) -> f32 {
    let t = 1.0 / (1.0 + 0.327_591_1 * x.abs());
    let sum = t
        * (0.254_829_6
            + t * (-0.284_496_74 + t * (1.421_413_7 + t * (-1.453_152 + t * 1.061_405_4))));
    (1.0 - sum * (-x * x).exp()).copysign(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_near(numbers: &[f32], expected: &[f32]) {
        assert_eq!(numbers.len(), expected.len());
        for (one, expected) in numbers.iter().zip(expected) {
            assert!((one - expected).abs() < 1e-5, "{numbers:?}");
        }
    }

    #[test]
    fn every_number_is_multiplied() {
        // More than the lanes, and not a multiple of them.
        let numbers: Vec<_> = (1..=19).map(|one| one as f32).collect();
        assert_eq!(dot(&numbers, &numbers), 2470.0);
        let matrix = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let output = multiply(&matrix, Some(&[0.5, 0.0, 1.0]), &[1.0, 1.0, 0.0, 1.0], 2);
        assert_eq!(output, [3.5, 7.0, 12.0, 2.5, 4.0, 7.0]);
    }

    #[test]
    fn numbers_are_normalized() {
        let mut numbers = [1.0, 3.0];
        normalize(&mut numbers, &[1.0, 2.0], &[0.0, 1.0]);
        is_near(&numbers, &[-0.999_995, 2.999_99]);
        let mut numbers = [3.0, 4.0];
        normalize_root(&mut numbers, &[1.0, 2.0]);
        is_near(&numbers, &[0.848_528, 2.262_742]);
        // Large ones too.
        let mut numbers = [1000.0, 1000.0];
        softmax(&mut numbers);
        is_near(&numbers, &[0.5, 0.5]);
    }

    #[test]
    fn gelu_is_as_in_pytorch() {
        let mut numbers = [-3.0, -1.0, 0.0, 0.5, 2.0];
        gelu(&mut numbers);
        is_near(
            &numbers,
            &[-0.004_049_7, -0.158_655, 0.0, 0.345_731, 1.954_5],
        );
    }
}
