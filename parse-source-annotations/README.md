# parse-source-annotations

`parse-source-annotations` is a small Rust crate for shared source-native annotation parser mechanics.

It intentionally stays below product semantics: consumers decide what tags such as `@todo`, `@spec`, `@module`, or `@verifies` mean. This crate classifies line-level syntax, directive boundaries, Markdown annotation forms, whole-line code spans, and Markdown fence starts.

During local development, sibling consumers can use a path dependency such as:

```toml
parse-source-annotations = { path = "../crates/parse-source-annotations" }
```

For source-distributed builds, pin this repository directly or recreate the same sibling checkout layout.
