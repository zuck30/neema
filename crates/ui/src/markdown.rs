//! Dependency-free markdown renderer for the editor preview.
//!
//! It covers the subset that shows up in repository readmes: headings,
//! paragraphs, emphasis, links, images, lists, task lists, block quotes,
//! fenced code, tables and horizontal rules. Source text is always escaped,
//! so raw HTML in a document is displayed as text instead of being injected
//! into the webview.

use std::fmt::Write as _;

/// Whether the file looks like markdown worth previewing.
pub fn is_markdown_path(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    matches!(
        name.rsplit_once('.').map(|(_, extension)| extension),
        Some("md" | "markdown" | "mdx")
    )
}

/// Render `source` to HTML. `resolve_image` turns an image source from the
/// document into the URL the webview should load.
pub fn render(source: &str, resolve_image: &mut dyn FnMut(&str) -> String) -> String {
    let lines: Vec<&str> = source.lines().collect();
    render_blocks(&lines, resolve_image)
}

fn render_blocks(lines: &[&str], resolve_image: &mut dyn FnMut(&str) -> String) -> String {
    let mut out = String::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            index += 1;
            continue;
        }

        if let Some(fence) = fence_open(trimmed) {
            let language = trimmed[fence.1..].split_whitespace().next();
            let mut code = String::new();
            index += 1;
            while index < lines.len() {
                if fence_close(lines[index].trim_start(), fence) {
                    index += 1;
                    break;
                }
                code.push_str(lines[index]);
                code.push('\n');
                index += 1;
            }
            out.push_str("<pre class=\"md-code\"><code");
            if let Some(language) = language.filter(|language| !language.is_empty()) {
                let _ = write!(out, " class=\"language-{}\"", escape(language));
            }
            let _ = write!(out, ">{}</code></pre>", escape(&code));
            continue;
        }

        if let Some((level, text)) = heading(trimmed) {
            let _ = write!(out, "<h{level}>{}</h{level}>", inline(text, resolve_image));
            index += 1;
            continue;
        }

        if is_rule(trimmed) {
            out.push_str("<hr />");
            index += 1;
            continue;
        }

        if let Some(quote) = trimmed.strip_prefix('>') {
            let mut quoted = String::new();
            quoted.push_str(quote.strip_prefix(' ').unwrap_or(quote));
            quoted.push('\n');
            index += 1;
            while index < lines.len() {
                let candidate = lines[index].trim_start();
                match candidate.strip_prefix('>') {
                    Some(rest) => {
                        quoted.push_str(rest.strip_prefix(' ').unwrap_or(rest));
                        quoted.push('\n');
                        index += 1;
                    }
                    None if candidate.is_empty() => {
                        index += 1;
                        break;
                    }
                    None => break,
                }
            }
            let inner: Vec<&str> = quoted.lines().collect();
            let _ = write!(
                out,
                "<blockquote>{}</blockquote>",
                render_blocks(&inner, resolve_image)
            );
            continue;
        }

        if list_marker(line).is_some() {
            let (html, next) = render_list(lines, index, resolve_image);
            out.push_str(&html);
            index = next;
            continue;
        }

        if is_table(lines, index) {
            let (html, next) = render_table(lines, index, resolve_image);
            out.push_str(&html);
            index = next;
            continue;
        }

        let mut paragraph = String::new();
        while index < lines.len() {
            let candidate = lines[index];
            let candidate_trimmed = candidate.trim_start();
            if candidate_trimmed.is_empty() {
                break;
            }
            if !paragraph.is_empty() && starts_block(candidate_trimmed) {
                break;
            }
            if !paragraph.is_empty() {
                paragraph.push('\n');
            }
            paragraph.push_str(candidate);
            index += 1;
        }
        let _ = write!(out, "<p>{}</p>", inline(&paragraph, resolve_image));
    }
    out
}

fn starts_block(trimmed: &str) -> bool {
    trimmed.starts_with('>')
        || fence_open(trimmed).is_some()
        || heading(trimmed).is_some()
        || is_rule(trimmed)
        || list_marker(trimmed).is_some()
}

fn fence_open(line: &str) -> Option<(char, usize)> {
    let character = line.chars().next()?;
    if character != '`' && character != '~' {
        return None;
    }
    let count = line.chars().take_while(|c| *c == character).count();
    (count >= 3).then_some((character, count))
}

fn fence_close(line: &str, fence: (char, usize)) -> bool {
    let (character, count) = fence;
    let run = line.chars().take_while(|c| *c == character).count();
    run >= count && line[run..].trim().is_empty()
}

fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.chars().take_while(|c| *c == '#').count();
    if level == 0 || level > 6 {
        return None;
    }
    let rest = &line[level..];
    if rest.is_empty() {
        return Some((level, ""));
    }
    rest.strip_prefix(' ').map(|text| (level, text.trim_end()))
}

fn is_rule(line: &str) -> bool {
    let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.len() < 3 {
        return false;
    }
    let mut characters = compact.chars();
    let first = characters.next().unwrap();
    matches!(first, '-' | '*' | '_') && characters.all(|c| c == first)
}

/// Returns `(ordered, indent, content offset)` for a list item line.
fn list_marker(line: &str) -> Option<(bool, usize, usize)> {
    let indent = line.len() - line.trim_start().len();
    let trimmed = line.trim_start();
    let (ordered, content) = if let Some(rest) = trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))
        .or_else(|| trimmed.strip_prefix("+ "))
    {
        (false, rest)
    } else {
        let digits = trimmed.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits == 0 {
            return None;
        }
        let rest = &trimmed[digits..];
        let rest = rest
            .strip_prefix('.')
            .or_else(|| rest.strip_prefix(')'))?
            .strip_prefix(' ')?;
        (true, rest)
    };
    Some((ordered, indent, line.len() - content.len()))
}

fn render_list(
    lines: &[&str],
    start: usize,
    resolve_image: &mut dyn FnMut(&str) -> String,
) -> (String, usize) {
    let (ordered, base_indent, _) = list_marker(lines[start]).expect("caller checked the marker");
    let mut out = String::from(if ordered { "<ol>" } else { "<ul>" });
    let mut index = start;
    while index < lines.len() {
        let Some((item_ordered, indent, offset)) = list_marker(lines[index]) else {
            break;
        };
        if item_ordered != ordered || indent != base_indent {
            break;
        }
        let mut item = lines[index][offset..].to_owned();
        index += 1;
        while index < lines.len() {
            let candidate = lines[index];
            let candidate_trimmed = candidate.trim_start();
            if candidate_trimmed.is_empty() {
                break;
            }
            let candidate_indent = candidate.len() - candidate_trimmed.len();
            if candidate_indent > indent {
                item.push('\n');
                item.push_str(candidate_trimmed);
                index += 1;
            } else {
                break;
            }
        }
        let (checkbox, text) = task_prefix(&item);
        let _ = write!(out, "<li>{checkbox}{}</li>", inline(&text, resolve_image));
    }
    out.push_str(if ordered { "</ol>" } else { "</ul>" });
    (out, index)
}

fn task_prefix(item: &str) -> (&'static str, String) {
    let trimmed = item.trim_start();
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("[x]") {
        (
            "<input type=\"checkbox\" checked disabled /> ",
            trimmed.get(4..).unwrap_or("").trim_start().to_owned(),
        )
    } else if lower.starts_with("[ ]") {
        (
            "<input type=\"checkbox\" disabled /> ",
            trimmed.get(4..).unwrap_or("").trim_start().to_owned(),
        )
    } else {
        ("", item.to_owned())
    }
}

fn is_table(lines: &[&str], index: usize) -> bool {
    index + 1 < lines.len() && lines[index].contains('|') && is_table_separator(lines[index + 1])
}

fn is_table_separator(line: &str) -> bool {
    let cells = split_table_row(line);
    !cells.is_empty()
        && cells.iter().all(|cell| {
            let cell = cell.trim();
            let cell = cell.strip_prefix(':').unwrap_or(cell);
            let cell = cell.strip_suffix(':').unwrap_or(cell);
            !cell.is_empty() && cell.chars().all(|c| c == '-')
        })
}

fn split_table_row(line: &str) -> Vec<&str> {
    line.trim().trim_matches('|').split('|').collect()
}

fn render_table(
    lines: &[&str],
    start: usize,
    resolve_image: &mut dyn FnMut(&str) -> String,
) -> (String, usize) {
    let mut out = String::from("<table><thead><tr>");
    for header in split_table_row(lines[start]) {
        let _ = write!(out, "<th>{}</th>", inline(header.trim(), resolve_image));
    }
    out.push_str("</tr></thead><tbody>");
    let mut index = start + 2;
    while index < lines.len() {
        let line = lines[index];
        if line.trim().is_empty() || !line.contains('|') {
            break;
        }
        out.push_str("<tr>");
        for cell in split_table_row(line) {
            let _ = write!(out, "<td>{}</td>", inline(cell.trim(), resolve_image));
        }
        out.push_str("</tr>");
        index += 1;
    }
    out.push_str("</tbody></table>");
    (out, index)
}

fn inline(text: &str, resolve_image: &mut dyn FnMut(&str) -> String) -> String {
    let mut out = String::new();
    let mut index = 0;
    while index < text.len() {
        let rest = &text[index..];

        if let Some(escaped) = rest.strip_prefix('\\') {
            if let Some(character) = escaped.chars().next() {
                if character.is_ascii_punctuation() {
                    escape_char(&mut out, character);
                    index += 1 + character.len_utf8();
                    continue;
                }
            }
        }

        if rest.starts_with('`') {
            let ticks = rest.chars().take_while(|c| *c == '`').count();
            let fence = "`".repeat(ticks);
            if let Some(end) = rest[ticks..].find(&fence) {
                let code = rest[ticks..ticks + end].trim();
                let _ = write!(out, "<code>{}</code>", escape(code));
                index += ticks + end + ticks;
                continue;
            }
        }

        if rest.starts_with("![") {
            if let Some((alt, destination, consumed)) = parse_link(&rest[1..]) {
                let url = resolve_image(&destination);
                let _ = write!(
                    out,
                    "<img src=\"{}\" alt=\"{}\" loading=\"lazy\" />",
                    escape(&url),
                    escape(&alt)
                );
                index += 1 + consumed;
                continue;
            }
        }

        if rest.starts_with('[') {
            if let Some((label, destination, consumed)) = parse_link(rest) {
                // Links carry no href: navigating the webview away from the
                // workbench would lose the app. The destination stays visible
                // as a tooltip instead.
                let _ = write!(
                    out,
                    "<a class=\"md-link\" title=\"{}\" data-href=\"{}\">{}</a>",
                    escape(&destination),
                    escape(&destination),
                    inline(&label, resolve_image)
                );
                index += consumed;
                continue;
            }
        }

        if rest.starts_with("**") || rest.starts_with("__") {
            let delimiter = &rest[..2];
            let opens = rest[2..].chars().next().is_some_and(|c| !c.is_whitespace());
            if opens {
                if let Some(end) = find_emphasis_close(&rest[2..], delimiter) {
                    let _ = write!(
                        out,
                        "<strong>{}</strong>",
                        inline(&rest[2..2 + end], resolve_image)
                    );
                    index += 2 + end + 2;
                    continue;
                }
            }
        }

        if let Some(struck) = rest.strip_prefix("~~") {
            if let Some(end) = find_emphasis_close(struck, "~~") {
                let _ = write!(out, "<del>{}</del>", inline(&struck[..end], resolve_image));
                index += 2 + end + 2;
                continue;
            }
        }

        if rest.starts_with('*') || rest.starts_with('_') {
            let delimiter = &rest[..1];
            let previous = text[..index].chars().next_back();
            let intraword = delimiter == "_" && previous.is_some_and(|c| c.is_alphanumeric());
            let opens = rest[1..].chars().next().is_some_and(|c| !c.is_whitespace());
            if opens && !intraword {
                if let Some(end) = find_emphasis_close(&rest[1..], delimiter) {
                    let _ = write!(out, "<em>{}</em>", inline(&rest[1..1 + end], resolve_image));
                    index += 1 + end + 1;
                    continue;
                }
            }
        }

        if rest.starts_with('<') {
            if let Some(end) = rest.find('>') {
                let inner = &rest[1..end];
                if inner.starts_with("http://")
                    || inner.starts_with("https://")
                    || inner.starts_with("mailto:")
                {
                    let _ = write!(
                        out,
                        "<a class=\"md-link\" title=\"{}\">{}</a>",
                        escape(inner),
                        escape(inner)
                    );
                    index += end + 1;
                    continue;
                }
            }
        }

        let character = rest.chars().next().unwrap();
        if character == '\n' {
            if out.ends_with("  ") {
                out.truncate(out.len() - 2);
                out.push_str("<br />");
            } else {
                out.push('\n');
            }
            index += 1;
            continue;
        }
        escape_char(&mut out, character);
        index += character.len_utf8();
    }
    out
}

/// Parse `[label](destination)` and return the label, destination and number
/// of bytes consumed from the opening bracket.
fn parse_link(text: &str) -> Option<(String, String, usize)> {
    let body = text.strip_prefix('[')?;
    let close = find_unescaped(body, ']')?;
    let label = &body[..close];
    let after = body[close + 1..].strip_prefix('(')?;
    let end = find_unescaped(after, ')')?;
    Some((
        label.to_owned(),
        link_destination(&after[..end]),
        close + end + 4,
    ))
}

fn link_destination(raw: &str) -> String {
    let raw = raw.trim();
    if let Some(rest) = raw.strip_prefix('<') {
        if let Some(end) = rest.find('>') {
            return rest[..end].to_owned();
        }
    }
    raw.split_whitespace().next().unwrap_or("").to_owned()
}

fn find_unescaped(text: &str, needle: char) -> Option<usize> {
    let mut escaped = false;
    for (index, character) in text.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if character == '\\' {
            escaped = true;
            continue;
        }
        if character == needle {
            return Some(index);
        }
    }
    None
}

fn find_emphasis_close(text: &str, delimiter: &str) -> Option<usize> {
    let mut search = 0;
    while let Some(found) = text[search..].find(delimiter) {
        let position = search + found;
        let before = text[..position].chars().next_back();
        let after = text[position + delimiter.len()..].chars().next();
        let closes = before.is_some_and(|c| !c.is_whitespace())
            && (delimiter != "_" || !after.is_some_and(|c| c.is_alphanumeric()));
        if closes {
            return Some(position);
        }
        search = position + delimiter.len();
    }
    None
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        escape_char(&mut out, character);
    }
    out
}

fn escape_char(out: &mut String, character: char) {
    match character {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '"' => out.push_str("&quot;"),
        '\'' => out.push_str("&#39;"),
        _ => out.push(character),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render_plain(source: &str) -> String {
        render(source, &mut |source| source.to_owned())
    }

    #[test]
    fn detects_markdown_paths() {
        assert!(is_markdown_path("/repo/README.md"));
        assert!(is_markdown_path("notes.markdown"));
        assert!(is_markdown_path("docs/page.mdx"));
        assert!(!is_markdown_path("/repo/src/main.rs"));
        assert!(!is_markdown_path("Makefile"));
    }

    #[test]
    fn renders_headings_paragraphs_and_emphasis() {
        let html = render_plain("# Title\n\nhello **bold** and *italic* and `code`\n");
        assert!(html.contains("<h1>Title</h1>"));
        assert!(html.contains("<strong>bold</strong>"));
        assert!(html.contains("<em>italic</em>"));
        assert!(html.contains("<code>code</code>"));
    }

    #[test]
    fn escapes_raw_html_and_code_fences() {
        let html = render_plain("<script>alert(1)</script>\n\n```rust\nlet x = 1 < 2;\n```\n");
        assert!(html.contains("&lt;script&gt;"));
        assert!(!html.contains("<script>"));
        assert!(html.contains("language-rust"));
        assert!(html.contains("1 &lt; 2"));
    }

    #[test]
    fn renders_lists_tasks_quotes_and_rules() {
        let html = render_plain("- one\n- [x] done\n\n> quoted\n\n---\n");
        assert!(html.contains("<ul>"));
        assert!(html.contains("<li>one</li>"));
        assert!(html.contains("checked"));
        assert!(html.contains("<blockquote><p>quoted</p></blockquote>"));
        assert!(html.contains("<hr />"));
    }

    #[test]
    fn renders_tables_with_inline_cells() {
        let html = render_plain("| a | b |\n| --- | :-: |\n| 1 | **2** |\n");
        assert!(html.contains("<table>"));
        assert!(html.contains("<th>a</th>"));
        assert!(html.contains("<td><strong>2</strong></td>"));
    }

    #[test]
    fn resolves_image_sources() {
        let mut seen = Vec::new();
        let html = render(
            "![alt](pic.png)\n\n![remote](https://example.com/x.png)\n",
            &mut |source| {
                seen.push(source.to_owned());
                format!("asset:{source}")
            },
        );
        assert_eq!(seen, vec!["pic.png", "https://example.com/x.png"]);
        assert!(html.contains("<img src=\"asset:pic.png\" alt=\"alt\""));
    }

    #[test]
    fn links_render_without_navigation() {
        let html = render_plain("[docs](./docs/index.md)");
        assert!(html.contains("class=\"md-link\""));
        assert!(!html.contains("<a href"));
        assert!(html.contains(">docs</a>"));
    }

    #[test]
    fn keeps_underscored_identifiers_intact() {
        let html = render_plain("call snake_case_name here");
        assert!(!html.contains("<em>"));
        assert!(html.contains("snake_case_name"));
    }
}
