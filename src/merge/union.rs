//! Union operations that preserve values while combining JSON structures.

use super::Merge;
use crate::index::Path as IndexPath;
use crate::iter::Traverser;
use serde_json::Value;
use std::borrow::Borrow;

/// Combines multiple JSON values without overwriting existing non-null values.
pub trait Union: Sized {
    /// Unions every value from `iter` using the default policy.
    ///
    /// The union of no values is null.
    #[must_use]
    fn union_all<T, V>(iter: impl IntoIterator<Item = V>) -> Self
    where
        T: Traverser,
        V: Borrow<Value>;

    /// Unions every value from `iter` using a caller-provided policy.
    ///
    /// The policy combines each further value with the first one.
    /// The union of no values is null.
    #[must_use]
    fn union_all_by<T, V, F>(iter: impl IntoIterator<Item = V>, union: &mut F) -> Self
    where
        T: Traverser,
        V: Borrow<Value>,
        F: FnMut(&IndexPath, &mut Value, Option<&Value>) -> bool;

    /// Unions immediate children from `other` into this value.
    ///
    /// When both values have an object under the same key, this one stays as it is.
    fn union<T>(&mut self, other: &Self)
    where
        T: Traverser;

    /// Unions all descendants from `other` into this value.
    fn union_recursive<T>(&mut self, other: &Self)
    where
        T: Traverser;

    /// Returns this value after unioning immediate children from `other`.
    #[inline]
    #[must_use]
    fn into_union<T>(mut self, other: &Self) -> Self
    where
        T: Traverser,
    {
        self.union::<T>(other);
        self
    }

    /// Returns this value after recursively unioning `other`.
    #[inline]
    #[must_use]
    fn into_union_recursive<T>(mut self, other: &Self) -> Self
    where
        T: Traverser,
    {
        self.union_recursive::<T>(other);
        self
    }
}

impl Union for Value {
    #[inline]
    fn union_all<T, V>(values: impl IntoIterator<Item = V>) -> Self
    where
        T: Traverser,
        V: Borrow<Value>,
    {
        Self::union_all_by::<T, V, _>(values, &mut union_func)
    }

    #[inline]
    fn union_all_by<T, V, F>(values: impl IntoIterator<Item = V>, union: &mut F) -> Self
    where
        T: Traverser,
        V: Borrow<Value>,
        F: FnMut(&IndexPath, &mut Value, Option<&Value>) -> bool,
    {
        let mut values = values.into_iter();
        let mut result = values
            .next()
            .map_or(Value::Null, |first| first.borrow().clone());
        for value in values {
            result.merge_by_recursive::<T, F>(value.borrow(), union);
        }
        result
    }

    #[inline]
    fn union<T>(&mut self, other: &Self)
    where
        T: Traverser,
    {
        self.merge_by::<T, _>(other, &mut |idx, this, other| match (&*this, other) {
            // The traversal ends here, so nothing would fill in the keys of a nested object.
            (Value::Object(_), Some(Value::Object(_))) if idx.depth() == 1 => false,
            _ => union_func(idx, this, other),
        });
    }

    #[inline]
    fn union_recursive<T>(&mut self, other: &Self)
    where
        T: Traverser,
    {
        self.merge_by_recursive::<T, _>(other, &mut union_func);
    }
}

fn union_func(_idx: &IndexPath, this: &mut Value, other: Option<&Value>) -> bool {
    match (this, other) {
        // add new fields when merging two objects
        (&mut Value::Object(ref mut res), Some(Value::Object(other))) => {
            for k in other.keys() {
                res.entry(k.clone()).or_insert(Value::Null);
            }
            true
        }
        // extend array with other array
        (&mut Value::Array(ref mut this), Some(Value::Array(other))) => {
            this.extend(other.clone());
            false
        }
        // never merge in NULL
        (_, Some(&Value::Null)) => false,
        // always merge NULL values
        (this @ &mut Value::Null, Some(other)) => {
            *this = other.clone();
            false
        }
        _ => false,
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::iter::dfs::Dfs;
    use itertools::Itertools;
    use pretty_assertions::assert_eq;
    use serde_json::{Value, json};

    #[test]
    fn union_all_custom_func() {
        let items = [
            json!({
                "title": "This is a title",
                "person" : {
                    "firstName" : "John",
                    "lastName" : "Doe"
                },
                "cities": [ "london", "paris" ]
            }),
            json!({
                "person" : {
                    "firstName" : "John",
                },
            }),
            json!({
                "another" : 1,
            }),
            json!({
                "another" : {
                    "another" : 2,
                },
            }),
            json!({
                "person" : {
                    "firstName" : {
                        "test": "John",
                    },
                    "gender" : {
                        "important": false,
                    },
                },
            }),
        ];

        let expected = json!({
            "title": "This is a title",
            "person" : {
                "lastName" : "Doe",
                "firstName" : {
                    "test": "John",
                },
                "gender" : {
                    "important": false,
                },
            },
            "cities": [ "london", "paris" ],
            "another" : {
                "another" : 2,
            },
        });

        let mut custom_union_func =
            |_idx: &IndexPath, this: &mut Value, other: Option<&Value>| -> bool {
                #[expect(
                    clippy::match_same_arms,
                    reason = "separate arms document distinct merge policies"
                )]
                match (this, other) {
                    // add new fields when merging two objects
                    (&mut Value::Object(ref mut this), Some(Value::Object(other))) => {
                        for k in other.keys() {
                            this.entry(k.clone()).or_insert(Value::Null);
                        }
                        true
                    }
                    // never overwrite objects
                    (Value::Object(_), Some(_)) => false,
                    // always overwrite non-objects with objects
                    (this, Some(other @ &Value::Object(_))) => {
                        *this = other.clone();
                        false
                    }
                    // never overwrite with NULL
                    (_, Some(&Value::Null)) => false,
                    // always overwrite NULL
                    (this @ &mut Value::Null, Some(other)) => {
                        *this = other.clone();
                        false
                    }
                    // this and other are not objects and other is not NULL
                    (this, Some(other)) => {
                        *this = other.clone();
                        false
                    }
                    _ => false,
                }
            };

        let len = items.len();
        for perm in items.into_iter().permutations(len) {
            let union: Value = Union::union_all_by::<Dfs, _, _>(&perm, &mut custom_union_func);
            assert_eq!(&union, &expected);
        }
    }

    #[test]
    fn union_recursive_complex() {
        let base = json!({
            "title": "This is a title",
            "person" : {
                "firstName" : "John",
                "lastName" : "Doe"
            },
            "cities": [ "london", "paris" ]
        });
        let merge = json!({
            "title": "",
            "person" : {
                "firstName" : "",
                "lastName" : "",
                "new" : "this field is new"
            },
            "cities": [ "london" ],
            "new": [ "this is new" ],
        });

        let expected = json!({
            "title": "This is a title",
            "person" : {
                "firstName" : "John",
                "lastName" : "Doe",
                "new" : "this field is new"
            },
            "cities": [ "london", "paris", "london" ],
            "new": [ "this is new" ],
        });
        assert_eq!(&base.into_union_recursive::<Dfs>(&merge), &expected);
    }

    #[test]
    fn union_keeps_nested_objects() {
        let base = json!({ "db": { "host": "a" }, "empty": null });
        let other = json!({ "db": { "user": "u" }, "empty": { "a": 1 }, "new": { "b": 2 } });
        assert_eq!(
            base.into_union::<Dfs>(&other),
            json!({ "db": { "host": "a" }, "empty": { "a": 1 }, "new": { "b": 2 } })
        );
    }

    #[test]
    fn union_all_keeps_values_that_are_no_objects() {
        assert_eq!(
            Value::union_all::<Dfs, _>([json!([1]), json!([2])]),
            json!([1, 2])
        );
        assert_eq!(
            Value::union_all::<Dfs, _>([json!(null), json!("a"), json!("b")]),
            json!("a")
        );
        assert_eq!(Value::union_all::<Dfs, Value>([]), json!(null));
    }
}
