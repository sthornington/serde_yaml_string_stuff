---
title: "Dynamic YAML Scalar Parsing in Rust"
subtitle: "Preserving ticker-like plain scalars such as 1E3"
author: "Codex research notes"
date: "2026-05-14"
geometry: margin=1in
fontsize: 11pt
---

# Summary

The requirement is to read YAML from read-only storage where ticker symbols may
look like YAML numbers. For example:

```yaml
x:
  s: 1E3
```

If the YAML is decoded directly into a typed Serde struct, both `serde_yaml` and
`serde_norway` can decode `s` as the literal Rust string `"1E3"` when the target
field is `String`.

That does not solve dynamic access. When parsed into a typical Serde-style
`Value`, the unquoted scalar is resolved before the accessor sees it. In local
tests, both `serde_yaml::Value` and `serde_norway::Value` converted `1E3` into a
floating-point number:

```text
Number(1000.0)
```

After that resolution, accessor-site conversion such as
`from_value::<String>(value["x"]["s"].clone())` fails because the dynamic value
is already a number, not a string. A manual fallback can only stringify the
parsed numeric value, producing `"1000.0"` rather than the original ticker
symbol `"1E3"`.

Therefore, the right approach is not a Serde `Value`. Use a YAML parser or DOM
that preserves raw scalar representation, then apply application-level typing at
the accessor site.

# Recommended Options

## Option 1: `fyaml`

`fyaml` provides a DOM-oriented API with path navigation and scalar accessors.
Its `Document`/`NodeRef` API can return the raw scalar string at the accessor
site.

Example shape:

```rust
let doc = fyaml::Document::parse_str(input)?;
let ticker = doc.at_path("/x/s").unwrap().scalar_str()?;
assert_eq!(ticker, "1E3");
```

Local probe result:

```text
fyaml Document scalar_str: "1E3"
```

Pros:

- Ergonomic dynamic path access.
- Can return scalar text without forcing a YAML numeric type.
- Useful when the application wants to apply its own schema after locating a
  path.

Cons:

- It is a wrapper over C `libfyaml`, not a pure Rust parser.
- The crate documentation describes the crate as early-development and not
  widely audited.

Source:

- <https://docs.rs/fyaml/latest/fyaml/>

## Option 2: `saphyr` with `early_parse(false)`

`saphyr` is a pure Rust YAML 1.2 parser. By default it parses core-schema
scalars early, but its loader exposes an `early_parse(false)` setting. With
early parsing disabled, scalar nodes use the `Representation` variant, which
preserves the raw scalar text, style, and tag.

Example shape:

```rust
use saphyr::{Yaml, YamlLoader};
use saphyr_parser::{BufferedInput, Parser};

let mut parser = Parser::new(BufferedInput::new(input.chars()));
let mut loader = YamlLoader::<Yaml>::default();
loader.early_parse(false);
parser.load(&mut loader, true)?;
let doc = loader.into_documents().remove(0);
```

The scalar can then be read from:

```rust
Yaml::Representation(text, style, tag)
```

Local probe result:

```text
saphyr early_parse(false): "1E3"
```

Pros:

- Pure Rust.
- Explicit support for skipping early scalar parsing.
- Preserves scalar representation, style, and tags.

Cons:

- With early parsing disabled, mapping keys are also stored as
  `Representation`, so ordinary string indexing may not work directly.
- You will likely want a small wrapper/helper for path lookup and scalar
  extraction.

Sources:

- <https://docs.rs/saphyr/latest/saphyr/struct.YamlLoader.html>
- <https://docs.rs/saphyr/latest/saphyr/enum.Yaml.html>

## Option 3: `yamp`

`yamp` is a minimal YAML parser whose crate description explicitly says it
treats all values as strings.

Example shape:

```rust
let doc = yamp::parse(input)?;
let ticker = doc.get("x").unwrap().get("s").unwrap().as_str().unwrap();
assert_eq!(ticker, "1E3");
```

Local probe result:

```text
yamp as_str: "1E3"
```

Pros:

- Very direct match for the ticker-symbol use case.
- Simple dynamic API.
- Avoids YAML core-schema numeric coercion entirely.

Cons:

- Young and minimal crate, currently `0.1.0`.
- Likely less suitable if the input uses the full YAML feature set.

Source:

- <https://docs.rs/yamp/latest/yamp/>

# Event-Stream Options

## `yaml-rust2`

`yaml-rust2` exposes a low-level parser event stream. Its scalar event carries
the raw scalar as a `String`:

```rust
Event::Scalar(String, TScalarStyle, usize, Option<Tag>)
```

This is useful if the application can process YAML as events or build a custom
tree. It is less convenient than a ready DOM for path-based access.

Source:

- <https://docs.rs/yaml-rust2/latest/yaml_rust2/parser/enum.Event.html>

## `rust-yaml`

`rust-yaml` also has parser events where scalar events carry string data, tag,
and style. This may work for a custom extractor, but it appears less mature than
the options above.

Source:

- <https://docs.rs/rust-yaml/latest/rust_yaml/parser/events/enum.EventType.html>

# Not Recommended For This Dynamic Case

Serde-backed `Value` crates are not a good fit when the raw scalar text must be
preserved dynamically.

This includes:

- `serde_yaml::Value`
- `serde_norway::Value`
- `serde_yaml_ng::Value`
- `yaml_serde::Value`
- similar Serde YAML `Value` implementations

These crates are designed around the Serde data model. Once the input is parsed
as a dynamic value, plain scalars are generally resolved into variants such as
`Number`, `Bool`, `Null`, or `String`. For `1E3`, the original spelling is lost
when it becomes a numeric value.

Source:

- <https://docs.rs/yaml_serde/latest/yaml_serde/value/enum.Value.html>

# Practical Recommendation

Use `fyaml::Document` if the C dependency is acceptable and the priority is an
ergonomic DOM with path lookup:

```rust
let ticker = doc.at_path("/x/s").unwrap().scalar_str()?;
```

Use `saphyr` with `early_parse(false)` if pure Rust is more important and you
can wrap the representation-based DOM with a small helper:

```rust
loader.early_parse(false);
```

Avoid Serde `Value` for this workflow. It is excellent when the target Rust type
is known during deserialization, but it is too late for preserving ticker-like
plain scalars after a dynamic parse has already resolved them as numbers.
