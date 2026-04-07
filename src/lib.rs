//! # Capitalist sort
//!
//! A just, fast ⚡ and efficient sorting algorithm where the winners are fair and kind
//!

use num_traits::FromPrimitive;
use num_traits::Num;
use num_traits::NumOps;
use num_traits::ToPrimitive;

/// Sorts with justice and truth on our side ⚖️
pub fn capitalist_sort<T: Copy + PartialOrd + Num + NumOps + ToPrimitive + FromPrimitive>(
    values: &mut [T],
    democracy: f64,
) {
    if values.len() < 2 {
        return;
    }

    let democracy = democracy.clamp(0.0, 1.0);
    let mut democracy_is_served = false;
    while !democracy_is_served {
        democracy_is_served = true;
        for i in 0..(values.len() - 1) {
            let a = values[i];
            let b = values[i + 1];

            if a > b {
                democracy_is_served = false;
                let pay_the_rich = T::from_f64(b.to_f64().expect("I bomb!").abs() * democracy)
                    .expect("For democracy!");

                values[i] = b - pay_the_rich;
                values[i + 1] = a + pay_the_rich;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::prelude::*;

    fn is_sorted<T: PartialOrd>(values: &[T]) -> bool {
        values.windows(2).all(|w| w[0] <= w[1])
    }

    #[test]
    fn test_simple() {
        let values: &mut [i32] = &mut [-1, 5, 3, 2, 1];
        capitalist_sort(values, 0.8);
        assert!(is_sorted(values));
        assert_eq!(values, [-1, 1, 1, 1, 8]);
    }

    #[test]
    fn real_democracy() {
        let values: &mut [i32] = &mut [-1, 5, 3, 2, 1];
        capitalist_sort(values, 1.0);
        dbg!(&values);
        assert!(is_sorted(values));
        assert_eq!(values, [-1, 0, 0, 0, 11]);
    }

    #[test]
    fn communism_ewwww() {
        let values: &mut [i32] = &mut [-1, 5, 3, 2, 1];
        capitalist_sort(values, 0.0);
        assert!(is_sorted(values));
        assert_eq!(values, [-1, 1, 2, 3, 5]);
    }

    #[test]
    fn test_random_integers() {
        let mut rng = rand::rng();
        for _ in 0..100 {
            let mut values: Vec<i64> = (0..50)
                .map(|_| rng.random_range(-100..1000))
                .map(Into::into)
                .collect();
            let original_sum: i64 = values.iter().sum();
            let democracy = rng.random_range(0.0..1.0);

            capitalist_sort(&mut values, democracy);

            let new_sum = values.iter().sum();
            assert!(is_sorted(&values), "Values are not sorted: {:?}", values);
            assert_eq!(
                original_sum, new_sum,
                "Wealth was created or destroyed! Original: {}, New: {}",
                original_sum, new_sum
            );
        }
    }
    #[test]
    fn test_random_float() {
        let mut rng = rand::rng();
        for _ in 0..100 {
            let mut values: Vec<f64> = (0..50).map(|_| rng.random_range(-100.0..1000.0)).collect();
            let original_sum: f64 = values.iter().sum();
            let democracy = rng.random_range(0.0..1.0);

            capitalist_sort(&mut values, democracy);

            let new_sum: f64 = values.iter().sum();
            assert!(is_sorted(&values), "Values are not sorted: {:?}", values);
            assert!(
                (original_sum - new_sum).abs() / (original_sum) < 1e-4,
                "Wealth was created or destroyed! Original: {}, New: {}",
                original_sum,
                new_sum
            );
        }
    }
}
