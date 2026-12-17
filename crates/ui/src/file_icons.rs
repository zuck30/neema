//! File type icons sourced from the MIT-licensed vscode-icons set (`crates/ui/file-icons/LICENSE.txt`).

fn svg(name: &str) -> &'static str {
    match name {
        "c" => include_str!("../file-icons/c.svg"),
        "cargo" => include_str!("../file-icons/cargo.svg"),
        "config" => include_str!("../file-icons/config.svg"),
        "cpp" => include_str!("../file-icons/cpp.svg"),
        "css" => include_str!("../file-icons/css.svg"),
        "default-file" => include_str!("../file-icons/default-file.svg"),
        "docker" => include_str!("../file-icons/docker.svg"),
        "eslint" => include_str!("../file-icons/eslint.svg"),
        "git" => include_str!("../file-icons/git.svg"),
        "go" => include_str!("../file-icons/go.svg"),
        "html" => include_str!("../file-icons/html.svg"),
        "image" => include_str!("../file-icons/image.svg"),
        "java" => include_str!("../file-icons/java.svg"),
        "javascript" => include_str!("../file-icons/javascript.svg"),
        "json" => include_str!("../file-icons/json.svg"),
        "kotlin" => include_str!("../file-icons/kotlin.svg"),
        "license" => include_str!("../file-icons/license.svg"),
        "lua" => include_str!("../file-icons/lua.svg"),
        "markdown" => include_str!("../file-icons/markdown.svg"),
        "npm" => include_str!("../file-icons/npm.svg"),
        "php" => include_str!("../file-icons/php.svg"),
        "prettier" => include_str!("../file-icons/prettier.svg"),
        "python" => include_str!("../file-icons/python.svg"),
        "reactjs" => include_str!("../file-icons/reactjs.svg"),
        "reactts" => include_str!("../file-icons/reactts.svg"),
        "readme" => include_str!("../file-icons/readme.svg"),
        "ruby" => include_str!("../file-icons/ruby.svg"),
        "rust" => include_str!("../file-icons/rust.svg"),
        "shell" => include_str!("../file-icons/shell.svg"),
        "sql" => include_str!("../file-icons/sql.svg"),
        "svelte" => include_str!("../file-icons/svelte.svg"),
        "svg" => include_str!("../file-icons/svg.svg"),
        "swift" => include_str!("../file-icons/swift.svg"),
        "text" => include_str!("../file-icons/text.svg"),
        "toml" => include_str!("../file-icons/toml.svg"),
        "typescript" => include_str!("../file-icons/typescript.svg"),
        "typescriptdef" => include_str!("../file-icons/typescriptdef.svg"),
        "vue" => include_str!("../file-icons/vue.svg"),
        "xml" => include_str!("../file-icons/xml.svg"),
        "yaml" => include_str!("../file-icons/yaml.svg"),
        "zsh" => include_str!("../file-icons/zsh.svg"),
        _ => include_str!("../file-icons/default-file.svg"),
    }
}

/// Return the inline svg for a file name, based on special names and extension.
pub fn svg_for_file(name: &str) -> &'static str {
    let lower = name.to_ascii_lowercase();
    let by_name = match lower.as_str() {
        "cargo.toml" | "cargo.lock" => Some("cargo"),
        "package.json" | "package-lock.json" | "npm-shrinkwrap.json" => Some("npm"),
        "readme" | "readme.md" | "readme.markdown" | "readme.txt" => Some("readme"),
        "license" | "licence" | "license.md" | "license.txt" | "licence.md" => Some("license"),
        "dockerfile"
        | "docker-compose.yml"
        | "docker-compose.yaml"
        | "compose.yml"
        | "compose.yaml" => Some("docker"),
        ".gitignore" | ".gitattributes" | ".gitmodules" | ".gitconfig" => Some("git"),
        ".eslintrc" | ".eslintrc.json" | ".eslintrc.js" | ".eslintrc.cjs" => Some("eslint"),
        ".prettierrc" | ".prettierrc.json" | ".prettierrc.js" | ".prettierignore" => {
            Some("prettier")
        }
        _ => None,
    };
    if let Some(icon) = by_name {
        return svg(icon);
    }
    if lower.starts_with("dockerfile.") {
        return svg("docker");
    }
    if lower.starts_with("eslint.config") {
        return svg("eslint");
    }
    if lower.starts_with("prettier.config") {
        return svg("prettier");
    }
    if lower.ends_with(".d.ts") {
        return svg("typescriptdef");
    }
    let extension = lower.rsplit_once('.').map(|(_, ext)| ext).unwrap_or("");
    let icon = match extension {
        "rs" => "rust",
        "ts" | "mts" | "cts" => "typescript",
        "tsx" => "reactts",
        "js" | "mjs" | "cjs" => "javascript",
        "jsx" => "reactjs",
        "json" | "jsonc" => "json",
        "md" | "mdx" | "markdown" => "markdown",
        "css" | "scss" | "less" => "css",
        "html" | "htm" => "html",
        "xml" => "xml",
        "svg" => "svg",
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico" | "avif" => "image",
        "py" | "pyi" => "python",
        "sh" | "bash" | "fish" => "shell",
        "zsh" => "zsh",
        "go" => "go",
        "toml" => "toml",
        "yml" | "yaml" => "yaml",
        "c" | "h" => "c",
        "cpp" | "cc" | "cxx" | "hpp" | "hh" => "cpp",
        "java" => "java",
        "rb" => "ruby",
        "php" => "php",
        "sql" => "sql",
        "swift" => "swift",
        "kt" | "kts" => "kotlin",
        "lua" => "lua",
        "vue" => "vue",
        "svelte" => "svelte",
        "txt" | "log" => "text",
        "ini" | "cfg" | "conf" => "config",
        "gitignore" | "gitattributes" | "gitmodules" => "git",
        _ => "default-file",
    };
    svg(icon)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_icons_by_name_and_extension() {
        assert!(svg_for_file("main.rs").contains("<svg"));
        assert!(svg_for_file("Cargo.toml").contains("svg"));
        assert!(svg_for_file("README.md").contains("svg"));
        assert!(svg_for_file("unknown.bin").contains("svg"));
    }
}
