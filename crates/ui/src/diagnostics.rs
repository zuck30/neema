/// Lightweight editor diagnostics shown as explorer and tab decorations.
///
/// Neema does not run a language server, so these checks cover high-signal
/// mistakes that can be detected locally without a compiler: malformed JSON,
/// merge conflict markers, unbalanced delimiters and unterminated strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DiagnosticSeverity {
    Warning,
    Error,
}

impl DiagnosticSeverity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: DiagnosticSeverity,
    pub line: u32,
    pub column: u32,
    pub message: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CommentStyle {
    Slash,
    Hash,
    None,
}

fn extension_of(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.')
        .map(|(_, extension)| extension.to_ascii_lowercase())
        .unwrap_or_default()
}

fn comment_style(extension: &str) -> CommentStyle {
    match extension {
        "rs" | "js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx" | "java" | "c" | "h" | "cc" | "cpp"
        | "hpp" | "cxx" | "go" | "swift" | "kt" | "kts" | "cs" | "php" | "css" | "scss"
        | "dart" | "scala" => CommentStyle::Slash,
        "py" | "rb" | "sh" | "bash" | "zsh" | "fish" | "yml" | "yaml" | "toml" => {
            CommentStyle::Hash
        }
        _ => CommentStyle::None,
    }
}

fn supports_delimiters(extension: &str) -> bool {
    matches!(
        extension,
        "js" | "jsx"
            | "mjs"
            | "cjs"
            | "ts"
            | "tsx"
            | "rs"
            | "java"
            | "c"
            | "h"
            | "cc"
            | "cpp"
            | "hpp"
            | "cxx"
            | "go"
            | "swift"
            | "kt"
            | "kts"
            | "cs"
            | "php"
            | "css"
            | "scss"
            | "dart"
            | "scala"
            | "py"
            | "rb"
            | "sh"
            | "bash"
            | "zsh"
            | "fish"
            | "yml"
            | "yaml"
            | "toml"
    )
}

fn is_rust_char_literal(chars: &[char], index: usize) -> bool {
    match chars.get(index + 1) {
        Some('\\') => true,
        Some(next) if *next != '\'' => chars.get(index + 2) == Some(&'\''),
        _ => false,
    }
}

fn bump(ch: char, line: &mut u32, column: &mut u32) {
    if ch == '\n' {
        *line = line.saturating_add(1);
        *column = 1;
    } else {
        *column = column.saturating_add(1);
    }
}

struct DelimiterError {
    line: u32,
    column: u32,
    message: String,
}

fn check_delimiters(content: &str, path: &str) -> Option<DelimiterError> {
    let extension = extension_of(path);
    let style = comment_style(&extension);
    let rust = extension == "rs";
    let chars: Vec<char> = content.chars().collect();
    let mut stack: Vec<(char, u32, u32)> = Vec::new();
    let mut index = 0_usize;
    let mut line = 1_u32;
    let mut column = 1_u32;
    let mut line_comment = false;
    let mut block_comment = false;
    let mut quote: Option<char> = None;
    let mut escaped = false;

    while index < chars.len() {
        let ch = chars[index];
        let next = chars.get(index + 1).copied();
        if line_comment {
            if ch == '\n' {
                line_comment = false;
            }
            bump(ch, &mut line, &mut column);
            index += 1;
            continue;
        }
        if block_comment {
            if ch == '*' && next == Some('/') {
                block_comment = false;
                bump(ch, &mut line, &mut column);
                bump('/', &mut line, &mut column);
                index += 2;
                continue;
            }
            bump(ch, &mut line, &mut column);
            index += 1;
            continue;
        }
        if let Some(active_quote) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == active_quote {
                quote = None;
            }
            bump(ch, &mut line, &mut column);
            index += 1;
            continue;
        }
        if style == CommentStyle::Slash && ch == '/' && next == Some('/') {
            line_comment = true;
            bump(ch, &mut line, &mut column);
            index += 1;
            continue;
        }
        if style == CommentStyle::Slash && ch == '/' && next == Some('*') {
            block_comment = true;
            bump(ch, &mut line, &mut column);
            bump('/', &mut line, &mut column);
            index += 2;
            continue;
        }
        if style == CommentStyle::Hash && ch == '#' {
            line_comment = true;
            bump(ch, &mut line, &mut column);
            index += 1;
            continue;
        }
        if ch == '"' || ch == '`' {
            quote = Some(ch);
            bump(ch, &mut line, &mut column);
            index += 1;
            continue;
        }
        if ch == '\'' {
            if !rust || is_rust_char_literal(&chars, index) {
                quote = Some('\'');
            }
            bump(ch, &mut line, &mut column);
            index += 1;
            continue;
        }
        match ch {
            '(' | '[' | '{' => stack.push((ch, line, column)),
            ')' | ']' | '}' => {
                let expected = match ch {
                    ')' => '(',
                    ']' => '[',
                    _ => '{',
                };
                match stack.pop() {
                    Some((open, _, _)) if open == expected => {}
                    Some((open, open_line, open_column)) => {
                        return Some(DelimiterError {
                            line,
                            column,
                            message: format!(
                                "mismatched '{ch}': expected closing for '{open}' from line {open_line}, column {open_column}"
                            ),
                        });
                    }
                    None => {
                        return Some(DelimiterError {
                            line,
                            column,
                            message: format!("unexpected closing '{ch}'"),
                        });
                    }
                }
            }
            _ => {}
        }
        bump(ch, &mut line, &mut column);
        index += 1;
    }

    if let Some((open, open_line, open_column)) = stack.last().copied() {
        return Some(DelimiterError {
            line: open_line,
            column: open_column,
            message: format!("unclosed '{open}'"),
        });
    }
    if let Some(active_quote) = quote {
        return Some(DelimiterError {
            line,
            column,
            message: format!("unclosed string literal ({active_quote})"),
        });
    }
    None
}

fn merge_conflict_line(content: &str) -> Option<(u32, &'static str)> {
    for (index, line) in content.lines().enumerate() {
        let trimmed = line.trim_end();
        if trimmed.starts_with("<<<<<<<") {
            return Some((index as u32 + 1, "merge conflict marker"));
        }
        if trimmed.starts_with(">>>>>>>") {
            return Some((index as u32 + 1, "merge conflict marker"));
        }
        if trimmed == "=======" {
            return Some((index as u32 + 1, "merge conflict marker"));
        }
    }
    None
}

pub fn analyze_file(path: &str, content: &str) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    if let Some((line, message)) = merge_conflict_line(content) {
        diagnostics.push(Diagnostic {
            severity: DiagnosticSeverity::Error,
            line,
            column: 1,
            message: message.into(),
        });
    }
    let extension = extension_of(path);
    if extension == "json" {
        if let Err(error) = serde_json::from_str::<serde_json::Value>(content) {
            diagnostics.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                line: error.line() as u32,
                column: error.column() as u32,
                message: format!("invalid JSON: {error}"),
            });
        }
        return diagnostics;
    }
    if supports_delimiters(&extension) {
        if let Some(error) = check_delimiters(content, path) {
            diagnostics.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                line: error.line,
                column: error.column,
                message: error.message,
            });
        }
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_invalid_json_with_position() {
        let diagnostics = analyze_file("/repo/package.json", "{\n  \"name\": \"neema\",\n}");
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].severity, DiagnosticSeverity::Error);
        assert!(diagnostics[0].message.contains("invalid JSON"));
        assert_eq!(diagnostics[0].line, 3);
    }

    #[test]
    fn accepts_valid_json_and_clean_source() {
        assert!(analyze_file("/repo/package.json", "{\"name\":\"neema\"}").is_empty());
        assert!(analyze_file(
            "/repo/src/main.rs",
            "fn main() {\n    println!(\"ok\"); // note: }\n}\n"
        )
        .is_empty());
    }

    #[test]
    fn reports_unbalanced_delimiters_and_strings() {
        let unbalanced = analyze_file("/repo/src/main.rs", "fn main() {\n    let x = (1];\n}\n");
        assert_eq!(unbalanced.len(), 1);
        assert!(unbalanced[0].message.contains("mismatched ']'"));
        assert_eq!(unbalanced[0].line, 2);

        let unclosed = analyze_file("/repo/src/app.ts", "const value = \"oops;\n");
        assert_eq!(unclosed.len(), 1);
        assert!(unclosed[0].message.contains("unclosed string literal"));
    }

    #[test]
    fn ignores_brackets_inside_strings_and_comments() {
        let content = "fn main() {\n    // let broken = (1;\n    /* } */ let s = \"{\";\n}\n";
        assert!(analyze_file("/repo/src/main.rs", content).is_empty());
    }

    #[test]
    fn reports_merge_conflict_markers() {
        let diagnostics = analyze_file(
            "/repo/notes.md",
            "hello\n<<<<<<< HEAD\ntheirs\n=======\nours\n>>>>>>> branch\n",
        );
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].message, "merge conflict marker");
        assert_eq!(diagnostics[0].line, 2);
    }
}
