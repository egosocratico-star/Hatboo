//! Paths that must never be auto-approved, even for read-only tools.
//!
//! There is one shared list, so every inspector agrees on what counts as
//! sensitive: credentials, keys, environment files and secrets directories.
//! Patterns match a lowercased path normalized to forward slashes, which also
//! lets a whole command line be checked.

use once_cell::sync::Lazy;
use regex::Regex;

/// The one list of sensitive path patterns.
///
/// Adapted from Hatboo Shell's shared sensitive-path policy (MIT), which the
/// tool guard and the verifier preparer both read.
static PATTERNS: Lazy<Vec<Regex>> = Lazy::new(|| {
    [
        // A path under .ssh, or the directory itself.
        r"(^|/)\.ssh(/|$)",
        r"(^|/)\.credentials(/|$)",
        r"(^|/)library/keychains(/|$)",
        r"(^|/)\.aws/credentials$",
        r"(^|/)\.config/gh/hosts\.ya?ml$",
        r"(^|/)secrets(/|$)",
        // An env file (.env.local) or a path under an .env directory.
        r"(^|/)\.env($|[./_-])",
        r"(^|/)\.(envrc|netrc)($|/)",
        r"(^|/)auth\.json$",
        r"\.(pem|key|p12|pfx)$",
    ]
    .into_iter()
    .map(|pattern| Regex::new(pattern).expect("sensitive path pattern compiles"))
    .collect()
});

/// Normalizes text the way the patterns expect: forward slashes, lowercase.
pub fn normalize(text: &str) -> String {
    text.replace('\\', "/").to_lowercase()
}

/// True when a single path is sensitive.
pub fn is_sensitive_path(path: &str) -> bool {
    matches(&normalize(path))
}

/// True when arbitrary text (a command line, serialized tool arguments)
/// mentions a sensitive path.
///
/// The text is also split into path-like tokens because patterns anchored at
/// the end of a path (`.env$`, `auth.json$`) would otherwise never match inside
/// a JSON document or a longer command line.
pub fn mentions_sensitive_path(text: &str) -> bool {
    let normalized = normalize(text);
    if matches(&normalized) {
        return true;
    }
    normalized
        .split(|c: char| {
            c.is_whitespace()
                || matches!(
                    c,
                    '"' | '\''
                        | ','
                        | ';'
                        | ':'
                        | '{'
                        | '}'
                        | '('
                        | ')'
                        | '['
                        | ']'
                        | '&'
                        | '|'
                        | '='
                )
        })
        .filter(|token| !token.is_empty())
        .any(matches)
}

fn matches(normalized: &str) -> bool {
    PATTERNS.iter().any(|pattern| pattern.is_match(normalized))
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    #[test_case(r"C:\Users\me\.ssh\id_rsa"; "windows ssh key")]
    #[test_case("/home/me/.ssh"; "ssh directory")]
    #[test_case("~/.aws/credentials"; "aws credentials")]
    #[test_case("C:/Users/me/.config/gh/hosts.yml"; "gh hosts")]
    #[test_case("project/.env"; "env file")]
    #[test_case("project/.env.local"; "env file variant")]
    #[test_case(".env/id_rsa"; "path under an env directory")]
    #[test_case("certs/server.pem"; "pem certificate")]
    #[test_case("deploy/app.key"; "private key")]
    #[test_case("secrets/token.txt"; "secrets directory")]
    #[test_case("config/auth.json"; "auth json")]
    fn sensitive_paths_match(path: &str) {
        assert!(is_sensitive_path(path), "{path} should be sensitive");
    }

    #[test_case("src/main.rs"; "source file")]
    #[test_case("README.md"; "markdown")]
    #[test_case("docs/environment.md"; "environment doc")]
    #[test_case("crates/hatboo/src/env_compat.rs"; "env source module")]
    #[test_case("secrets.rs"; "file named secrets.rs is not a secrets directory")]
    fn ordinary_paths_do_not_match(path: &str) {
        assert!(!is_sensitive_path(path), "{path} should not be sensitive");
    }

    #[test]
    fn finds_sensitive_paths_inside_commands() {
        assert!(mentions_sensitive_path("cat ~/.ssh/id_rsa"));
        assert!(mentions_sensitive_path(
            "Get-Content C:\\Users\\me\\.aws\\credentials"
        ));
        assert!(!mentions_sensitive_path("cargo test -p hatboo"));
    }
}
