## serde_json_merge

[<img alt="lint status" src="https://img.shields.io/github/actions/workflow/status/romnn/serde_json_merge/lint.yaml?branch=main&label=lint">](https://github.com/romnn/serde_json_merge/actions/workflows/lint.yaml)
[<img alt="test status" src="https://img.shields.io/github/actions/workflow/status/romnn/serde_json_merge/test.yaml?branch=main&label=test">](https://github.com/romnn/serde_json_merge/actions/workflows/test.yaml)
[<img alt="benchmarks" src="https://img.shields.io/github/actions/workflow/status/romnn/serde_json_merge/bench.yaml?branch=main&label=bench">](https://romnn.github.io/serde_json_merge/)
[<img alt="crates.io" src="https://img.shields.io/crates/v/serde_json_merge">](https://crates.io/crates/serde_json_merge)
[<img alt="docs.rs" src="https://img.shields.io/docsrs/serde_json_merge/latest?label=docs.rs">](https://docs.rs/serde_json_merge)

Merge, index, iterate, and sort a `serde_json::Value` (recursively).

```toml
[dependencies]
serde_json_merge = "0"
```

```rust
use serde_json::json;
use serde_json_merge::{Dfs, Index, Merge};

let mut config = json!({ "server": { "host": "localhost", "port": 80 } });
config.merge_recursive::<Dfs>(&json!({ "server": { "port": 8080 }, "debug": true }));

assert_eq!(
    config,
    json!({ "server": { "host": "localhost", "port": 8080 }, "debug": true })
);
assert_eq!(config.get_path("server/port"), Some(&json!(8080)));
```

Sorting needs the `sort` feature:

```toml
serde_json_merge = { version = "0", features = ["sort"] }
```

```rust
use serde_json::json;
use serde_json_merge::Sort;

let sorted = json!({ "b": [3, 1, 2], "a": 1 }).sorted_recursive();

assert_eq!(sorted.to_string(), r#"{"a":1,"b":[1,2,3]}"#);
```

`sort` also turns on `preserve_order` of `serde_json`, which keeps the object keys of the whole program in the order they were added. That feature can be enabled alone, too. Without either, objects are ordered by key.

The [documentation](https://docs.rs/serde_json_merge) covers unions, custom merge and sort functions, and iterating over a value and its paths.

#### Development

```bash
mise install

# see a list of development tasks such as `test`, `bench`, or `lint`
task --list
```

Benchmark reports are available [here](https://romnn.github.io/serde_json_merge/).

#### Acknowledgements

After I wrote this crate for another project and decided to publish it, I found [json_value_merge](https://crates.io/crates/json_value_merge).
