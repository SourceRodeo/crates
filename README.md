# SourceRodeo Crates

Shared Rust crates used by SourceRodeo projects.

## Crates

- `parse-source-annotations`: parser mechanics for source-native annotation lines.

## Cargo Dependencies

Downstream projects should depend on packages from this workspace by package name
and a crate-scoped tag:

```toml
parse-source-annotations = {
  git = "https://github.com/SourceRodeo/crates",
  package = "parse-source-annotations",
  tag = "parse-source-annotations-v0.1.0"
}
```
