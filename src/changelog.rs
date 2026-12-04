//! The changelog (CHANGELOG.md at the repository's root), built into the app. It's the
//! one source of each version's notes: the "what's new" card after updating, the
//! notes dialog, the history in Settings, and (in the release workflow) the GitHub
//! release's description all read their version's section of it.
//!
//! The file follows Keep a Changelog: a `## [version] - date` heading per version, newest
//! first, with `### Añadido`, `### Corregido`… under it, and an `## [Sin publicar]` one
//! on top for what's merged but not released yet.

pub const TEXT: &str = include_str!("../CHANGELOG.md");

/// One version's entry.
#[derive(Debug, PartialEq)]
pub struct Release {
    /// The version as written (`0.5.0-beta`), or "Sin publicar" for the unreleased one.
    pub version: String,
    pub date: Option<String>,
    /// Its notes, Markdown, without the version heading or the link references.
    pub body: String,
}

impl Release {
    /// The entry for what's merged but not released yet.
    pub fn unreleased(&self) -> bool {
        matches!(self.version.to_lowercase().as_str(), "sin publicar" | "unreleased")
    }
}

/// Every entry of `md`, newest first; ones with nothing written under them are left out.
pub fn parse(md: &str) -> Vec<Release> {
    let mut out: Vec<Release> = Vec::new();
    let mut in_comment = false;
    for line in md.lines() {
        let t = line.trim();
        // HTML comments (the how-to at the top) aren't notes.
        if in_comment || t.starts_with("<!--") {
            in_comment = !t.contains("-->");
            continue;
        }
        if let Some(h) = t.strip_prefix("## ") {
            let h = h.trim();
            let (name, rest) = match h.strip_prefix('[').and_then(|r| r.split_once(']')) {
                Some((name, rest)) => (name.trim(), rest),
                None => (h.split_whitespace().next().unwrap_or(h), h.split_once(char::is_whitespace).map_or("", |(_, r)| r)),
            };
            let date = rest.trim().trim_start_matches(['-', '–', '—']).trim();
            out.push(Release { version: name.trim_start_matches('v').to_owned(), date: (!date.is_empty()).then(|| date.to_owned()), body: String::new() });
            continue;
        }
        // Link references (`[0.4.0]: https://…`) only make the headings links on GitHub.
        if t.starts_with('[') && t.split_once("]: ").is_some_and(|(_, u)| u.trim().starts_with("http")) {
            continue;
        }
        if let Some(r) = out.last_mut() {
            r.body.push_str(line);
            r.body.push('\n');
        }
    }
    for r in &mut out {
        r.body = r.body.trim().to_owned();
    }
    out.retain(|r| !r.body.is_empty());
    out
}

/// The built-in changelog's entries.
pub fn releases() -> Vec<Release> {
    parse(TEXT)
}

/// `version`'s notes from the built-in changelog, if it has an entry for it.
pub fn notes(version: &str) -> Option<String> {
    let version = version.trim_start_matches('v');
    releases().into_iter().find(|r| r.version == version).map(|r| r.body)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MD: &str = "# Historial de cambios\n\nIntro.\n\n<!--\nCómo usarlo:\n## no es una versión\n-->\n\n## [Sin publicar]\n\n## [0.5.0-beta] - 2026-12-03\n\nBeta.\n\n### Añadido\n- **Uno:** algo.\n\n## [0.4.0] - 2026-12-02\n\n### Añadido\n- Dos.\n\n[Sin publicar]: https://example.com/compare\n[0.4.0]: https://example.com/v0.4.0\n";

    #[test]
    fn reads_each_version_and_skips_empty_ones() {
        let r = parse(MD);
        assert_eq!(r.len(), 2, "{r:?}");
        assert_eq!(r[0].version, "0.5.0-beta");
        assert_eq!(r[0].date.as_deref(), Some("2026-12-03"));
        assert_eq!(r[0].body, "Beta.\n\n### Añadido\n- **Uno:** algo.");
        assert_eq!(r[1].body, "### Añadido\n- Dos.");
    }

    /// The real file parses, has the version being built (or an unreleased entry, on
    /// a build from main), and lists every version newest first.
    #[test]
    fn the_built_in_changelog_has_this_version() {
        let r = releases();
        assert!(!r.is_empty());
        let current = env!("CARGO_PKG_VERSION");
        assert!(r.iter().any(|r| r.version == current || r.unreleased()), "CHANGELOG.md has no entry for {current}");
        let released: Vec<_> = r.iter().filter(|r| !r.unreleased()).map(|r| r.version.as_str()).collect();
        for w in released.windows(2) {
            assert!(crate::update::newer(w[0], w[1]), "CHANGELOG.md: {} should come before {}", w[0], w[1]);
        }
        assert!(notes("v0.4.0").is_some());
    }
}
