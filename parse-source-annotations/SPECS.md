# parse-source-annotations Product Specs

## `@group PSA`
parse-source-annotations product behavior.

### `@spec PSA.DIRECTIVE_BOUNDARY`
parse-source-annotations recognizes directive keywords only at line start with an exact end or whitespace boundary, so `@todo` matches `@todo ITEM` but not `@today`.

### `@spec PSA.TAG_BOUNDARY`
parse-source-annotations recognizes line-start `@...` and `\...` tag-like boundaries when the tag marker is followed by an ASCII alphabetic character.

### `@spec PSA.MARKDOWN_LINE_FORMS`
parse-source-annotations classifies non-empty Markdown annotation lines as bare text, Markdown heading text, list item text, or blockquote text before consumer-specific semantics are applied.

### `@spec PSA.MARKDOWN_DECLARATION_FORMS`
parse-source-annotations treats bare lines and Markdown heading lines as declaration-capable Markdown annotation forms, while list items and blockquotes are not declaration-capable by default.

### `@spec PSA.WHOLE_LINE_CODE_SPANS`
parse-source-annotations unwraps whole-line Markdown code spans around annotation text without stripping inline code spans inside the text.

### `@spec PSA.MARKDOWN_FENCES`
parse-source-annotations recognizes Markdown code fence openers using leading optional whitespace followed by triple backticks or tildes.
