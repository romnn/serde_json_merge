//! Key-sorting traits for JSON objects.

use super::IndexPath;
use serde_json::{Map, Value};
use std::cmp::Ordering;

/// Sorts object keys using caller-provided path-aware comparisons.
pub trait Sort: Sized {
    /// Sorts keys in place with a stable comparison.
    fn sort_keys_by<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering;

    /// Sorts keys in place with an unstable comparison.
    fn sort_keys_unstable_by<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering;

    /// Recursively sorts keys with a stable comparison.
    fn sort_keys_by_recursive<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering;

    /// Recursively sorts keys with an unstable comparison.
    fn sort_keys_unstable_by_recursive<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering;

    /// Sorts keys in their natural order.
    fn sort_keys(&mut self);

    /// Recursively sorts keys in their natural order.
    fn sort_keys_recursive(&mut self);

    /// Sorts keys in their natural order.
    ///
    /// The keys of an object are unique, so the result is the same as for [`Self::sort_keys`].
    fn sort_keys_unstable(&mut self) {
        self.sort_keys();
    }

    /// Recursively sorts keys in their natural order.
    ///
    /// The keys of an object are unique, so the result is the same as for
    /// [`Self::sort_keys_recursive`].
    fn sort_keys_unstable_recursive(&mut self) {
        self.sort_keys_recursive();
    }

    /// Returns this value after sorting its keys.
    #[must_use]
    fn sorted_keys(mut self) -> Self {
        self.sort_keys();
        self
    }

    /// Returns this value after unstably sorting its keys.
    #[must_use]
    fn sorted_keys_unstable(mut self) -> Self {
        self.sort_keys_unstable();
        self
    }

    /// Returns this value after sorting its keys with `cmp`.
    #[must_use]
    fn sorted_keys_by<F>(mut self, cmp: &mut F) -> Self
    where
        F: FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering,
    {
        self.sort_keys_by(cmp);
        self
    }

    /// Returns this value after unstably sorting its keys with `cmp`.
    #[must_use]
    fn sorted_keys_unstable_by<F>(mut self, cmp: &mut F) -> Self
    where
        F: FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering,
    {
        self.sort_keys_unstable_by(cmp);
        self
    }

    /// Returns this value after recursively sorting its keys.
    #[must_use]
    fn sorted_keys_recursive(mut self) -> Self {
        self.sort_keys_recursive();
        self
    }

    /// Returns this value after recursively unstably sorting its keys.
    #[must_use]
    fn sorted_keys_unstable_recursive(mut self) -> Self {
        self.sort_keys_unstable_recursive();
        self
    }

    /// Returns this value after recursively sorting its keys with `cmp`.
    #[must_use]
    fn sorted_keys_by_recursive<F>(mut self, cmp: &mut F) -> Self
    where
        F: FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering,
    {
        self.sort_keys_by_recursive(cmp);
        self
    }

    /// Returns this value after recursively unstably sorting its keys with `cmp`.
    #[must_use]
    fn sorted_keys_unstable_by_recursive<F>(mut self, cmp: &mut F) -> Self
    where
        F: FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering,
    {
        self.sort_keys_unstable_by_recursive(cmp);
        self
    }
}

fn sort_cmp_wrapper<'a, 'b>(
    a: &'a (String, Value),
    b: &'b (String, Value),
) -> (IndexPath, &'a Value, IndexPath, &'b Value) {
    let ((ak, av), (bk, bv)) = (a, b);
    // clone required :(
    // not possible now because would require 'static
    let ak = IndexPath::new(ak.clone());
    let bk = IndexPath::new(bk.clone());
    (ak, av, bk, bv)
}

/// Applies `cmp` to paths that are relative to `path`.
fn below<F>(
    path: &IndexPath,
    cmp: &mut F,
) -> impl FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering
where
    F: FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering,
{
    |ak, av, bk, bv| cmp(&path.clone().join(ak), av, &path.clone().join(bk), bv)
}

/// Calls `sort` for `map` and every object below it, for the innermost objects first.
///
/// A comparison also gets the values, so the objects inside them have to be sorted before.
fn sort_map(
    path: &IndexPath,
    map: &mut Map<String, Value>,
    sort: &mut impl FnMut(&IndexPath, &mut Map<String, Value>),
) {
    for (key, value) in map.iter_mut() {
        let mut path = path.clone();
        path.add(key.clone());
        sort_objects(&path, value, sort);
    }
    sort(path, map);
}

/// Calls `sort` for every object in `value`, for the innermost objects first.
fn sort_objects(
    path: &IndexPath,
    value: &mut Value,
    sort: &mut impl FnMut(&IndexPath, &mut Map<String, Value>),
) {
    match value {
        Value::Object(map) => sort_map(path, map, sort),
        Value::Array(values) => {
            for (position, value) in values.iter_mut().enumerate() {
                let mut path = path.clone();
                path.add(position);
                sort_objects(&path, value, sort);
            }
        }
        _ => {}
    }
}

impl Sort for Map<String, Value> {
    fn sort_keys(&mut self) {
        // An inherent method comes before a trait method, so this is the sort of `serde_json`.
        Map::sort_keys(self);
    }

    fn sort_keys_recursive(&mut self) {
        Map::sort_keys(self);
        self.values_mut().for_each(Value::sort_all_objects);
    }

    fn sort_keys_by<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering,
    {
        let mut entries: Vec<_> = std::mem::take(self).into_iter().collect();
        entries.sort_by(|a, b| {
            let (ak, av, bk, bv) = sort_cmp_wrapper(a, b);
            cmp(&ak, av, &bk, bv)
        });
        self.extend(entries);
    }

    fn sort_keys_unstable_by<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering,
    {
        let mut entries: Vec<_> = std::mem::take(self).into_iter().collect();
        entries.sort_unstable_by(|a, b| {
            let (ak, av, bk, bv) = sort_cmp_wrapper(a, b);
            cmp(&ak, av, &bk, bv)
        });
        self.extend(entries);
    }

    fn sort_keys_by_recursive<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering,
    {
        sort_map(&IndexPath::empty(), self, &mut |path, map| {
            map.sort_keys_by(&mut below(path, cmp));
        });
    }

    fn sort_keys_unstable_by_recursive<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering,
    {
        sort_map(&IndexPath::empty(), self, &mut |path, map| {
            map.sort_keys_unstable_by(&mut below(path, cmp));
        });
    }
}

impl Sort for Value {
    fn sort_keys(&mut self) {
        if let Value::Object(map) = self {
            map.sort_keys();
        }
    }

    fn sort_keys_recursive(&mut self) {
        self.sort_all_objects();
    }

    fn sort_keys_by<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering,
    {
        if let Value::Object(map) = self {
            map.sort_keys_by(cmp);
        }
    }

    fn sort_keys_unstable_by<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering,
    {
        if let Value::Object(map) = self {
            map.sort_keys_unstable_by(cmp);
        }
    }

    fn sort_keys_by_recursive<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering,
    {
        sort_objects(&IndexPath::empty(), self, &mut |path, map| {
            map.sort_keys_by(&mut below(path, cmp));
        });
    }

    fn sort_keys_unstable_by_recursive<F>(&mut self, cmp: &mut F)
    where
        F: FnMut(&IndexPath, &Value, &IndexPath, &Value) -> Ordering,
    {
        sort_objects(&IndexPath::empty(), self, &mut |path, map| {
            map.sort_keys_unstable_by(&mut below(path, cmp));
        });
    }
}

#[cfg(feature = "preserve_order")]
#[cfg(test)]
#[allow(
    clippy::unreachable,
    reason = "unreachable! in test comparators documents impossible branches"
)]
mod test {
    use super::*;
    use crate::index;
    use crate::sort::ValueOrd;
    use crate::test::assert_eq_ordered;
    use pretty_assertions::assert_eq;
    use serde_json::{Value, json};

    #[test]
    fn sort_keys() {
        let value = json!({
            "a": "a",
            "c": "c",
            "b": "b",
            "d": { "2": "2", "1": "1" },
        });
        let expected = json!({
            "a": "a",
            "b": "b",
            "c": "c",
            "d": { "2": "2", "1": "1" },
        });
        assert_eq_ordered!(&value.clone().sorted_keys(), &expected);
        assert_eq_ordered!(&value.sorted_keys_unstable(), &expected);
    }

    #[test]
    fn sort_keys_by_uses_correct_indices() {
        use std::collections::HashSet;
        use std::{cell::RefCell, rc::Rc};

        let mut value = json!({
            "a": "a",
            "c": "c",
            "b": "b",
            "d": { "2": "2", "1": "1" },
        });
        let expected: HashSet<IndexPath> =
            HashSet::from_iter([index!("a"), index!("c"), index!("b"), index!("d")]);
        let indices = Rc::new(RefCell::new(HashSet::new()));
        let mut cmp = |ak: &IndexPath, _av: &Value, bk: &IndexPath, _bv: &Value| {
            indices.borrow_mut().extend([ak.clone(), bk.clone()]);
            Ord::cmp(ak, bk)
        };

        value.clone().sort_keys_by(&mut cmp);
        assert_eq!(&*indices.borrow(), &expected);
        indices.borrow_mut().clear();
        value.sort_keys_unstable_by(&mut cmp);
        assert_eq!(&*indices.borrow(), &expected);
    }

    #[test]
    fn sort_keys_recursive() {
        let value = json!({
            "a": "a",
            "c": "c",
            "b": "b",
            "d": { "2": "2", "1": "1" },
        });
        let expected = json!({
            "a": "a",
            "b": "b",
            "c": "c",
            "d": { "1": "1", "2": "2" },
        });
        assert_eq_ordered!(&value.clone().sorted_keys_recursive(), &expected);
        assert_eq_ordered!(&value.sorted_keys_unstable_recursive(), &expected);
    }

    #[test]
    fn sort_keys_by_recursive_uses_correct_indices() {
        use std::collections::HashSet;
        use std::{cell::RefCell, rc::Rc};

        let mut value = json!({
            "a": "a",
            "c": "c",
            "b": "b",
            "d": { "2": "2", "1": "1" },
        });
        let expected: HashSet<IndexPath> = HashSet::from_iter([
            index!("a"),
            index!("c"),
            index!("b"),
            index!("d"),
            index!("d", "2"),
            index!("d", "1"),
        ]);
        let indices = Rc::new(RefCell::new(HashSet::new()));
        let mut cmp = |ak: &IndexPath, _av: &Value, bk: &IndexPath, _bv: &Value| {
            indices.borrow_mut().extend([ak.clone(), bk.clone()]);
            Ord::cmp(ak, bk)
        };

        value.clone().sort_keys_by_recursive(&mut cmp);
        assert_eq!(&*indices.borrow(), &expected);
        indices.borrow_mut().clear();
        value.sort_keys_unstable_by_recursive(&mut cmp);
        assert_eq!(&*indices.borrow(), &expected);
    }

    #[test]
    fn sort_keys_by_recursive_custom_ordering_reversed() {
        let value = json!({
            "a": "a",
            "c": "c",
            "b": "b",
            "d": { "2": "2", "1": "1" },
        });
        let mut cmp = |ak: &IndexPath, _av: &Value, bk: &IndexPath, _bv: &Value| {
            assert!(ak.is_object_key());
            assert!(bk.is_object_key());
            Ord::cmp(bk, ak)
        };
        let expected = json!({
            "d": { "2": "2", "1": "1" },
            "c": "c",
            "b": "b",
            "a": "a",
        });
        assert_eq_ordered!(&value.clone().sorted_keys_by_recursive(&mut cmp), &expected);
        assert_eq_ordered!(
            &value.sorted_keys_unstable_by_recursive(&mut cmp),
            &expected
        );
    }

    #[test]
    fn sort_keys_by_recursive_custom_ordering_by_value() {
        let value = json!({
            "b": "a",
            "a": "c",
            "d": "b",
            "x": { "1": "2", "2": "1" },
        });
        let mut cmp = |ak: &IndexPath, av: &Value, bk: &IndexPath, bv: &Value| {
            assert!(ak.is_object_key());
            assert!(bk.is_object_key());
            // sort by string values
            match (av, bv) {
                (Value::String(a), Value::String(b)) => Ord::cmp(a, b),
                (Value::String(_), _) => Ordering::Less,
                (_, Value::String(_)) => Ordering::Greater,
                _ => unreachable!(),
            }
        };
        let expected = json!({
            "b": "a",
            "d": "b",
            "a": "c",
            "x": { "2": "1", "1": "2" },
        });
        assert_eq_ordered!(&value.clone().sorted_keys_by_recursive(&mut cmp), &expected);
        assert_eq_ordered!(
            &value.sorted_keys_unstable_by_recursive(&mut cmp),
            &expected
        );
    }

    /// A comparison of the values sees the objects below them in their final order.
    #[test]
    fn sort_keys_by_recursive_sorts_inner_objects_first() {
        let value = json!({
            "a": { "z": 1, "b": 1 },
            "b": { "c": 1 },
        });
        // The outer keys go by their value, the largest first, and the inner ones by their name.
        let mut cmp = |ak: &IndexPath, av: &Value, bk: &IndexPath, bv: &Value| {
            if ak.depth() == 1 {
                ValueOrd::cmp(bv, av)
            } else {
                Ord::cmp(ak, bk)
            }
        };
        assert_eq_ordered!(
            value.sorted_keys_by_recursive(&mut cmp),
            json!({
                "b": { "c": 1 },
                "a": { "b": 1, "z": 1 },
            })
        );
    }
}
