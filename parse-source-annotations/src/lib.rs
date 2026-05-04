//! Shared parser mechanics for source-native annotations.
//!
//! This crate classifies annotation-like lines without assigning product
//! semantics to the annotation vocabulary.

// @fileimplements PSA.SYNTAX

/// Markdown shape for an annotation-like line after leading Markdown structure is
/// stripped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkdownAnnotationForm {
    Bare,
    Heading,
    ListItem,
    BlockQuote,
}

/// A non-empty Markdown line normalized for annotation parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarkdownAnnotationLine<'a> {
    pub form: MarkdownAnnotationForm,
    pub text: &'a str,
}

/// A markdown link whose destination uses the `special://KIND/ID` route shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpecialMarkdownLink<'a> {
    pub label: &'a str,
    pub target: SpecialLinkTarget<'a>,
    pub span: TextSpan,
    pub label_span: TextSpan,
}

/// A markdown link whose destination starts with `special://`, whether or not
/// the route target parsed successfully.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpecialMarkdownLinkCandidate<'a> {
    pub label: &'a str,
    pub uri: &'a str,
    pub target: Option<SpecialLinkTarget<'a>>,
    pub span: TextSpan,
    pub label_span: TextSpan,
}

/// Parsed `special://KIND/ID` link target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpecialLinkTarget<'a> {
    pub kind: &'a str,
    pub id: &'a str,
}

/// Byte span in a single source string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextSpan {
    pub start: usize,
    pub end: usize,
}

/// Return the rest of a directive line when `line` starts with `directive` and
/// the directive is followed by either line end or whitespace.
pub fn directive_rest<'a>(line: &'a str, directive: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(directive)?;
    if rest.is_empty() {
        return Some("");
    }
    let mut chars = rest.chars();
    match chars.next() {
        Some(ch) if ch.is_whitespace() => Some(chars.as_str().trim()),
        _ => None,
    }
}

/// Return true when `trimmed` starts with a source annotation marker such as
/// `@todo` or `\module`.
pub fn starts_with_tag_like_boundary(trimmed: &str) -> bool {
    let mut chars = trimmed.chars();
    matches!(chars.next(), Some('@' | '\\'))
        && chars
            .next()
            .map(|ch| ch.is_ascii_alphabetic())
            .unwrap_or(false)
}

/// Return true when `line` starts a Markdown fenced code block.
pub fn starts_markdown_fence(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("```") || trimmed.starts_with("~~~")
}

/// Return the parsed target when `uri` has the `special://KIND/ID` route shape.
pub fn special_link_target(uri: &str) -> Option<SpecialLinkTarget<'_>> {
    let rest = uri.strip_prefix("special://")?;
    let (kind, id) = rest.split_once('/')?;
    if kind.is_empty() || id.trim().is_empty() {
        return None;
    }
    Some(SpecialLinkTarget { kind, id })
}

/// Collect simple inline markdown links that target `special://KIND/ID`.
///
/// This intentionally recognizes the common `[label](target)` shape and returns
/// byte spans so consumers can rewrite or validate without owning the shared
/// syntax mechanics. It does not try to be a full CommonMark parser.
pub fn special_markdown_links(line: &str) -> Vec<SpecialMarkdownLink<'_>> {
    special_markdown_link_candidates(line)
        .into_iter()
        .filter_map(|candidate| {
            candidate.target.map(|target| SpecialMarkdownLink {
                label: candidate.label,
                target,
                span: candidate.span,
                label_span: candidate.label_span,
            })
        })
        .collect()
}

/// Collect simple inline markdown links whose destinations start with
/// `special://`, including malformed Special links.
pub fn special_markdown_link_candidates(line: &str) -> Vec<SpecialMarkdownLinkCandidate<'_>> {
    let mut links = Vec::new();
    let mut cursor = 0;

    while let Some(open_rel) = line[cursor..].find('[') {
        let open = cursor + open_rel;
        if is_inside_inline_code_span(line, open) {
            cursor = open + 1;
            continue;
        }
        let Some(close_rel) = line[open + 1..].find("](") else {
            break;
        };
        let close = open + 1 + close_rel;
        let target_start = close + 2;
        let Some(target_end_rel) = line[target_start..].find(')') else {
            break;
        };
        let target_end = target_start + target_end_rel;
        let uri = &line[target_start..target_end];
        if uri.starts_with("special://") {
            links.push(SpecialMarkdownLinkCandidate {
                label: &line[open + 1..close],
                uri,
                target: special_link_target(uri),
                span: TextSpan {
                    start: open,
                    end: target_end + 1,
                },
                label_span: TextSpan {
                    start: open + 1,
                    end: close,
                },
            });
        }
        cursor = target_end + 1;
    }

    links
}

/// Return true when `text` is exactly one simple inline code span after
/// trimming.
pub fn is_whole_line_code_span(text: &str) -> bool {
    whole_line_code_span_inner(text.trim()).is_some()
}

/// Classify and normalize a non-empty Markdown line for annotation parsing.
pub fn markdown_annotation_line(line: &str) -> Option<MarkdownAnnotationLine<'_>> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Some(rest) = trimmed.strip_prefix('#') {
        return markdown_annotation_rest(
            MarkdownAnnotationForm::Heading,
            rest.trim_start_matches('#'),
        );
    }

    if let Some(rest) = trimmed.strip_prefix('>') {
        return markdown_annotation_rest(MarkdownAnnotationForm::BlockQuote, rest);
    }

    if let Some(rest) = trimmed.strip_prefix("- ") {
        return markdown_annotation_rest(MarkdownAnnotationForm::ListItem, rest);
    }

    markdown_annotation_rest(MarkdownAnnotationForm::Bare, trimmed)
}

/// Normalize a Markdown line only when it is declaration-capable.
pub fn markdown_declaration_line(line: &str) -> Option<&str> {
    let annotated = markdown_annotation_line(line)?;
    match annotated.form {
        MarkdownAnnotationForm::Bare | MarkdownAnnotationForm::Heading => Some(annotated.text),
        MarkdownAnnotationForm::ListItem | MarkdownAnnotationForm::BlockQuote => None,
    }
}

fn markdown_annotation_rest(
    form: MarkdownAnnotationForm,
    text: &str,
) -> Option<MarkdownAnnotationLine<'_>> {
    let text = strip_whole_line_code_span(text.trim());
    (!text.is_empty()).then_some(MarkdownAnnotationLine { form, text })
}

fn strip_whole_line_code_span(text: &str) -> &str {
    whole_line_code_span_inner(text).unwrap_or(text)
}

fn whole_line_code_span_inner(text: &str) -> Option<&str> {
    let rest = text.strip_prefix('`')?;
    let inner = rest.strip_suffix('`')?.trim();
    (!inner.is_empty() && !inner.contains('`')).then_some(inner)
}

fn is_inside_inline_code_span(line: &str, byte_index: usize) -> bool {
    let mut in_code = false;
    for (index, ch) in line.char_indices() {
        if index >= byte_index {
            break;
        }
        if ch == '`' {
            in_code = !in_code;
        }
    }
    in_code
}

#[cfg(test)]
// @implements PSA.TESTS
mod tests {
    use super::*;

    #[test]
    // @verifies PSA.DIRECTIVE_BOUNDARY
    fn directive_rest_requires_boundary() {
        assert_eq!(directive_rest("@todo", "@todo"), Some(""));
        assert_eq!(
            directive_rest("@todo parse this", "@todo"),
            Some("parse this")
        );
        assert_eq!(directive_rest("@today", "@todo"), None);
        assert_eq!(directive_rest("@todoish parse this", "@todo"), None);
    }

    #[test]
    // @verifies PSA.MARKDOWN_LINE_FORMS
    fn classifies_markdown_annotation_forms() {
        assert_eq!(
            markdown_annotation_line("@todo bare"),
            Some(MarkdownAnnotationLine {
                form: MarkdownAnnotationForm::Bare,
                text: "@todo bare",
            })
        );
        assert_eq!(
            markdown_annotation_line("### @todo heading"),
            Some(MarkdownAnnotationLine {
                form: MarkdownAnnotationForm::Heading,
                text: "@todo heading",
            })
        );
        assert_eq!(
            markdown_annotation_line("### `@todo coded heading`"),
            Some(MarkdownAnnotationLine {
                form: MarkdownAnnotationForm::Heading,
                text: "@todo coded heading",
            })
        );
        assert_eq!(
            markdown_annotation_line("- @todo list"),
            Some(MarkdownAnnotationLine {
                form: MarkdownAnnotationForm::ListItem,
                text: "@todo list",
            })
        );
        assert_eq!(
            markdown_annotation_line("> @todo quote"),
            Some(MarkdownAnnotationLine {
                form: MarkdownAnnotationForm::BlockQuote,
                text: "@todo quote",
            })
        );
    }

    #[test]
    // @verifies PSA.MARKDOWN_DECLARATION_FORMS
    fn declaration_lines_accept_only_bare_and_headings() {
        assert_eq!(
            markdown_declaration_line("@module SPECIAL.CORE"),
            Some("@module SPECIAL.CORE")
        );
        assert_eq!(
            markdown_declaration_line("## @module SPECIAL.CORE"),
            Some("@module SPECIAL.CORE")
        );
        assert_eq!(
            markdown_declaration_line("## `@module SPECIAL.CORE`"),
            Some("@module SPECIAL.CORE")
        );
        assert_eq!(markdown_declaration_line("- @module SPECIAL.CORE"), None);
        assert_eq!(markdown_declaration_line("> @module SPECIAL.CORE"), None);
    }

    #[test]
    // @verifies PSA.WHOLE_LINE_CODE_SPANS
    fn whole_line_code_spans_are_unwrapped() {
        assert!(is_whole_line_code_span("`@todo wrapped`"));
        assert!(!is_whole_line_code_span("@todo `inline` code"));
        assert_eq!(
            markdown_annotation_line("`@todo wrapped`"),
            markdown_annotation_line("@todo wrapped")
        );
        assert_eq!(
            markdown_annotation_line("@todo `inline` code")
                .unwrap()
                .text,
            "@todo `inline` code"
        );
        assert_eq!(
            markdown_annotation_line("``@todo double``").unwrap().text,
            "``@todo double``"
        );
    }

    #[test]
    // @verifies PSA.MARKDOWN_FENCES
    fn recognizes_markdown_fences() {
        assert!(starts_markdown_fence("```rust"));
        assert!(starts_markdown_fence("   ~~~"));
        assert!(!starts_markdown_fence("`@todo wrapped`"));
        assert!(!starts_markdown_fence("@todo plain"));
    }

    #[test]
    // @verifies PSA.TAG_BOUNDARY
    fn recognizes_tag_like_boundaries() {
        assert!(starts_with_tag_like_boundary("@todo x"));
        assert!(starts_with_tag_like_boundary("\\module x"));
        assert!(!starts_with_tag_like_boundary("plain @todo x"));
        assert!(!starts_with_tag_like_boundary("@123"));
        assert!(!starts_with_tag_like_boundary("\\_hidden"));
    }

    #[test]
    fn parses_special_markdown_link_targets() {
        assert_eq!(
            special_link_target("special://spec/EXPORT.CSV"),
            Some(SpecialLinkTarget {
                kind: "spec",
                id: "EXPORT.CSV",
            })
        );
        assert_eq!(special_link_target("special://spec/"), None);
        assert_eq!(special_link_target("https://example.com"), None);
    }

    #[test]
    fn collects_special_markdown_links_with_spans() {
        let line = "Read [CSV headers](special://spec/EXPORT.CSV) now.";
        assert_eq!(
            special_markdown_links(line),
            vec![SpecialMarkdownLink {
                label: "CSV headers",
                target: SpecialLinkTarget {
                    kind: "spec",
                    id: "EXPORT.CSV",
                },
                span: TextSpan { start: 5, end: 45 },
                label_span: TextSpan { start: 6, end: 17 },
            }]
        );
    }

    #[test]
    fn ignores_special_markdown_links_inside_inline_code() {
        let line = "Use `[CSV headers](special://spec/EXPORT.CSV)` as an example.";
        assert!(special_markdown_link_candidates(line).is_empty());
    }

    #[test]
    fn collects_malformed_special_markdown_link_candidates() {
        let line = "[Broken](special://spec) and [plain](https://example.com)";
        assert_eq!(
            special_markdown_link_candidates(line),
            vec![SpecialMarkdownLinkCandidate {
                label: "Broken",
                uri: "special://spec",
                target: None,
                span: TextSpan { start: 0, end: 24 },
                label_span: TextSpan { start: 1, end: 7 },
            }]
        );
        assert!(special_markdown_links(line).is_empty());
    }
}
