//! Project scaffolding (`wpx new`, Phase 9.2): writes a minimal, compilable
//! starter project (manifest + entry + README + .gitignore).

use std::path::{Path, PathBuf};

use crate::manifest::slug_is_valid;

/// Derive a manifest slug from a directory basename: lowercase, runs of
/// non-`[a-z0-9]` collapse to `-`, trimmed. Digit-leading results get an
/// `app-` prefix so the slug stays a valid WordPress slug segment.
fn slug_from_dir_name(name: &str) -> String {
    let mut out = String::new();
    let mut last_dash = true; // suppress leading dashes
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        format!("app-{out}")
    } else {
        out
    }
}

/// PascalCase identifier for the plugin struct, from a slug
/// (`student-manager` -> `StudentManager`; digit segments get an `N` prefix,
/// mirroring slug normalization in generation).
fn pascal_from_slug(slug: &str) -> String {
    let mut out = String::new();
    for seg in slug.split('-') {
        if seg.is_empty() {
            continue;
        }
        if seg.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            out.push('N');
            out.push_str(seg);
        } else {
            let mut chars = seg.chars();
            if let Some(first) = chars.next() {
                out.push_str(&first.to_ascii_uppercase().to_string());
                out.push_str(chars.as_str());
            }
        }
    }
    if out.is_empty() {
        "App".to_string()
    } else {
        out
    }
}

fn display_name(slug: &str) -> String {
    slug.split('-')
        .filter(|s| !s.is_empty())
        .map(|seg| {
            let mut chars = seg.chars();
            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn manifest_toml(slug: &str, display: &str) -> String {
    format!(
        "[package]\nkind = \"app\"\nname = \"{display}\"\nslug = \"{slug}\"\nversion = \"0.1.0\"\nentry = \"plugin.wpx\"\n\n[dependencies]\n\n[build]\noutput = \"dist\"\n"
    )
}

fn plugin_wpx(slug: &str, display: &str, pascal: &str) -> String {
    let table = format!("{}_items", slug.replace('-', "_"));
    format!(
        "plugin {pascal} {{\n    header {{\n        name: \"{display}\"\n        slug: \"{slug}\"\n        version: \"0.1.0\"\n        requires: php \">=8.3\", wordpress \">=6.5\"\n        api: version \"v1\"\n    }}\n\n    model Item {{\n        storage: table\n        table: \"{table}\"\n        id: int {{ primary }}\n        name: string\n        created_at: datetime {{ auto: now }}\n    }}\n\n    endpoint GET \"/items\" {{\n        permission: capability(\"edit_posts\")\n        return Item.all().limit(20)\n    }}\n}}\n"
    )
}

fn readme(display: &str, slug: &str) -> String {
    format!(
        "# {display}\n\nA WPX plugin scaffold. Build it with:\n\n```sh\nwpx build\nwpx package   # dist/{slug}.zip, ready to upload in wp-admin\n```\n\n- `plugin.wpx` — entry point (header + declarations)\n- `wpx.toml` — package manifest\n- `dist/` — generated artifact (gitignored)\n"
    )
}

/// Create a starter project at `dir`. Returns the created directory path.
/// Errors are human-readable strings for the CLI to print (exit 2).
pub fn scaffold_project(dir: &Path, slug_override: Option<&str>, force: bool) -> Result<PathBuf, String> {
    let base_name = dir
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("cannot derive a project name from `{}`", dir.display()))?;
    let slug = match slug_override {
        Some(s) => s.to_string(),
        None => slug_from_dir_name(&base_name),
    };
    if !slug_is_valid(&slug) {
        return Err(format!(
            "invalid slug \"{slug}\" (lowercase [a-z0-9] segments separated by single hyphens); pass --slug"
        ));
    }

    if dir.exists() && !force {
        let non_empty = std::fs::read_dir(dir).map(|mut rd| rd.next().is_some()).unwrap_or(false);
        if non_empty {
            return Err(format!(
                "`{}` already exists and is not empty (pass --force to scaffold into it)",
                dir.display()
            ));
        }
    }
    std::fs::create_dir_all(dir)
        .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;

    let display = display_name(&slug);
    let pascal = pascal_from_slug(&slug);
    let files: [(&str, String); 4] = [
        ("wpx.toml", manifest_toml(&slug, &display)),
        ("plugin.wpx", plugin_wpx(&slug, &display, &pascal)),
        ("README.md", readme(&display, &slug)),
        (".gitignore", "dist/\n.wpx-deps/\n".to_string()),
    ];
    for (name, contents) in &files {
        std::fs::write(dir.join(name), contents)
            .map_err(|e| format!("cannot write {}: {e}", dir.join(name).display()))?;
    }
    Ok(dir.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_derivation() {
        assert_eq!(slug_from_dir_name("My Plugin"), "my-plugin");
        assert_eq!(slug_from_dir_name("my_plugin"), "my-plugin");
        assert_eq!(slug_from_dir_name("--weird--name--"), "weird-name");
        assert_eq!(slug_from_dir_name("2024-app"), "app-2024-app");
        assert!(slug_is_valid(&slug_from_dir_name("2024-app")));
    }

    #[test]
    fn pascal_names() {
        assert_eq!(pascal_from_slug("student-manager"), "StudentManager");
        assert_eq!(pascal_from_slug("app-2024-app"), "AppN2024App");
        assert_eq!(display_name("student-manager"), "Student Manager");
    }
}
