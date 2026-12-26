//! Ordering of JSON values.

use serde_json::{Number, Value};
use std::cmp::Ordering;

/// Provides ordering for JSON values and references to JSON values.
pub trait Ord {
    /// Compares two values by their kind first and then by their content.
    ///
    /// The order of the kinds is null, booleans, numbers, strings, arrays and objects.
    /// Numbers compare by their value, whether they are integers or floats.
    /// Arrays and objects compare element by element, objects in the order of their entries.
    fn cmp(&self, other: &Self) -> Ordering;
}

impl self::Ord for Value {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Value::Bool(a), Value::Bool(b)) => a.cmp(b),
            (Value::Number(a), Value::Number(b)) => cmp_numbers(a, b),
            (Value::String(a), Value::String(b)) => a.cmp(b),
            (Value::Array(a), Value::Array(b)) => cmp_sequences(a.iter(), b.iter(), self::Ord::cmp),
            (Value::Object(a), Value::Object(b)) => {
                cmp_sequences(a.iter(), b.iter(), |(ak, av), (bk, bv)| {
                    ak.cmp(bk).then_with(|| self::Ord::cmp(av, bv))
                })
            }
            _ => kind_rank(self).cmp(&kind_rank(other)),
        }
    }
}

impl self::Ord for &Value {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self::Ord::cmp(*self, *other)
    }
}

/// Position of the kind of a value in the order of all kinds.
fn kind_rank(value: &Value) -> u8 {
    match value {
        Value::Null => 0,
        Value::Bool(_) => 1,
        Value::Number(_) => 2,
        Value::String(_) => 3,
        Value::Array(_) => 4,
        Value::Object(_) => 5,
    }
}

/// Compares numbers as `f64`, and by their integer value when that is the same.
///
/// Different integers above 2^53 can have the same `f64`.
/// Every number is reduced to one key, so the order stays transitive when integers and floats mix.
fn cmp_numbers(a: &Number, b: &Number) -> Ordering {
    let (a_float, a_integer) = number_key(a);
    let (b_float, b_integer) = number_key(b);
    a_float
        .total_cmp(&b_float)
        .then_with(|| a_integer.cmp(&b_integer))
}

fn number_key(number: &Number) -> (f64, i128) {
    // Adding zero turns -0.0 into 0.0, which is the same number.
    let float = number.as_f64().unwrap_or(f64::NAN) + 0.0;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "only a float with an integer value can tie with an integer"
    )]
    let integer = number.as_i128().unwrap_or(float as i128);
    (float, integer)
}

/// Compares two sequences by their first difference, and by their length when one starts with the other.
fn cmp_sequences<T>(
    a: impl ExactSizeIterator<Item = T>,
    b: impl ExactSizeIterator<Item = T>,
    mut cmp: impl FnMut(T, T) -> Ordering,
) -> Ordering {
    let by_length = a.len().cmp(&b.len());
    a.zip(b)
        .map(|(a, b)| cmp(a, b))
        .find(|ordering| ordering.is_ne())
        .unwrap_or(by_length)
}

#[cfg(test)]
mod test {
    use crate::sort::ValueOrd;
    use pretty_assertions::assert_eq;
    use serde_json::json;
    use std::cmp::Ordering;

    /// Compares every pair, so the order is also checked to be transitive.
    #[test]
    fn value_ord() {
        let ascending = [
            json!(null),
            json!(false),
            json!(true),
            json!(-10.8),
            json!(-10),
            json!(1),
            json!(1.5),
            json!(2),
            // As `f64`, all of these are 2^63.
            json!(9_223_372_036_854_775_807_u64),
            json!(9_223_372_036_854_775_808_f64),
            json!(9_223_372_036_854_775_809_u64),
            json!("a"),
            json!("b"),
            json!([]),
            json!([false, "a"]),
            json!(["a"]),
            json!(["a", "b"]),
            json!({}),
            json!({ "a": 1 }),
            json!({ "a": 1, "b": 1 }),
            json!({ "a": 2 }),
            json!({ "b": 1 }),
        ];
        for (a_rank, a) in ascending.iter().enumerate() {
            for (b_rank, b) in ascending.iter().enumerate() {
                assert_eq!(ValueOrd::cmp(a, b), a_rank.cmp(&b_rank), "{a} and {b}");
            }
        }

        // The same number in two spellings
        for (a, b) in [(json!(1), json!(1.0)), (json!(0), json!(-0.0))] {
            assert_eq!(ValueOrd::cmp(&a, &b), Ordering::Equal, "{a} and {b}");
        }
    }
}
