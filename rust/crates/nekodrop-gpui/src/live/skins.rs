// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::commands::packs;
use nekodrop_core::store::StoreCatalog;
use std::{fs, io::Write, path::PathBuf};

fn package(path: &Path) -> bool {
    path.file_name().and_then(|s| s.to_str()).is_some_and(|s| {
        let name = s.to_ascii_lowercase();
        name.ends_with(".nekotheme") || name.ends_with(".nekotheme.json")
    })
}
fn files(folder: &Path) -> Vec<PathBuf> {
    let mut files: Vec<_> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|ty| ty.is_file()) && package(&e.path()))
        .map(|e| e.path())
        .collect();
    files.sort_by_cached_key(|p| p.to_string_lossy().to_lowercase());
    files
}
pub(super) fn discover(folder: &Path) -> Vec<Value> {
    let mut all = crate::skin::builtins();
    let mut custom = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for path in files(folder) {
        let Ok(mut t) = packs::validate(&path) else {
            continue;
        };
        if !seen.insert(crate::skin::id(&t).to_ascii_lowercase()) {
            continue;
        }
        // Snapshots carry palette data, not megabytes of encoded art/fonts.
        if let Some(obj) = t.as_object_mut() {
            obj.retain(|k, _| {
                matches!(
                    k.as_str(),
                    "id" | "order"
                        | "kind"
                        | "name"
                        | "mode"
                        | "base"
                        | "colors"
                        | "light"
                        | "dark"
                        | "accent"
                        | "swatch"
                        | "version"
                        | "geometry"
                        | "chrome"
                        | "metrics"
                        | "framedCards"
                        | "colourful"
                        | "brandMark"
                        | "skinStep"
                        | "shadowScale"
                )
            });
        }
        t["_custom"] = json!(true);
        custom.push(t);
    }
    custom.sort_by_cached_key(|t| crate::skin::title(t).to_lowercase());
    all.extend(custom);
    all
}
fn install(folder: &Path, path: &Path, expected: Option<(&str, &str)>) -> Result<String, String> {
    if !package(path) {
        return Err(L::t("theme.err.badExt"));
    }
    let (bytes, t) = packs::read_pack(path)?;
    let id = crate::skin::id(&t);
    if let Some((key, version)) = expected {
        if key != id || t["version"] != version {
            return Err(L::t("store.theme.mismatch"));
        }
    }
    fs::create_dir_all(folder).map_err(err)?;
    let dest = folder.join(format!("{id}.nekotheme"));
    if dest.exists()
        && !packs::validate(&dest).is_ok_and(|v| crate::skin::id(&v).eq_ignore_ascii_case(id))
    {
        return Err(L::t("theme.err.exists"));
    }
    let mut f = tempfile::NamedTempFile::new_in(folder).map_err(err)?;
    f.write_all(&bytes).map_err(err)?;
    f.as_file().sync_all().map_err(err)?;
    f.persist(dest).map_err(err)?;
    Ok(id.into())
}
fn uninstall(folder: &Path, id: &str) -> Result<(), String> {
    // Take paths only from validated local manifests, never from the caller.
    let targets: Vec<_> = files(folder)
        .into_iter()
        .filter(|path| {
            packs::validate(path).is_ok_and(|p| crate::skin::id(&p).eq_ignore_ascii_case(id))
        })
        .collect();
    if targets.is_empty() {
        return Err(L::t("theme.err.notFound"));
    }
    for path in targets {
        fs::remove_file(path).map_err(err)?
    }
    Ok(())
}
impl Desktop {
    fn theme_folder(&self) -> PathBuf {
        self.core.paths().settings.with_file_name("themes")
    }
    fn themes_enabled(&self) -> bool {
        self.core.paths().plugins.parent().is_some_and(|root| {
            load_enabled_modules(&root.join("modules.json")).has(Modules::THEMES)
        })
    }
    pub(super) fn themes(&self) -> Vec<Value> {
        if self.themes_enabled() {
            discover(&self.theme_folder())
        } else {
            Vec::new()
        }
    }
    pub(super) async fn theme_action(&self, name: &str, args: &Value) -> Reply {
        let folder = self.theme_folder();
        if !self.themes_enabled() {
            return Err(L::t("theme.err.moduleRequired"));
        }
        let id = match name {
            "open_themes" => {
                fs::create_dir_all(&folder).map_err(err)?;
                std::process::Command::new("explorer.exe")
                    .arg(folder)
                    .spawn()
                    .map_err(err)?;
                return Ok(Value::Null);
            }
            "remove_custom_theme" => {
                let key = args["id"].as_str().ok_or_else(|| L::t("theme.err.missingId"))?;
                let current = self.core.settings().map_err(err)?.accent;
                uninstall(&folder, key)?;
                if current.eq_ignore_ascii_case(key) {
                    String::new()
                } else {
                    current
                }
            }
            "install_store_theme" => {
                let v = &args["entry"];
                let entry = self
                    .catalog
                    .lock()
                    .unwrap()
                    .themes
                    .iter()
                    .find(|e| {
                        packs::allowed(&e.id)
                            && v["id"] == e.id
                            && v["sha256"] == e.sha256
                            && v["version"] == e.version
                    })
                    .cloned()
                    .ok_or_else(|| L::t("theme.err.refreshStore"))?;
                let tmp = tempfile::tempdir().map_err(err)?;
                let path = StoreCatalog::download_theme(&entry, tmp.path(), None)
                    .await
                    .ok_or_else(|| L::t("theme.err.downloadFailed"))?;
                install(&folder, &path, Some((&entry.id, &entry.version)))?
            }
            "import_theme_dialog" => {
                let Some(f) = rfd::AsyncFileDialog::new()
                    .add_filter("NekoDrop", &["nekotheme", "json"])
                    .pick_file()
                    .await
                else {
                    return Ok(Value::Null);
                };
                install(&folder, f.path(), None)?
            }
            "theme_file" => install(
                &folder,
                Path::new(args["path"].as_str().ok_or_else(|| L::t("theme.err.missingFile"))?),
                None,
            )?,
            _ => return Err(L::t("theme.err.unknownAction")),
        };
        self.core
            .update_settings(&json!({"Accent":id}))
            .map_err(err)?;
        Ok(json!({"accent":id}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nekodrop_core::persistence::AppPaths;
    use zip::{ZipWriter, write::SimpleFileOptions};
    #[tokio::test]
    async fn upgrade_install_replace_remove() {
        let tmp = tempfile::tempdir().unwrap();
        let app = tmp.path().join("app");
        let user = tmp.path().join("profile");
        fs::create_dir_all(&app).unwrap();
        fs::create_dir_all(&user).unwrap();
        fs::write(app.join("modules.json"), br#"{"modules":["themes"]}"#).unwrap();
        let paths = AppPaths::new(&user, &app);
        fs::write(
            &paths.settings,
            b"\xef\xbb\xbf{\"Accent\":\"Old\",\"unknown\":27}",
        )
        .unwrap();
        let d = Desktop {
            plugin_ui: Mutex::default(),
        accounts: Default::default(),
            catalog: Default::default(),
            core: CoreRuntime::new(paths, vec![]),
            staged: Mutex::default(),
        };
        let folder = d.theme_folder();
        fs::create_dir_all(&folder).unwrap();
        let old = folder.join("legacy.nekotheme.json");
        let data = json!({"id":"old","schemaVersion":1,"accent":{"light":"#123456"}});
        fs::write(&old, format!("\u{feff}{data}")).unwrap();
        assert!(d.themes().iter().any(|v| v["id"] == "old"));
        let path = tmp.path().join("test.nekotheme");
        let pack = |id: &str, version: &str| {
            let mut zip = ZipWriter::new(fs::File::create(&path).unwrap());
            zip.start_file("theme.json", SimpleFileOptions::default())
                .unwrap();
            let manifest =
                json!({"schemaVersion":3,"id":id,"version":version,"accent":{"light":"#8102aa"}});
            zip.write_all(manifest.to_string().as_bytes()).unwrap();
            zip.finish().unwrap();
        };
        let args = json!({"path":path});
        pack("rose", "1");
        assert!(d.call("theme_file", &args).await.is_err());
        assert_eq!(d.core.settings().unwrap().accent, "Old");
        pack("pearl", "1");
        assert!(install(&folder, &path, Some(("pearl", "2"))).is_err());
        assert!(!folder.join("pearl.nekotheme").exists());
        for version in ["1", "2"] {
            pack("pearl", version);
            assert_eq!(
                d.call("theme_file", &args).await.unwrap()["accent"],
                "pearl"
            );
            assert_eq!(d.core.settings().unwrap().accent, "pearl");
            assert_eq!(
                fs::read(&path).unwrap(),
                fs::read(folder.join("pearl.nekotheme")).unwrap()
            );
            assert!(
                d.themes()
                    .iter()
                    .any(|v| v["id"] == "pearl" && v["version"] == version)
            );
        }
        assert!(
            d.call("remove_custom_theme", &json!({"id":"../test"}))
                .await
                .is_err()
        );
        assert!(path.exists());
        d.call("remove_custom_theme", &json!({"id":"OLD"}))
            .await
            .unwrap();
        assert!(!old.exists());
        assert_eq!(d.core.settings().unwrap().accent, "pearl");
        d.call("remove_custom_theme", &json!({"id":"pearl"}))
            .await
            .unwrap();
        assert_eq!(d.core.settings().unwrap().accent, "");
        let doc: Value =
            serde_json::from_slice(&fs::read(&d.core.paths().settings).unwrap()).unwrap();
        assert_eq!(doc["unknown"], 27);
        assert_eq!(d.themes().len(), 9);
    }
}
