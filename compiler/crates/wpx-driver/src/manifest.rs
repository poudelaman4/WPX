//! `wpx.toml` manifest loading and validation (2.4 §3.1, 4.3 §5 step 1).
//!
//! The manifest is the project's only build input besides source and locks.
//! Structural problems are reported as `E-WPX244` by the driver; a header ↔
//! manifest mismatch is also `E-WPX244` (2.4 §3.8).

use std::fmt;
use std::path::Path;

use wpx_resolve::PackageKind;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DepSource {
    /// WPX library sourced from a local path (relative to the declaring root).
    Path(String),
    /// WPX library sourced from git, pinned to a tag.
    Git { url: String, tag: String },
    /// Composer package, resolved by Composer's own semver.
    Composer { version: String },
}

#[derive(Clone, Debug)]
pub struct Dependency {
    /// Package id as written in the manifest (e.g. `acme/student-core`).
    pub id: String,
    pub source: DepSource,
}

#[derive(Clone, Debug, Default)]
pub struct AllowLists {
    pub wp: Vec<String>,
    pub php: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetContext {
    Frontend,
    Admin,
    Editor,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetDecl {
    pub is_script: bool,
    pub handle: String,
    pub file: String,
    pub context: AssetContext,
    pub deps: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Manifest {
    pub kind: PackageKind,
    pub name: String,
    pub slug: String,
    pub version: String,
    pub entry: String,
    pub dependencies: Vec<Dependency>,
    /// `[requires.plugins]` slug → constraint (runtime WP plugin gates).
    pub requires_plugins: Vec<(String, String)>,
    pub allowlists: AllowLists,
    /// `[native.requires]` Composer package → constraint (library requirement).
    pub native_requires: Vec<(String, String)>,
    pub output: String,
    /// `[build] strict_capabilities` (root app only): unknown capabilities
    /// are build errors (E-WPX210) instead of warnings (3.4 §4.3).
    pub strict_capabilities: bool,
    /// `[assets]` enqueue declarations (root app only, 8.5/D-187).
    pub assets: Vec<AssetDecl>,
    /// `[admin] footer_text`: replaces the core "Thank you for creating
    /// with WordPress" credit (empty string hides it).
    pub admin_footer_text: Option<String>,
    /// `[admin] footer_version`: replaces the "Version x.y" admin footer
    /// segment (empty string hides it).
    pub admin_footer_version: Option<String>,
}

#[derive(Clone, Debug)]
pub struct ManifestError {
    pub message: String,
    pub hint: Option<String>,
}

impl ManifestError {
    fn new(message: impl Into<String>) -> Self {
        Self { message: message.into(), hint: None }
    }

    fn hinted(message: impl Into<String>, hint: impl Into<String>) -> Self {
        Self { message: message.into(), hint: Some(hint.into()) }
    }
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ManifestError {}

pub fn slug_is_valid(slug: &str) -> bool {
    if slug.is_empty() {
        return false;
    }
    let mut seg_nonempty = false;
    for (i, c) in slug.chars().enumerate() {
        match c {
            '-' => {
                if !seg_nonempty {
                    return false;
                }
                seg_nonempty = false;
            }
            'a'..='z' | '0'..='9' => seg_nonempty = true,
            _ => return false,
        }
        if i == 0 && !matches!(c, 'a'..='z' | '0'..='9') {
            return false;
        }
    }
    seg_nonempty
}

impl Manifest {
    /// Read and parse `wpx.toml` from disk.
    pub fn load(path: &Path) -> Result<Manifest, ManifestError> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| ManifestError::new(format!("cannot read {}: {e}", path.display())))?;
        Manifest::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Manifest, ManifestError> {
        let value: toml::Value = toml::from_str(text)
            .map_err(|e| ManifestError::new(format!("invalid wpx.toml: {e}")))?;
        let root = value
            .as_table()
            .ok_or_else(|| ManifestError::new("wpx.toml must be a TOML table"))?;

        let package = root
            .get("package")
            .and_then(|v| v.as_table())
            .ok_or_else(|| ManifestError::new("missing [package] table"))?;

        let kind = match string_field(package, "kind", "[package]")?.as_str() {
            "app" => PackageKind::App,
            "library" => PackageKind::Library,
            other => {
                return Err(ManifestError::hinted(
                    format!("[package] kind must be \"app\" or \"library\", got \"{other}\""),
                    "0.1 supports app and library packages",
                ))
            }
        };
        let name = string_field(package, "name", "[package]")?;
        let slug = string_field(package, "slug", "[package]")?;
        if !slug_is_valid(&slug) {
            return Err(ManifestError::hinted(
                format!("[package] slug \"{slug}\" is not a valid slug"),
                "lowercase [a-z0-9] segments separated by single hyphens",
            ));
        }
        let version = string_field(package, "version", "[package]")?;
        let entry = string_field(package, "entry", "[package]")?;
        if !entry.ends_with(".wpx") || entry.starts_with('/') {
            return Err(ManifestError::hinted(
                format!("[package] entry \"{entry}\" must be a relative .wpx path"),
                "e.g. entry = \"plugin.wpx\"",
            ));
        }

        let mut dependencies = Vec::new();
        if let Some(deps) = root.get("dependencies") {
            let deps = deps
                .as_table()
                .ok_or_else(|| ManifestError::new("[dependencies] must be a table"))?;
            for (id, spec) in deps {
                let table = spec.as_table().ok_or_else(|| {
                    ManifestError::new(format!("dependency \"{id}\" must be an inline table"))
                })?;
                dependencies.push(Dependency { id: id.clone(), source: parse_dep(id, table)? });
            }
            dependencies.sort_by(|a, b| a.id.cmp(&b.id));
        }

        let mut requires_plugins = Vec::new();
        if let Some(requires) = root.get("requires").and_then(|v| v.as_table()) {
            if let Some(plugins) = requires.get("plugins") {
                let plugins = plugins
                    .as_table()
                    .ok_or_else(|| ManifestError::new("[requires.plugins] must be a table"))?;
                for (slug, constraint) in plugins {
                    let constraint = constraint.as_str().ok_or_else(|| {
                        ManifestError::new(format!(
                            "[requires.plugins] \"{slug}\" must be a version constraint string"
                        ))
                    })?;
                    requires_plugins.push((slug.clone(), constraint.to_string()));
                }
                requires_plugins.sort_by(|a, b| a.0.cmp(&b.0));
            }
        }

        let mut allowlists = AllowLists::default();
        if let Some(allow) = root.get("allowlists").and_then(|v| v.as_table()) {
            allowlists.wp = string_array(allow.get("wp"), "[allowlists] wp")?;
            allowlists.php = string_array(allow.get("php"), "[allowlists] php")?;
        }

        let mut native_requires = Vec::new();
        if let Some(native) = root.get("native").and_then(|v| v.as_table()) {
            if let Some(req) = native.get("requires") {
                let req = req
                    .as_table()
                    .ok_or_else(|| ManifestError::new("[native.requires] must be a table"))?;
                for (id, constraint) in req {
                    let constraint = constraint.as_str().ok_or_else(|| {
                        ManifestError::new(format!(
                            "[native.requires] \"{id}\" must be a version constraint string"
                        ))
                    })?;
                    native_requires.push((id.clone(), constraint.to_string()));
                }
                native_requires.sort_by(|a, b| a.0.cmp(&b.0));
            }
        }

        let mut assets: Vec<AssetDecl> = Vec::new();
        if let Some(assets_table) = root.get("assets") {
            let at = assets_table
                .as_table()
                .ok_or_else(|| ManifestError::new("[assets] must be a table"))?;
            for (key, is_script) in [("styles", false), ("scripts", true)] {
                if let Some(list) = at.get(key) {
                    let arr = list
                        .as_array()
                        .ok_or_else(|| ManifestError::new(format!("[assets] {key} must be an array of tables")))?;
                    for item in arr {
                        let t = item
                            .as_table()
                            .ok_or_else(|| ManifestError::new(format!("[assets] {key} entries must be inline tables")))?;
                        let handle = t.get("handle").and_then(|v| v.as_str()).unwrap_or("");
                        let handle_ok = !handle.is_empty()
                            && handle.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-');
                        if !handle_ok {
                            return Err(ManifestError::new(format!(
                                "[assets] {key} handle \"{handle}\" must be lowercase [a-z0-9_-]+"
                            )));
                        }
                        if assets.iter().any(|a| a.is_script == is_script && a.handle == handle) {
                            return Err(ManifestError::new(format!("[assets] duplicate {key} handle \"{handle}\"")));
                        }
                        let file = t.get("file").and_then(|v| v.as_str()).unwrap_or("");
                        let file_ok = !file.is_empty()
                            && !file.starts_with('/')
                            && !file.split('/').any(|seg| seg == "..");
                        if !file_ok {
                            return Err(ManifestError::new(format!(
                                "[assets] {key} \"{handle}\" file must be a project-relative path"
                            )));
                        }
                        let context = match t.get("context") {
                            None => AssetContext::Frontend,
                            Some(v) => match v.as_str() {
                                Some("frontend") => AssetContext::Frontend,
                                Some("admin") => AssetContext::Admin,
                                Some("editor") => AssetContext::Editor,
                                other => {
                                    return Err(ManifestError::new(format!(
                                        "[assets] {key} \"{handle}\" context must be frontend, admin, or editor, got \"{}\"",
                                        other.unwrap_or("")
                                    )))
                                }
                            },
                        };
                        let deps = string_array(t.get("deps"), &format!("[assets] {key} \"{handle}\" deps"))?;
                        assets.push(AssetDecl {
                            is_script,
                            handle: handle.to_string(),
                            file: file.to_string(),
                            context,
                            deps,
                        });
                    }
                }
            }
        }

        let (admin_footer_text, admin_footer_version) = match root.get("admin") {
            None => (None, None),
            Some(v) => {
                let t = v
                    .as_table()
                    .ok_or_else(|| ManifestError::new("[admin] must be a table"))?;
                let text = match t.get("footer_text") {
                    None => None,
                    Some(v) => Some(
                        v.as_str()
                            .ok_or_else(|| ManifestError::new("[admin] footer_text must be a string"))?
                            .to_string(),
                    ),
                };
                let version = match t.get("footer_version") {
                    None => None,
                    Some(v) => Some(
                        v.as_str()
                            .ok_or_else(|| ManifestError::new("[admin] footer_version must be a string"))?
                            .to_string(),
                    ),
                };
                (text, version)
            }
        };

        let output = root
            .get("build")
            .and_then(|v| v.as_table())
            .and_then(|t| t.get("output"))
            .and_then(|v| v.as_str())
            .unwrap_or("dist")
            .to_string();

        let strict_capabilities = match root.get("build").and_then(|v| v.as_table()).and_then(|t| t.get("strict_capabilities")) {
            None => false,
            Some(v) => match v.as_bool() {
                Some(b) => b,
                None => return Err(ManifestError::new("[build] strict_capabilities must be a boolean")),
            },
        };

        Ok(Manifest {
            kind,
            name,
            slug,
            version,
            entry,
            dependencies,
            requires_plugins,
            allowlists,
            native_requires,
            output,
            strict_capabilities,
            assets,
            admin_footer_text,
            admin_footer_version,
        })
    }

    /// The manifest's composer dependencies (spec `{ version = … }`).
    pub fn composer_dependencies(&self) -> Vec<&str> {
        self.dependencies
            .iter()
            .filter(|d| matches!(d.source, DepSource::Composer { .. }))
            .map(|d| d.id.as_str())
            .collect()
    }
}

fn parse_dep(id: &str, table: &toml::Table) -> Result<DepSource, ManifestError> {
    let path = table.get("path").and_then(|v| v.as_str());
    let git = table.get("git").and_then(|v| v.as_str());
    let tag = table.get("tag").and_then(|v| v.as_str());
    let version = table.get("version").and_then(|v| v.as_str());
    match (path, git, tag, version) {
        (Some(p), None, None, None) => Ok(DepSource::Path(p.to_string())),
        (None, Some(url), Some(tag), None) => {
            Ok(DepSource::Git { url: url.to_string(), tag: tag.to_string() })
        }
        (None, Some(_), None, _) => Err(ManifestError::hinted(
            format!("dependency \"{id}\" uses git without a tag"),
            "pin git dependencies with tag = \"v1.2.3\" (0.1 has no semver registry)",
        )),
        (None, None, _, Some(v)) => Ok(DepSource::Composer { version: v.to_string() }),
        (Some(_), _, _, _) => Err(ManifestError::hinted(
            format!("dependency \"{id}\" mixes path with another source"),
            "use exactly one of path, git+tag, or version",
        )),
        (None, Some(_), _, Some(_)) => Err(ManifestError::hinted(
            format!("dependency \"{id}\" mixes git with version"),
            "use exactly one of path, git+tag, or version",
        )),
        (None, None, None, None) => Err(ManifestError::hinted(
            format!("dependency \"{id}\" has no source"),
            "use { path = … }, { git = …, tag = … }, or { version = … }",
        )),
        (None, None, Some(_), None) => Err(ManifestError::new(format!(
            "dependency \"{id}\" has tag without git"
        ))),
    }
}

fn string_field(table: &toml::Table, key: &str, owner: &str) -> Result<String, ManifestError> {
    table
        .get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| ManifestError::new(format!("missing or non-string {owner} {key}")))
}

fn string_array(value: Option<&toml::Value>, owner: &str) -> Result<Vec<String>, ManifestError> {
    let Some(value) = value else { return Ok(Vec::new()) };
    let arr = value
        .as_array()
        .ok_or_else(|| ManifestError::new(format!("{owner} must be an array of strings")))?;
    let mut out = Vec::with_capacity(arr.len());
    for v in arr {
        out.push(
            v.as_str()
                .ok_or_else(|| ManifestError::new(format!("{owner} must be an array of strings")))?
                .to_string(),
        );
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP: &str = r#"
[package]
kind = "app"
name = "Student Manager"
slug = "student-manager"
version = "0.1.0"
entry = "plugin.wpx"

[dependencies]
"acme/student-core" = { path = "../student-core" }
"symfony/uid" = { version = "^6.4" }

[requires.plugins]
woocommerce = ">=8.0"

[allowlists]
wp = ["wp_strip_all_tags"]

[build]
output = "build"
"#;

    #[test]
    fn parses_full_app_manifest() {
        let m = Manifest::parse(APP).expect("manifest");
        assert_eq!(m.kind, PackageKind::App);
        assert_eq!(m.slug, "student-manager");
        assert_eq!(m.output, "build");
        assert_eq!(m.dependencies.len(), 2);
        assert!(matches!(m.dependencies[0].source, DepSource::Path(_)));
        assert!(matches!(m.dependencies[1].source, DepSource::Composer { .. }));
        assert_eq!(m.requires_plugins, vec![("woocommerce".to_string(), ">=8.0".to_string())]);
        assert_eq!(m.composer_dependencies(), vec!["symfony/uid"]);
    }

    #[test]
    fn rejects_bad_slug_and_kind() {
        let bad = APP.replace("student-manager", "Student_Manager");
        assert!(Manifest::parse(&bad).is_err());
        let bad = APP.replace("kind = \"app\"", "kind = \"plugin\"");
        assert!(Manifest::parse(&bad).is_err());
    }

    #[test]
    fn rejects_unpinned_git() {
        let bad = APP.replace(
            "{ path = \"../student-core\" }",
            "{ git = \"https://example.com/x\" }",
        );
        let err = Manifest::parse(&bad).unwrap_err();
        assert!(err.message.contains("without a tag"), "{}", err.message);
    }

    #[test]
    fn slug_rules() {
        for ok in ["a", "student-manager", "a1-b2", "1x"] {
            assert!(slug_is_valid(ok), "{ok}");
        }
        for bad in ["", "A", "a--b", "-a", "a-", "a_b", "a b"] {
            assert!(!slug_is_valid(bad), "{bad}");
        }
    }
}
