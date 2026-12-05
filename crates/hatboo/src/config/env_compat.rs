//! Canonical `HATBOO_` environment prefix with legacy `GOOSE_` compatibility.
//!
//! Hatboo was forked from Goose. Every environment variable that used to be
//! read as `GOOSE_*` is now documented as `HATBOO_*`. Two mechanisms keep the
//! old names working:
//!
//! * [`promote_hatboo_prefix`] mirrors every `HATBOO_*` variable into the
//!   matching `GOOSE_*` name once at process start, so inherited code that
//!   reads `GOOSE_*` directly keeps working without touching every call site.
//! * [`var_for_key`] and [`var_os_for_key`] resolve the canonical name first
//!   and fall back to the legacy one, for code that reads a known key.
//!
//! New code should use [`var`] / [`var_os`] with the suffix only, e.g.
//! `env_compat::var("MAX_TURNS")`.

use std::ffi::OsString;

/// Canonical prefix. This is what users should set.
pub const CANONICAL_PREFIX: &str = "HATBOO_";
/// Legacy prefix inherited from the upstream fork. Kept as a fallback.
pub const LEGACY_PREFIX: &str = "GOOSE_";

/// Maps `GOOSE_X` to `HATBOO_X`, leaving other names untouched.
pub fn canonical_name(name: &str) -> Option<String> {
    name.strip_prefix(LEGACY_PREFIX)
        .map(|rest| format!("{CANONICAL_PREFIX}{rest}"))
}

/// Maps `HATBOO_X` to `GOOSE_X`, leaving other names untouched.
pub fn legacy_name(name: &str) -> Option<String> {
    name.strip_prefix(CANONICAL_PREFIX)
        .map(|rest| format!("{LEGACY_PREFIX}{rest}"))
}

/// Reads a known key, preferring its canonical `HATBOO_` spelling.
pub fn var_for_key(name: &str) -> Result<String, std::env::VarError> {
    if let Some(canonical) = canonical_name(name) {
        if let Ok(value) = std::env::var(&canonical) {
            return Ok(value);
        }
    }
    if let Some(legacy) = legacy_name(name) {
        if let Ok(value) = std::env::var(&legacy) {
            return Ok(value);
        }
    }
    std::env::var(name)
}

/// OS-string variant of [`var_for_key`].
pub fn var_os_for_key(name: &str) -> Option<OsString> {
    if let Some(canonical) = canonical_name(name) {
        if let Some(value) = std::env::var_os(&canonical) {
            return Some(value);
        }
    }
    if let Some(legacy) = legacy_name(name) {
        if let Some(value) = std::env::var_os(&legacy) {
            return Some(value);
        }
    }
    std::env::var_os(name)
}

/// Reads a variable by suffix, canonical prefix first.
///
/// `env_compat::var("MAX_TURNS")` reads `HATBOO_MAX_TURNS`, then
/// `GOOSE_MAX_TURNS`.
pub fn var(suffix: &str) -> Result<String, std::env::VarError> {
    std::env::var(format!("{CANONICAL_PREFIX}{suffix}"))
        .or_else(|_| std::env::var(format!("{LEGACY_PREFIX}{suffix}")))
}

/// OS-string variant of [`var`].
pub fn var_os(suffix: &str) -> Option<OsString> {
    std::env::var_os(format!("{CANONICAL_PREFIX}{suffix}"))
        .or_else(|| std::env::var_os(format!("{LEGACY_PREFIX}{suffix}")))
}

/// Mirrors every `HATBOO_*` variable into the matching `GOOSE_*` name when the
/// legacy name is unset.
///
/// This is the bridge that lets the inherited code base keep reading
/// `GOOSE_*` while users only ever need the canonical prefix. Call it once,
/// before spawning any thread that reads the environment.
pub fn promote_hatboo_prefix() {
    let vars: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    for (key, value) in vars {
        let Some(key_str) = key.to_str() else {
            continue;
        };
        let Some(legacy) = legacy_name(key_str) else {
            continue;
        };
        if std::env::var_os(&legacy).is_none() {
            std::env::set_var(&legacy, value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_between_prefixes() {
        assert_eq!(canonical_name("GOOSE_MODE").as_deref(), Some("HATBOO_MODE"));
        assert_eq!(legacy_name("HATBOO_MODE").as_deref(), Some("GOOSE_MODE"));
        assert_eq!(canonical_name("PATH"), None);
        assert_eq!(legacy_name("OPENAI_API_KEY"), None);
    }

    #[test]
    fn suffix_helpers_build_both_names() {
        // Reading a suffix that is unset must not panic and must report NotPresent.
        assert!(var("HATBOO_ENV_COMPAT_TEST_SUFFIX").is_err());
        assert!(var_os("HATBOO_ENV_COMPAT_TEST_SUFFIX").is_none());
    }
}
