use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionContext {
    pub prefix_start: usize,
    pub prefix: String,
    pub candidates: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignatureHint {
    pub label: String,
    pub active_parameter: usize,
    pub parameter_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndentGuide {
    pub line: usize,
    pub column: usize,
}

pub fn byte_offset_from_utf16(content: &str, target: usize) -> usize {
    let mut units = 0;
    for (index, character) in content.char_indices() {
        if units >= target {
            return index;
        }
        let next = units + character.len_utf16();
        if next > target {
            return index;
        }
        units = next;
    }
    content.len()
}

fn is_identifier(character: char) -> bool {
    character == '_' || character.is_ascii_alphanumeric()
}

fn valid_identifier(value: &str) -> bool {
    let mut characters = value.chars();
    characters
        .next()
        .is_some_and(|first| first == '_' || first.is_ascii_alphabetic())
        && characters.all(is_identifier)
}

pub fn identifier_at(content: &str, caret: usize) -> Option<(String, usize, usize)> {
    let mut caret = caret.min(content.len());
    while !content.is_char_boundary(caret) {
        caret = caret.saturating_sub(1);
    }
    let before = &content[..caret];
    let after = &content[caret..];
    let previous_is_identifier = before.chars().next_back().is_some_and(is_identifier);
    let next_is_identifier = after.chars().next().is_some_and(is_identifier);
    if !previous_is_identifier && !next_is_identifier {
        return None;
    }

    let mut start = caret;
    for (index, character) in before.char_indices().rev() {
        if is_identifier(character) {
            start = index;
        } else {
            break;
        }
    }
    let mut end = caret;
    for (index, character) in after.char_indices() {
        if is_identifier(character) {
            end = caret + index + character.len_utf8();
        } else {
            break;
        }
    }
    let identifier = content.get(start..end)?.to_owned();
    valid_identifier(&identifier).then_some((identifier, start, end))
}

pub fn rename_identifier(
    content: &str,
    original: &str,
    replacement: &str,
) -> Result<(String, usize), String> {
    if !valid_identifier(original) || !valid_identifier(replacement) {
        return Err("Use a letters, numbers and underscore identifier".into());
    }
    if original == replacement {
        return Err("The new name is unchanged".into());
    }

    let mut output = String::with_capacity(content.len());
    let mut cursor = 0;
    let mut replacements = 0;
    for (start, character) in content.char_indices() {
        if !is_identifier(character)
            || (start > 0
                && content[..start]
                    .chars()
                    .next_back()
                    .is_some_and(is_identifier))
        {
            continue;
        }
        let end = content[start..]
            .char_indices()
            .find_map(|(index, next)| (!is_identifier(next)).then_some(start + index))
            .unwrap_or(content.len());
        if &content[start..end] != original {
            continue;
        }
        output.push_str(&content[cursor..start]);
        output.push_str(replacement);
        cursor = end;
        replacements += 1;
    }
    if replacements == 0 {
        return Err(format!("No occurrences of {original} in this file"));
    }
    output.push_str(&content[cursor..]);
    Ok((output, replacements))
}

fn keywords_for_path(path: &str) -> &'static [&'static str] {
    let extension = path
        .rsplit_once('.')
        .map(|(_, extension)| extension)
        .unwrap_or_default();
    match extension {
        "rs" => &[
            "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
            "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod",
            "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super",
            "trait", "true", "type", "unsafe", "use", "where", "while",
        ],
        "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" => &[
            "async",
            "await",
            "break",
            "case",
            "catch",
            "class",
            "const",
            "continue",
            "default",
            "delete",
            "else",
            "export",
            "extends",
            "false",
            "finally",
            "for",
            "function",
            "if",
            "import",
            "in",
            "instanceof",
            "let",
            "new",
            "null",
            "return",
            "static",
            "super",
            "switch",
            "this",
            "throw",
            "true",
            "try",
            "typeof",
            "undefined",
            "var",
            "void",
            "while",
            "yield",
        ],
        "py" => &[
            "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del",
            "elif", "else", "except", "False", "finally", "for", "from", "global", "if", "import",
            "in", "is", "lambda", "None", "nonlocal", "not", "or", "pass", "raise", "return",
            "True", "try", "while", "with", "yield",
        ],
        "go" => &[
            "break",
            "case",
            "chan",
            "const",
            "continue",
            "default",
            "defer",
            "else",
            "fallthrough",
            "for",
            "func",
            "go",
            "goto",
            "if",
            "import",
            "interface",
            "map",
            "package",
            "range",
            "return",
            "select",
            "struct",
            "switch",
            "type",
            "var",
        ],
        "lua" => &[
            "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "goto",
            "if", "in", "local", "nil", "not", "or", "repeat", "return", "then", "true", "until",
            "while",
        ],
        _ => &[],
    }
}

pub fn completion_at(content: &str, caret: usize, path: &str) -> Option<CompletionContext> {
    if content.len() > 160 * 1024 {
        return None;
    }
    let mut caret = caret.min(content.len());
    while !content.is_char_boundary(caret) {
        caret = caret.saturating_sub(1);
    }
    let mut prefix_start = caret;
    for (index, character) in content[..caret].char_indices().rev() {
        if is_identifier(character) {
            prefix_start = index;
        } else {
            break;
        }
    }
    let prefix = content.get(prefix_start..caret)?.to_owned();
    if prefix.len() < 2 || !valid_identifier(&prefix) {
        return None;
    }

    let mut words = BTreeSet::new();
    words.extend(
        keywords_for_path(path)
            .iter()
            .map(|word| (*word).to_owned()),
    );
    let mut current = String::new();
    for character in content.chars().chain(std::iter::once(' ')) {
        if is_identifier(character) {
            current.push(character);
        } else {
            if current.len() >= 2 && valid_identifier(&current) {
                words.insert(std::mem::take(&mut current));
            } else {
                current.clear();
            }
        }
    }
    words.remove(&prefix);
    let needle = prefix.to_ascii_lowercase();
    let mut candidates = words
        .into_iter()
        .filter(|word| word.to_ascii_lowercase().contains(&needle))
        .map(|word| {
            let lowercase = word.to_ascii_lowercase();
            let score = if lowercase.starts_with(&needle) { 0 } else { 1 };
            (score, word.len(), word)
        })
        .collect::<Vec<_>>();
    candidates.sort_by(|left, right| {
        left.0
            .cmp(&right.0)
            .then(left.1.cmp(&right.1))
            .then(left.2.cmp(&right.2))
    });
    let candidates = candidates
        .into_iter()
        .map(|(_, _, word)| word)
        .take(8)
        .collect::<Vec<_>>();
    (!candidates.is_empty()).then_some(CompletionContext {
        prefix_start,
        prefix,
        candidates,
    })
}

pub fn indent_guides(content: &str) -> Vec<IndentGuide> {
    let mut guides = Vec::new();
    for (line_index, line) in content.lines().take(2_000).enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let mut width = 0;
        for character in line.chars() {
            match character {
                ' ' => width += 1,
                '\t' => width += 4 - (width % 4),
                _ => break,
            }
        }
        let levels = (width / 4).min(12);
        guides.extend((0..levels).map(|level| IndentGuide {
            line: line_index,
            column: level * 4,
        }));
    }
    guides
}

fn declaration_signature(content: &str, name: &str) -> Option<(String, usize)> {
    for line in content.lines() {
        let mut search_from = 0;
        while let Some(relative) = line[search_from..].find(name) {
            let start = search_from + relative;
            let end = start + name.len();
            let valid_start =
                start == 0 || !line[..start].chars().next_back().is_some_and(is_identifier);
            let valid_end = line[end..].chars().next() == Some('(');
            if !valid_start || !valid_end {
                search_from = end;
                continue;
            }
            let before = &line[..start];
            let after_name = &line[end..];
            let close = after_name.find(')')? + end;
            let after = &line[close..];
            let declaration = before.contains("fn ")
                || before.contains("function ")
                || before.contains("def ")
                || before.contains("func ")
                || before.trim_start().starts_with("func")
                || after.contains("=>");
            if !declaration {
                search_from = end;
                continue;
            }
            let parameters = &line[end + 1..close];
            let count = if parameters.trim().is_empty() {
                0
            } else {
                parameters.split(',').count()
            };
            return Some((line[start..=close].trim().to_owned(), count));
        }
    }
    None
}

pub fn signature_at(content: &str, caret: usize) -> Option<SignatureHint> {
    let caret = caret.min(content.len());
    let prefix = content.get(..caret)?;
    let mut stack = Vec::new();
    let mut quote = None;
    let mut escaped = false;
    let mut line_comment = false;
    let mut previous = '\0';
    for (index, character) in prefix.char_indices() {
        if line_comment {
            if character == '\n' {
                line_comment = false;
            }
            previous = character;
            continue;
        }
        if let Some(active) = quote {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == active {
                quote = None;
            }
            previous = character;
            continue;
        }
        if character == '/' && previous == '/' {
            line_comment = true;
            previous = character;
            continue;
        }
        if matches!(character, '"' | '\'' | '`') {
            quote = Some(character);
        } else if character == '(' {
            stack.push(index);
        } else if character == ')' {
            stack.pop();
        }
        previous = character;
    }
    let open = stack.pop()?;
    let before_open = &prefix[..open];
    let (name, _, _) = identifier_at(before_open, before_open.len())?;
    let (label, parameter_count) = declaration_signature(content, &name)?;

    let arguments = &prefix[open + 1..];
    let mut depth = 0_i32;
    let mut active_parameter = 1;
    let mut quote = None;
    let mut escaped = false;
    for character in arguments.chars() {
        if let Some(active) = quote {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == active {
                quote = None;
            }
            continue;
        }
        match character {
            '"' | '\'' | '`' => quote = Some(character),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => active_parameter += 1,
            _ => {}
        }
    }
    Some(SignatureHint {
        label,
        active_parameter,
        parameter_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_utf16_offsets_to_char_boundaries() {
        let content = "a😀b";
        assert_eq!(byte_offset_from_utf16(content, 0), 0);
        assert_eq!(byte_offset_from_utf16(content, 1), 1);
        assert_eq!(byte_offset_from_utf16(content, 2), 1);
        assert_eq!(byte_offset_from_utf16(content, 3), 5);
        assert_eq!(byte_offset_from_utf16(content, 4), 6);
    }

    #[test]
    fn finds_and_renames_whole_identifiers() {
        let content = "let value = value + value_of;\n";
        assert_eq!(identifier_at(content, 6).unwrap().0, "value");
        let (renamed, count) = rename_identifier(content, "value", "total").unwrap();
        assert_eq!(renamed, "let total = total + value_of;\n");
        assert_eq!(count, 2);
    }

    #[test]
    fn completion_prefers_prefix_matches_and_includes_keywords() {
        let content = "fn main() {\n    let useful = 1;\n    let used = 2;\n    us\n}";
        let completion = completion_at(content, content.len() - 2, "main.rs").unwrap();
        assert_eq!(completion.prefix, "us");
        assert_eq!(completion.candidates[0], "use");
        assert!(completion.candidates.contains(&"useful".into()));
        assert!(completion.candidates.contains(&"use".into()));
    }

    #[test]
    fn computes_indent_guide_columns() {
        let guides = indent_guides("fn main() {\n    if ok {\n\t\twork();\n    }\n}\n");
        assert!(guides.contains(&IndentGuide { line: 1, column: 0 }));
        assert!(guides.contains(&IndentGuide { line: 2, column: 0 }));
        assert!(guides.contains(&IndentGuide { line: 2, column: 4 }));
    }

    #[test]
    fn reads_local_signature_and_active_argument() {
        let content = "fn greet(name: &str, punctuation: char) {}\nfn main() { greet(\"neema\",  }";
        let caret = content.len() - 2;
        let signature = signature_at(content, caret).unwrap();
        assert_eq!(signature.label, "greet(name: &str, punctuation: char)");
        assert_eq!(signature.active_parameter, 2);
        assert_eq!(signature.parameter_count, 2);
    }
}
