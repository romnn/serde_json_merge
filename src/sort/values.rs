//! Value-sorting traits for JSON arrays.

use super::sortable_value::Ord as ValueOrd;
use serde_json::Value;
use std::cmp::Ordering;

/// Sorts array values using caller-provided comparisons.
pub trait Sort: Sized {
    /// Sorts array values in place with a stable comparison.
    fn sort_values_by<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&Value, &Value) -> Ordering;

    /// Sorts array values in place with an unstable comparison.
    fn sort_values_unstable_by<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&Value, &Value) -> Ordering;

    /// Recursively sorts array values with a stable comparison.
    fn sort_values_by_recursive<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&Value, &Value) -> Ordering;

    /// Recursively sorts array values with an unstable comparison.
    fn sort_values_unstable_by_recursive<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&Value, &Value) -> Ordering;

    /// Sorts array values in their natural order.
    fn sort_values(&mut self) {
        self.sort_values_by(&mut |a: &Value, b: &Value| ValueOrd::cmp(a, b));
    }

    /// Sorts array values in their natural order using an unstable sort.
    fn sort_values_unstable(&mut self) {
        self.sort_values_unstable_by(&mut |a: &Value, b: &Value| ValueOrd::cmp(a, b));
    }

    /// Returns this value after sorting its array values.
    #[must_use]
    fn sorted_values(mut self) -> Self {
        self.sort_values();
        self
    }

    /// Returns this value after unstably sorting its array values.
    #[must_use]
    fn sorted_values_unstable(mut self) -> Self {
        self.sort_values_unstable();
        self
    }

    /// Returns this value after sorting its array values with `cmp`.
    #[must_use]
    fn sorted_values_by<F>(mut self, cmp: &mut F) -> Self
    where
        F: FnMut(&Value, &Value) -> Ordering,
    {
        self.sort_values_by(cmp);
        self
    }

    /// Returns this value after unstably sorting its array values with `cmp`.
    #[must_use]
    fn sorted_values_unstable_by<F>(mut self, cmp: &mut F) -> Self
    where
        F: FnMut(&Value, &Value) -> Ordering,
    {
        self.sort_values_unstable_by(cmp);
        self
    }

    /// Recursively sorts array values in their natural order.
    fn sort_values_recursive(&mut self) {
        self.sort_values_by_recursive(&mut |a: &Value, b: &Value| ValueOrd::cmp(a, b));
    }

    /// Recursively sorts array values in natural order using an unstable sort.
    fn sort_values_unstable_recursive(&mut self) {
        self.sort_values_unstable_by_recursive(&mut |a: &Value, b: &Value| ValueOrd::cmp(a, b));
    }

    /// Returns this value after recursively sorting its array values.
    #[must_use]
    fn sorted_values_recursive(mut self) -> Self {
        self.sort_values_recursive();
        self
    }

    /// Returns this value after recursively unstably sorting its array values.
    #[must_use]
    fn sorted_values_unstable_recursive(mut self) -> Self {
        self.sort_values_unstable_recursive();
        self
    }

    /// Returns this value after recursively sorting its array values with `cmp`.
    #[must_use]
    fn sorted_values_by_recursive<F>(mut self, cmp: &mut F) -> Self
    where
        F: FnMut(&Value, &Value) -> Ordering,
    {
        self.sort_values_by_recursive(cmp);
        self
    }

    /// Returns this value after recursively unstably sorting its array values with `cmp`.
    #[must_use]
    fn sorted_values_unstable_by_recursive<F>(mut self, cmp: &mut F) -> Self
    where
        F: FnMut(&Value, &Value) -> Ordering,
    {
        self.sort_values_unstable_by_recursive(cmp);
        self
    }
}

impl Sort for Value {
    #[inline]
    fn sort_values_by<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&Value, &Value) -> Ordering,
    {
        if let Value::Array(arr) = self {
            arr.sort_by(cmp);
        }
    }

    #[inline]
    fn sort_values_unstable_by<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&Value, &Value) -> Ordering,
    {
        if let Value::Array(arr) = self {
            arr.sort_unstable_by(cmp);
        }
    }

    #[inline]
    fn sort_values_by_recursive<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&Value, &Value) -> Ordering,
    {
        sort_arrays(self, &mut |values| values.sort_by(&mut *cmp));
    }

    #[inline]
    fn sort_values_unstable_by_recursive<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&Value, &Value) -> Ordering,
    {
        sort_arrays(self, &mut |values| values.sort_unstable_by(&mut *cmp));
    }
}

/// Calls `sort` for every array below `value`, for the innermost arrays first.
///
/// The arrays inside an array decide its order, so they have to be sorted before it.
fn sort_arrays(value: &mut Value, sort: &mut impl FnMut(&mut Vec<Value>)) {
    match value {
        Value::Array(values) => {
            for value in values.iter_mut() {
                sort_arrays(value, sort);
            }
            sort(values);
        }
        Value::Object(map) => {
            for value in map.values_mut() {
                sort_arrays(value, sort);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::sort::ValueOrd;
    use crate::test::assert_eq_ordered;
    use pretty_assertions::assert_eq;
    use serde_json::json;

    #[test]
    fn sort_values() {
        let value = json!({
            "a": "a",
            "c": "c",
            "d": [3, 2, 1],
            "b": { "1": "2", "2": "1" },
        });
        let expected = json!({
            "a": "a",
            "c": "c",
            "d": [3, 2, 1],
            "b": { "1": "2", "2": "1" },
        });
        assert_eq!(&value.clone().sorted_values(), &expected);
        assert_eq!(&value.sorted_values_unstable(), &expected);
    }

    #[test]
    fn sort_values_recursive() {
        let value = json!({
            "a": "a",
            "c": "c",
            "d": [3, 2, 1],
            "b": { "1": "2", "2": "1" },
        });
        let expected = json!({
            "a": "a",
            "c": "c",
            "d": [1, 2, 3],
            "b": { "1": "2", "2": "1" },
        });
        assert_eq!(&value.clone().sorted_values_recursive(), &expected);
        assert_eq!(&value.sorted_values_unstable_recursive(), &expected);
    }

    #[test]
    fn sort_values_by_recursive_custom_ordering_reversed() {
        let value = json!({
            "a": "a",
            "c": "c",
            "b": [1, 2, 3],
            "d": { "2": "1", "1": "2" },
        });
        let mut cmp = |a: &Value, b: &Value| ValueOrd::cmp(b, a);
        let expected = json!({
            "a": "a",
            "c": "c",
            "b": [3, 2, 1],
            "d": { "2": "1", "1": "2" },
        });
        assert_eq_ordered!(
            value.clone().sorted_values_by_recursive(&mut cmp),
            &expected
        );
        assert_eq_ordered!(
            value.sorted_values_unstable_by_recursive(&mut cmp),
            &expected
        );
    }

    #[test]
    fn sort_values_by_recursive_custom_ordering_by_value() {
        let value = json!({
            "x": [ ["b", "b"], ["c"], ["a", "a", "a"], false, "test" ],
        });
        let expected_default = json!({
            "x": [ false, "test", ["a", "a", "a"], ["b", "b"], ["c"] ],
        });
        assert_eq!(&value.clone().sorted_values_recursive(), &expected_default);
        assert_eq!(
            &value.clone().sorted_values_unstable_recursive(),
            &expected_default
        );

        let mut cmp = |a: &Value, b: &Value| {
            // sort arrays by length
            match (a, b) {
                (Value::Array(a), Value::Array(b)) => Ord::cmp(&a.len(), &b.len()),
                _ => ValueOrd::cmp(a, b),
            }
        };
        let expected_custom_cmp = json!({
            "x": [ false, "test", ["c"], ["b", "b"], ["a", "a", "a"] ],
        });
        assert_eq!(
            &value.clone().sorted_values_by_recursive(&mut cmp),
            &expected_custom_cmp
        );
        assert_eq!(
            &value.sorted_values_unstable_by_recursive(&mut cmp),
            &expected_custom_cmp
        );
    }

    /// The arrays inside an array decide its order, so they have to be sorted first.
    #[test]
    fn sort_values_recursive_sorts_inner_arrays_first() {
        let expected = json!([[1, 2], [1, 3]]);
        for value in [
            json!([[2, 1], [1, 3]]),
            json!([[3, 1], [1, 2]]),
            expected.clone(),
        ] {
            assert_eq!(&value.clone().sorted_values_recursive(), &expected);
            assert_eq!(&value.sorted_values_unstable_recursive(), &expected);
        }

        // Arrays inside objects
        assert_eq!(
            json!([{ "t": ["z", "a"] }, { "t": ["b"] }]).sorted_values_recursive(),
            json!([{ "t": ["a", "z"] }, { "t": ["b"] }])
        );
    }

    /// These integers are the same number as `f64`.
    #[test]
    fn sort_values_orders_large_integers() {
        let value = json!([
            1_234_567_890_123_456_789_u64,
            1_234_567_890_123_456_788_u64,
            1_234_567_890_123_456_787_u64
        ]);
        let expected = json!([
            1_234_567_890_123_456_787_u64,
            1_234_567_890_123_456_788_u64,
            1_234_567_890_123_456_789_u64
        ]);
        assert_eq!(value.sorted_values(), expected);
    }
}
