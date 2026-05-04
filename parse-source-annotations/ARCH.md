# parse-source-annotations Architecture

## `@area PSA`
The shared parser mechanics crate for source-native annotations.

### `@module PSA.SYNTAX`
Defines neutral source annotation line parsing and Markdown line classification without assigning product meaning to consumer tags.

### `@module PSA.TESTS`
Exercises directive boundaries, Markdown annotation line forms, declaration-capable forms, code span handling, fence detection, and tag-like boundaries.
