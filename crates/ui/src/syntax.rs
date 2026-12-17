/// Files above this size are rendered without syntax coloring to keep typing instant.
pub const HIGHLIGHT_LIMIT_BYTES: usize = 160_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Rust,
    TypeScript,
    JavaScript,
    Json,
    Css,
    Html,
    Markdown,
    Python,
    Shell,
    Go,
    Plain,
}

impl Language {
    pub fn from_path(path: &str) -> Self {
        let name = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
        let extension = name.rsplit_once('.').map(|(_, ext)| ext).unwrap_or("");
        match extension {
            "rs" => Self::Rust,
            "ts" | "tsx" | "mts" | "cts" => Self::TypeScript,
            "js" | "jsx" | "mjs" | "cjs" => Self::JavaScript,
            "json" | "jsonc" => Self::Json,
            "css" | "scss" | "less" => Self::Css,
            "html" | "htm" | "xml" | "svg" => Self::Html,
            "md" | "mdx" | "markdown" => Self::Markdown,
            "py" | "pyi" => Self::Python,
            "sh" | "bash" | "zsh" | "fish" => Self::Shell,
            "go" => Self::Go,
            _ if matches!(
                name.as_str(),
                "cargo.toml" | "Cargo.toml" | "makefile" | "Makefile" | "dockerfile" | "Dockerfile"
            ) =>
            {
                if name.eq_ignore_ascii_case("makefile") || name.eq_ignore_ascii_case("dockerfile")
                {
                    Self::Shell
                } else {
                    Self::Plain
                }
            }
            _ => Self::Plain,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::TypeScript => "TypeScript",
            Self::JavaScript => "JavaScript",
            Self::Json => "JSON",
            Self::Css => "CSS",
            Self::Html => "HTML",
            Self::Markdown => "Markdown",
            Self::Python => "Python",
            Self::Shell => "Shell Script",
            Self::Go => "Go",
            Self::Plain => "Plain Text",
        }
    }

    pub fn highlight(self, content: &str) -> Vec<Token> {
        if content.len() > HIGHLIGHT_LIMIT_BYTES || self == Self::Plain {
            return vec![Token::plain(content)];
        }
        match self {
            Self::Json => highlight_json(content),
            Self::Markdown => highlight_markdown(content),
            Self::Html => highlight_html(content),
            _ => highlight_code(content, self),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub class: &'static str,
    pub text: String,
}

impl Token {
    fn plain(text: impl Into<String>) -> Self {
        Self {
            class: "",
            text: text.into(),
        }
    }
}

fn push(tokens: &mut Vec<Token>, class: &'static str, text: &str) {
    if text.is_empty() {
        return;
    }
    if let Some(last) = tokens.last_mut() {
        if last.class == class {
            last.text.push_str(text);
            return;
        }
    }
    tokens.push(Token {
        class,
        text: text.to_owned(),
    });
}

fn is_ident_start(character: char) -> bool {
    character.is_alphabetic() || character == '_' || character == '$'
}

fn is_ident_continue(character: char) -> bool {
    character.is_alphanumeric() || character == '_' || character == '$'
}

fn keyword(language: Language, word: &str) -> bool {
    const RUST: &[&str] = &[
        "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
        "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
        "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait",
        "true", "type", "unsafe", "use", "where", "while", "box",
    ];
    const SCRIPT: &[&str] = &[
        "abstract",
        "as",
        "async",
        "await",
        "break",
        "case",
        "catch",
        "class",
        "const",
        "continue",
        "debugger",
        "declare",
        "default",
        "delete",
        "do",
        "else",
        "enum",
        "export",
        "extends",
        "false",
        "finally",
        "for",
        "from",
        "function",
        "if",
        "implements",
        "import",
        "in",
        "instanceof",
        "interface",
        "let",
        "namespace",
        "new",
        "null",
        "of",
        "private",
        "protected",
        "public",
        "readonly",
        "return",
        "static",
        "super",
        "switch",
        "this",
        "throw",
        "true",
        "try",
        "type",
        "typeof",
        "undefined",
        "var",
        "void",
        "while",
        "with",
        "yield",
    ];
    const PYTHON: &[&str] = &[
        "and", "as", "assert", "async", "await", "break", "case", "class", "continue", "def",
        "del", "elif", "else", "except", "False", "finally", "for", "from", "global", "if",
        "import", "in", "is", "lambda", "match", "None", "nonlocal", "not", "or", "pass", "raise",
        "return", "True", "try", "while", "with", "yield",
    ];
    const GO: &[&str] = &[
        "break",
        "case",
        "chan",
        "const",
        "continue",
        "default",
        "defer",
        "else",
        "fallthrough",
        "false",
        "for",
        "func",
        "go",
        "goto",
        "if",
        "import",
        "interface",
        "iota",
        "map",
        "nil",
        "package",
        "range",
        "return",
        "select",
        "struct",
        "switch",
        "true",
        "type",
        "var",
    ];
    const SHELL: &[&str] = &[
        "alias", "case", "declare", "do", "done", "elif", "else", "esac", "exit", "export", "fi",
        "for", "function", "if", "in", "local", "readonly", "return", "select", "set", "source",
        "then", "time", "unset", "until", "while",
    ];
    let table: &[&str] = match language {
        Language::Rust => RUST,
        Language::TypeScript | Language::JavaScript => SCRIPT,
        Language::Python => PYTHON,
        Language::Go => GO,
        Language::Shell => SHELL,
        _ => &[],
    };
    table.contains(&word)
}

fn supports_blocks(language: Language) -> bool {
    matches!(
        language,
        Language::Rust | Language::TypeScript | Language::JavaScript | Language::Css | Language::Go
    )
}

fn supports_backticks(language: Language) -> bool {
    matches!(
        language,
        Language::TypeScript | Language::JavaScript | Language::Go
    )
}

fn scan_string(bytes: &[u8], start: usize, quote: u8) -> usize {
    let mut index = start + 1;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'\\' {
            index += 2;
            continue;
        }
        if byte == quote {
            return index + 1;
        }
        index += 1;
    }
    bytes.len()
}

fn scan_char_literal(bytes: &[u8], start: usize) -> Option<usize> {
    let mut index = start + 1;
    if index >= bytes.len() {
        return None;
    }
    if bytes[index] == b'\\' {
        index += 2;
        // handle \xNN or \u{...} loosely
        while index < bytes.len() && index < start + 12 && bytes[index] != b'\'' {
            if bytes[index] == b'\\' {
                return None;
            }
            index += 1;
        }
    } else {
        let character = std::str::from_utf8(&bytes[index..]).ok()?.chars().next()?;
        index += character.len_utf8();
    }
    if index < bytes.len() && bytes[index] == b'\'' {
        Some(index + 1)
    } else {
        None
    }
}

fn highlight_code(content: &str, language: Language) -> Vec<Token> {
    let bytes = content.as_bytes();
    let mut tokens = Vec::new();
    let mut index = 0;
    let mut declare_next = false;

    while index < bytes.len() {
        let rest = &content[index..];
        let character = rest.chars().next().unwrap_or('\0');

        // Comments
        if matches!(language, Language::Python | Language::Shell) && bytes[index] == b'#' {
            let end = content[index..]
                .find('\n')
                .map(|offset| index + offset)
                .unwrap_or(bytes.len());
            push(&mut tokens, "tok-com", &content[index..end]);
            index = end;
            continue;
        }
        if language != Language::Python
            && language != Language::Shell
            && bytes[index..].starts_with(b"//")
        {
            let end = content[index..]
                .find('\n')
                .map(|offset| index + offset)
                .unwrap_or(bytes.len());
            push(&mut tokens, "tok-com", &content[index..end]);
            index = end;
            continue;
        }
        if supports_blocks(language) && bytes[index..].starts_with(b"/*") {
            let end = content[index + 2..]
                .find("*/")
                .map(|offset| index + 2 + offset + 2)
                .unwrap_or(bytes.len());
            push(&mut tokens, "tok-com", &content[index..end]);
            index = end;
            continue;
        }

        // Strings (Rust and Go single quotes are handled as char literals below)
        let single_quote_string =
            character == '\'' && !matches!(language, Language::Rust | Language::Go);
        if character == '"' || single_quote_string {
            let end = scan_string(bytes, index, character as u8);
            push(&mut tokens, "tok-str", &content[index..end]);
            index = end;
            declare_next = false;
            continue;
        }
        if matches!(language, Language::Rust | Language::Go) && character == '\'' {
            if let Some(end) = scan_char_literal(bytes, index) {
                push(&mut tokens, "tok-str", &content[index..end]);
                index = end;
                continue;
            }
        }
        if supports_backticks(language) && character == '`' {
            let end = scan_string(bytes, index, b'`');
            push(&mut tokens, "tok-str", &content[index..end]);
            index = end;
            declare_next = false;
            continue;
        }

        // Numbers and CSS hex colors
        if character.is_ascii_digit()
            || (language == Language::Css
                && character == '#'
                && bytes
                    .get(index + 1)
                    .is_some_and(|byte| byte.is_ascii_hexdigit()))
        {
            let mut end = index + character.len_utf8();
            while end < bytes.len() {
                let next = content[end..].chars().next().unwrap_or('\0');
                if next.is_ascii_alphanumeric() || next == '_' || next == '.' {
                    end += next.len_utf8();
                } else {
                    break;
                }
            }
            push(&mut tokens, "tok-num", &content[index..end]);
            index = end;
            declare_next = false;
            continue;
        }

        // Shell variables
        if language == Language::Shell && character == '$' {
            let mut end = index + 1;
            while end < bytes.len() {
                let next = content[end..].chars().next().unwrap_or('\0');
                if is_ident_continue(next) {
                    end += next.len_utf8();
                } else {
                    break;
                }
            }
            if end > index + 1 {
                push(&mut tokens, "tok-prop", &content[index..end]);
                index = end;
                continue;
            }
        }

        // CSS at-rules
        if language == Language::Css && character == '@' {
            let mut end = index + 1;
            while end < bytes.len() {
                let next = content[end..].chars().next().unwrap_or('\0');
                if is_ident_continue(next) {
                    end += next.len_utf8();
                } else {
                    break;
                }
            }
            if end > index + 1 {
                push(&mut tokens, "tok-kw", &content[index..end]);
                index = end;
                continue;
            }
        }

        // Identifiers and keywords
        if is_ident_start(character) {
            let mut end = index + character.len_utf8();
            while end < bytes.len() {
                let next = content[end..].chars().next().unwrap_or('\0');
                if is_ident_continue(next) {
                    end += next.len_utf8();
                } else {
                    break;
                }
            }
            let word = &content[index..end];
            if keyword(language, word) {
                declare_next = matches!(
                    word,
                    "fn" | "function"
                        | "def"
                        | "func"
                        | "class"
                        | "struct"
                        | "enum"
                        | "trait"
                        | "interface"
                        | "type"
                );
                push(&mut tokens, "tok-kw", word);
            } else if declare_next {
                declare_next = false;
                push(&mut tokens, "tok-fn", word);
            } else if language == Language::Rust && bytes.get(end) == Some(&b'!') {
                push(&mut tokens, "tok-macro", &content[index..=end]);
                end += 1;
            } else if bytes
                .get(end..)
                .and_then(|slice| slice.iter().find(|byte| !byte.is_ascii_whitespace()))
                == Some(&b'(')
            {
                push(&mut tokens, "tok-fn", word);
            } else if matches!(
                language,
                Language::Rust | Language::TypeScript | Language::Go
            ) && word.chars().next().is_some_and(char::is_uppercase)
            {
                push(&mut tokens, "tok-type", word);
            } else {
                push(&mut tokens, "", word);
            }
            index = end;
            continue;
        }

        // Everything else: keep runs of punctuation/whitespace together.
        let mut end = index + character.len_utf8();
        while end < bytes.len() {
            let next = content[end..].chars().next().unwrap_or('\0');
            if is_ident_start(next) || next.is_ascii_digit() || next == '"' || next == '\'' {
                break;
            }
            if next == '/' && bytes.get(end + 1) == Some(&b'/') {
                break;
            }
            if next == '#' && matches!(language, Language::Python | Language::Shell) {
                break;
            }
            end += next.len_utf8();
        }
        push(&mut tokens, "", &content[index..end]);
        index = end;
    }
    tokens
}

fn highlight_json(content: &str) -> Vec<Token> {
    let bytes = content.as_bytes();
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        let rest = &content[index..];
        let character = rest.chars().next().unwrap_or('\0');
        if character == '"' {
            let end = scan_string(bytes, index, b'"');
            let after = content[end..].trim_start();
            let class = if after.starts_with(':') {
                "tok-prop"
            } else {
                "tok-str"
            };
            push(&mut tokens, class, &content[index..end]);
            index = end;
        } else if character == '-' || character.is_ascii_digit() {
            let mut end = index + character.len_utf8();
            while end < bytes.len() {
                let next = content[end..].chars().next().unwrap_or('\0');
                if next.is_ascii_alphanumeric() || matches!(next, '.' | '+' | '-') {
                    end += next.len_utf8();
                } else {
                    break;
                }
            }
            push(&mut tokens, "tok-num", &content[index..end]);
            index = end;
        } else if character.is_ascii_alphabetic() {
            let mut end = index + character.len_utf8();
            while end < bytes.len() {
                let next = content[end..].chars().next().unwrap_or('\0');
                if next.is_ascii_alphabetic() {
                    end += next.len_utf8();
                } else {
                    break;
                }
            }
            let word = &content[index..end];
            let class = if matches!(word, "true" | "false" | "null") {
                "tok-kw"
            } else {
                ""
            };
            push(&mut tokens, class, word);
            index = end;
        } else {
            let mut end = index + character.len_utf8();
            while end < bytes.len() {
                let next = content[end..].chars().next().unwrap_or('\0');
                if next == '"' || next == '-' || next.is_ascii_alphanumeric() {
                    break;
                }
                end += next.len_utf8();
            }
            push(&mut tokens, "", &content[index..end]);
            index = end;
        }
    }
    tokens
}

fn highlight_markdown(content: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut in_code_fence = false;
    for line in content.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_code_fence = !in_code_fence;
            push(&mut tokens, "tok-str", line);
            continue;
        }
        if in_code_fence {
            push(&mut tokens, "tok-str", line);
            continue;
        }
        if trimmed.starts_with('#') {
            push(&mut tokens, "tok-kw", line);
            continue;
        }
        if trimmed.starts_with('>') {
            push(&mut tokens, "tok-com", line);
            continue;
        }
        // Inline code spans
        let mut rest = line;
        let mut in_code = false;
        while !rest.is_empty() {
            if let Some(tick) = rest.find('`') {
                let (before, after) = rest.split_at(tick);
                if !before.is_empty() {
                    push(&mut tokens, if in_code { "tok-str" } else { "" }, before);
                }
                push(&mut tokens, "tok-str", "`");
                rest = &after[1..];
                in_code = !in_code;
            } else {
                push(&mut tokens, if in_code { "tok-str" } else { "" }, rest);
                break;
            }
        }
    }
    tokens
}

fn highlight_html(content: &str) -> Vec<Token> {
    let bytes = content.as_bytes();
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index..].starts_with(b"<!--") {
            let end = content[index + 4..]
                .find("-->")
                .map(|offset| index + 4 + offset + 3)
                .unwrap_or(bytes.len());
            push(&mut tokens, "tok-com", &content[index..end]);
            index = end;
            continue;
        }
        if bytes[index] == b'<' {
            let end = content[index..]
                .find('>')
                .map(|offset| index + offset + 1)
                .unwrap_or(bytes.len());
            let tag = &content[index..end];
            let inner = tag.trim_start_matches('<').trim_start_matches('/');
            let prefix_len = tag.len() - inner.len();
            let name_len = inner
                .find(|character: char| character.is_whitespace() || matches!(character, '>' | '/'))
                .unwrap_or(inner.len());
            let name_end = index + prefix_len + name_len;
            push(&mut tokens, "", &content[index..index + prefix_len]);
            push(
                &mut tokens,
                "tok-tag",
                &content[index + prefix_len..name_end],
            );
            let mut cursor = name_end;
            while cursor < end {
                let rest = &content[cursor..end];
                let character = rest.chars().next().unwrap_or('\0');
                if character == '"' || character == '\'' {
                    let string_end = scan_string(bytes, cursor, character as u8).min(end);
                    push(&mut tokens, "tok-str", &content[cursor..string_end]);
                    cursor = string_end;
                } else if character.is_alphabetic() || character == '-' {
                    let mut attribute_end = cursor + character.len_utf8();
                    while attribute_end < end {
                        let next = content[attribute_end..].chars().next().unwrap_or('\0');
                        if next.is_alphanumeric() || matches!(next, '-' | ':' | '_') {
                            attribute_end += next.len_utf8();
                        } else {
                            break;
                        }
                    }
                    push(&mut tokens, "tok-attr", &content[cursor..attribute_end]);
                    cursor = attribute_end;
                } else {
                    let mut punctuation_end = cursor + character.len_utf8();
                    while punctuation_end < end {
                        let next = content[punctuation_end..].chars().next().unwrap_or('\0');
                        if next == '"'
                            || next == '\''
                            || next.is_alphabetic()
                            || next == '-'
                            || next == '>'
                        {
                            break;
                        }
                        punctuation_end += next.len_utf8();
                    }
                    push(&mut tokens, "", &content[cursor..punctuation_end]);
                    cursor = punctuation_end;
                }
            }
            if cursor < end {
                push(&mut tokens, "", &content[cursor..end]);
            }
            index = end;
            continue;
        }
        let end = content[index..]
            .find('<')
            .map(|offset| index + offset)
            .unwrap_or(bytes.len());
        push(&mut tokens, "", &content[index..end]);
        index = end;
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joined(tokens: &[Token]) -> String {
        tokens.iter().map(|token| token.text.as_str()).collect()
    }

    #[test]
    fn detects_languages_and_labels() {
        assert_eq!(Language::from_path("/repo/src/main.rs"), Language::Rust);
        assert_eq!(Language::from_path("/repo/app.tsx"), Language::TypeScript);
        assert_eq!(Language::from_path("/repo/package.json"), Language::Json);
        assert_eq!(Language::from_path("/repo/README.md"), Language::Markdown);
        let language = Language::from_path("/repo/src/main.rs");
        assert_eq!(language.label(), "Rust");
    }

    #[test]
    fn rust_tokens_cover_keywords_functions_macros_strings_comments_numbers() {
        let source = "// hi\nfn main() {\n    let x: u32 = 42;\n    println!(\"ok\");\n}\n";
        let tokens = Language::Rust.highlight(source);
        assert_eq!(joined(&tokens), source);
        assert!(tokens
            .iter()
            .any(|token| token.class == "tok-kw" && token.text == "fn"));
        assert!(tokens
            .iter()
            .any(|token| token.class == "tok-fn" && token.text == "main"));
        assert!(tokens
            .iter()
            .any(|token| token.class == "tok-macro" && token.text == "println!"));
        assert!(tokens
            .iter()
            .any(|token| token.class == "tok-str" && token.text == "\"ok\""));
        assert!(tokens
            .iter()
            .any(|token| token.class == "tok-com" && token.text == "// hi"));
        assert!(tokens
            .iter()
            .any(|token| token.class == "tok-num" && token.text == "42"));
    }

    #[test]
    fn json_separates_keys_from_string_values() {
        let source = "{\"name\": \"neema\", \"count\": 3, \"ok\": true}";
        let tokens = Language::Json.highlight(source);
        assert_eq!(joined(&tokens), source);
        assert!(tokens
            .iter()
            .any(|token| token.class == "tok-prop" && token.text == "\"name\""));
        assert!(tokens
            .iter()
            .any(|token| token.class == "tok-str" && token.text == "\"neema\""));
        assert!(tokens
            .iter()
            .any(|token| token.class == "tok-kw" && token.text == "true"));
    }

    #[test]
    fn markdown_highlights_headings_and_code_fences() {
        let source = "# title\n\n`code` and text\n```\nlet x = 1;\n```\n";
        let tokens = Language::Markdown.highlight(source);
        assert_eq!(joined(&tokens), source);
        assert!(tokens
            .iter()
            .any(|token| token.class == "tok-kw" && token.text.starts_with("# title")));
        assert!(tokens
            .iter()
            .any(|token| token.class == "tok-str" && token.text == "`code`"));
    }

    #[test]
    fn html_preserves_source_and_colors_tags_attributes_and_comments() {
        let source = "<!-- hi -->\n<div class=\"box\">text</div>";
        let tokens = Language::Html.highlight(source);
        assert_eq!(joined(&tokens), source);
        assert!(tokens
            .iter()
            .any(|token| token.class == "tok-com" && token.text == "<!-- hi -->"));
        assert!(tokens
            .iter()
            .any(|token| token.class == "tok-tag" && token.text == "div"));
        assert!(tokens
            .iter()
            .any(|token| token.class == "tok-attr" && token.text == "class"));
    }

    #[test]
    fn large_files_skip_coloring_to_keep_typing_fast() {
        let large = "a".repeat(HIGHLIGHT_LIMIT_BYTES + 1);
        let tokens = Language::Rust.highlight(&large);
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].text.len(), large.len());
    }
}
