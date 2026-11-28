//! Instance management: rename, copy, delete and change group.
//!
//! Everything here edits PrismLauncher's own files (`instance.cfg`,
//! `instgroups.json`) in place, so the changes show up in the Prism GUI too.

use crate::data::Instance;
use crate::error::{PrismError, Result};
use serde_json::{Map, Value, json};
use std::fs;
use std::path::{Path, PathBuf};

/// Encode a value the way PrismLauncher's QSettings INI writer does: backslashes
/// and control characters are escaped, and values containing `;` `,` `=` `"` or
/// leading/trailing whitespace are wrapped in double quotes.
pub fn encode_ini_value(value: &str) -> String {
    let needs_quotes = value.chars().any(|c| matches!(c, ';' | ',' | '=' | '"'))
        || value.starts_with(char::is_whitespace)
        || value.ends_with(char::is_whitespace);
    let mut out = String::with_capacity(value.len() + 2);
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '"' => out.push_str("\\\""),
            c => out.push(c),
        }
    }
    if needs_quotes {
        format!("\"{out}\"")
    } else {
        out
    }
}

/// Inverse of [`encode_ini_value`]: strip surrounding quotes and resolve escapes.
pub fn decode_ini_value(raw: &str) -> String {
    let t = raw.trim();
    let inner = if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        &t[1..t.len() - 1]
    } else {
        t
    };
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

/// Set `key=value` pairs in `[section]` of an ini document, line by line.
/// Values are written in Prism's INI encoding.
///
/// Unlike a parse/serialize round trip this keeps key casing, ordering and
/// every unrelated line untouched (PrismLauncher keys are case-sensitive).
pub fn set_cfg_values(content: &str, section: &str, pairs: &[(&str, &str)]) -> String {
    let header = format!("[{}]", section);
    let mut lines: Vec<String> = content.lines().map(str::to_string).collect();
    let mut pending: Vec<(&str, &str)> = pairs.to_vec();

    let mut in_section = false;
    let mut section_end = None; // index just after the last line of the section
    for (i, line) in lines.iter_mut().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if in_section {
                break;
            }
            in_section = trimmed == header;
            if in_section {
                section_end = Some(i + 1);
            }
            continue;
        }
        if !in_section {
            continue;
        }
        if !trimmed.is_empty() {
            section_end = Some(i + 1);
        }
        if let Some((key, _)) = trimmed.split_once('=')
            && let Some(pos) = pending.iter().position(|(k, _)| *k == key.trim())
        {
            let (k, v) = pending.remove(pos);
            *line = format!("{}={}", k, encode_ini_value(v));
        }
    }

    if !pending.is_empty() {
        let new_lines: Vec<String> = pending
            .iter()
            .map(|(k, v)| format!("{}={}", k, encode_ini_value(v)))
            .collect();
        match section_end {
            Some(at) => {
                for (offset, l) in new_lines.into_iter().enumerate() {
                    lines.insert(at + offset, l);
                }
            }
            None => {
                if lines.last().is_some_and(|l| !l.is_empty()) {
                    lines.push(String::new());
                }
                lines.push(header);
                lines.extend(new_lines);
            }
        }
    }

    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// Remove `keys` from `[section]` (Prism resets a setting to its default by dropping the key).
pub fn remove_cfg_keys(content: &str, section: &str, keys: &[&str]) -> String {
    let header = format!("[{}]", section);
    let mut in_section = false;
    let mut out: Vec<&str> = Vec::new();
    for line in content.lines() {
        let t = line.trim();
        if t.starts_with('[') && t.ends_with(']') {
            in_section = t == header;
        } else if in_section
            && let Some((k, _)) = t.split_once('=')
            && keys.contains(&k.trim())
        {
            continue;
        }
        out.push(line);
    }
    let mut s = out.join("\n");
    s.push('\n');
    s
}

/// Read a file, treating "not found" as empty but surfacing every other error so
/// a transient read failure can never lead to overwriting the file with less.
fn read_or_empty(path: &Path) -> Result<String> {
    match fs::read_to_string(path) {
        Ok(s) => Ok(s),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e.into()),
    }
}

/// Atomically write a file (temp file in the same directory, then rename).
fn write_atomic(path: &Path, content: &str) -> Result<()> {
    let tmp = path.with_extension("tmp-prism-tui");
    fs::write(&tmp, content)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

/// Update `[General]` values in an instance's `instance.cfg`.
pub fn update_instance_cfg(instance_dir: &Path, pairs: &[(&str, &str)]) -> Result<()> {
    update_instance_cfg_with(instance_dir, pairs, &[])
}

/// Set some `[General]` values and remove others in a single atomic write.
pub fn update_instance_cfg_with(
    instance_dir: &Path,
    set: &[(&str, &str)],
    remove: &[&str],
) -> Result<()> {
    let path = instance_dir.join("instance.cfg");
    let content = read_or_empty(&path)?;
    let content = remove_cfg_keys(&content, "General", remove);
    write_atomic(&path, &set_cfg_values(&content, "General", set))
}

/// Change the display name (the instance folder/id is left alone, like Prism).
pub fn rename_instance(instance: &Instance, new_name: &str) -> Result<()> {
    update_instance_cfg(&instance.path, &[("name", new_name)])
}

/// Turn a display name into a safe folder name.
pub fn sanitize_folder_name(name: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let cleaned = cleaned.trim_matches(|c| c == '.' || c == ' ').to_string();
    if cleaned.is_empty() {
        "instance".to_string()
    } else {
        cleaned
    }
}

fn unique_folder(instances_dir: &Path, base: &str) -> String {
    if !instances_dir.join(base).exists() {
        return base.to_string();
    }
    (2..)
        .map(|n| format!("{} ({})", base, n))
        .find(|candidate| !instances_dir.join(candidate).exists())
        .expect("unbounded range")
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        let file_type = entry.file_type()?;
        if file_type.is_symlink() {
            #[cfg(unix)]
            std::os::unix::fs::symlink(fs::read_link(&from)?, &to)?;
            #[cfg(not(unix))]
            fs::copy(&from, &to)?;
        } else if file_type.is_dir() {
            copy_dir_recursive(&from, &to)?;
        } else {
            fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

/// Copy an instance under a new name. Returns the new instance id (folder name).
/// Playtime and last-launch are reset and the copy joins the same group.
pub fn copy_instance(instances_dir: &Path, instance: &Instance, new_name: &str) -> Result<String> {
    let new_id = unique_folder(instances_dir, &sanitize_folder_name(new_name));
    let dst = instances_dir.join(&new_id);

    // Any failure while finishing the copy removes it again, so a retry doesn't
    // leave "Name (2)", "Name (3)" ... half-made folders behind.
    let finish = || -> Result<()> {
        copy_dir_recursive(&instance.path, &dst)?;
        update_instance_cfg(
            &dst,
            &[
                ("name", new_name),
                ("totalTimePlayed", "0"),
                ("lastLaunchTime", "0"),
            ],
        )?;
        if let Some(group) = &instance.group {
            set_instance_group(instances_dir, &new_id, Some(group))?;
        }
        Ok(())
    };
    if let Err(e) = finish() {
        let _ = fs::remove_dir_all(&dst);
        let _ = set_instance_group(instances_dir, &new_id, None);
        return Err(e);
    }
    Ok(new_id)
}

/// Permanently delete an instance folder and its group entry.
pub fn delete_instance(instances_dir: &Path, instance: &Instance) -> Result<()> {
    let path = &instance.path;
    let is_direct_child = path.parent() == Some(instances_dir);
    let is_symlink = fs::symlink_metadata(path)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(true);
    if !is_direct_child || is_symlink || !path.join("instance.cfg").is_file() {
        return Err(PrismError::Other(format!(
            "Refusing to delete {}: not a regular instance folder",
            path.display()
        )));
    }
    set_instance_group(instances_dir, &instance.id, None)?;
    fs::remove_dir_all(path)?;
    Ok(())
}

fn groups_path(instances_dir: &Path) -> PathBuf {
    instances_dir.join("instgroups.json")
}

/// Move an instance into `group` (or out of all groups with `None`).
/// Other fields of `instgroups.json` (e.g. each group's collapsed state) are preserved.
pub fn set_instance_group(instances_dir: &Path, id: &str, group: Option<&str>) -> Result<()> {
    let path = groups_path(instances_dir);
    let existing = read_or_empty(&path)?;
    let mut root: Value = if existing.trim().is_empty() {
        json!({ "formatVersion": "1", "groups": {} })
    } else {
        serde_json::from_str(&existing)?
    };

    let groups = root
        .as_object_mut()
        .ok_or_else(|| PrismError::Other("instgroups.json is not an object".into()))?
        .entry("groups")
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or_else(|| PrismError::Other("instgroups.json: invalid groups".into()))?;

    for entry in groups.values_mut() {
        if let Some(list) = entry.get_mut("instances").and_then(Value::as_array_mut) {
            list.retain(|v| v.as_str() != Some(id));
        }
    }
    if let Some(name) = group {
        let entry = groups
            .entry(name.to_string())
            .or_insert_with(|| json!({ "hidden": false, "instances": [] }));
        if let Some(list) = entry.get_mut("instances").and_then(Value::as_array_mut) {
            list.push(Value::String(id.to_string()));
        }
    }
    groups.retain(|_, entry| {
        entry
            .get("instances")
            .and_then(Value::as_array)
            .is_none_or(|l| !l.is_empty())
    });

    write_atomic(&path, &serde_json::to_string_pretty(&root)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn scratch_dir() -> PathBuf {
        static N: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "prism-tui-test-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn make_instance(dir: &Path, id: &str) -> Instance {
        let path = dir.join(id);
        fs::create_dir_all(path.join(".minecraft")).unwrap();
        fs::write(path.join(".minecraft/options.txt"), "x").unwrap();
        fs::write(
            path.join("instance.cfg"),
            "[General]\nConfigVersion=1.2\nJavaPath=/usr/bin/java\nname=Old\ntotalTimePlayed=99\n\n[Other]\nname=keep\n",
        )
        .unwrap();
        Instance::load(path, &Default::default()).unwrap()
    }

    #[test]
    fn cfg_edit_preserves_case_and_other_sections() {
        let src = "[General]\nJavaPath=/j\nname=Old\n\n[Other]\nname=keep\n";
        let out = set_cfg_values(src, "General", &[("name", "New"), ("Extra", "1")]);
        assert_eq!(
            out,
            "[General]\nJavaPath=/j\nname=New\nExtra=1\n\n[Other]\nname=keep\n"
        );
    }

    #[test]
    fn cfg_edit_creates_missing_section() {
        let out = set_cfg_values("[A]\nx=1\n", "General", &[("name", "N")]);
        assert_eq!(out, "[A]\nx=1\n\n[General]\nname=N\n");
    }

    #[test]
    fn ini_values_round_trip_through_prism_encoding() {
        for v in [
            r"C:\Java\bin\javaw.exe",
            r#"-Dname="quoted value" -Xmx2G"#,
            "a, b; c=d",
            " padded ",
            "line1\nline2\ttab",
            "plain",
            "",
        ] {
            assert_eq!(decode_ini_value(&encode_ini_value(v)), v, "{v:?}");
        }
        assert_eq!(encode_ini_value(r"C:\Java"), r"C:\\Java");
        assert_eq!(encode_ini_value("a,b"), "\"a,b\"");
        assert_eq!(encode_ini_value("plain"), "plain");
    }

    #[test]
    fn remove_keys_drops_only_that_section_key() {
        let src = "[General]\nA=1\nB=2\n[Other]\nA=keep\n";
        assert_eq!(
            remove_cfg_keys(src, "General", &["A"]),
            "[General]\nB=2\n[Other]\nA=keep\n"
        );
    }

    #[test]
    fn unreadable_cfg_is_not_overwritten() {
        let dir = scratch_dir();
        // a directory where instance.cfg should be: reading fails with a non-NotFound error
        fs::create_dir_all(dir.join("Bad/instance.cfg")).unwrap();
        assert!(update_instance_cfg(&dir.join("Bad"), &[("name", "x")]).is_err());
        assert!(dir.join("Bad/instance.cfg").is_dir());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn failed_copy_leaves_no_folder() {
        let dir = scratch_dir();
        let inst = make_instance(&dir, "Old");
        // corrupt instgroups.json so the group step fails after the copy
        fs::write(groups_path(&dir), "not json").unwrap();
        let mut inst = inst;
        inst.group = Some("G".into());
        assert!(copy_instance(&dir, &inst, "Copy").is_err());
        assert!(!dir.join("Copy").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn sanitizes_folder_names() {
        assert_eq!(sanitize_folder_name(" a/b:c. "), "a_b_c");
        assert_eq!(sanitize_folder_name("..."), "instance");
    }

    #[test]
    fn rename_keeps_other_keys() {
        let dir = scratch_dir();
        let inst = make_instance(&dir, "Old");
        rename_instance(&inst, "Fresh").unwrap();
        let cfg = fs::read_to_string(dir.join("Old/instance.cfg")).unwrap();
        assert!(cfg.contains("name=Fresh") && cfg.contains("JavaPath=/usr/bin/java"));
        assert!(cfg.contains("[Other]\nname=keep"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn copy_resets_playtime_and_joins_group() {
        let dir = scratch_dir();
        let mut inst = make_instance(&dir, "Old");
        set_instance_group(&dir, "Old", Some("Modded")).unwrap();
        inst.group = Some("Modded".into());

        let id = copy_instance(&dir, &inst, "Old").unwrap();
        assert_eq!(id, "Old (2)");
        let cfg = fs::read_to_string(dir.join(&id).join("instance.cfg")).unwrap();
        assert!(cfg.contains("totalTimePlayed=0") && cfg.contains("name=Old"));
        assert!(dir.join(&id).join(".minecraft/options.txt").exists());
        let groups = fs::read_to_string(dir.join("instgroups.json")).unwrap();
        assert!(groups.contains("Old (2)"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn delete_removes_folder_and_group_entry() {
        let dir = scratch_dir();
        let inst = make_instance(&dir, "Old");
        set_instance_group(&dir, "Old", Some("G")).unwrap();
        delete_instance(&dir, &inst).unwrap();
        assert!(!dir.join("Old").exists());
        let groups = fs::read_to_string(dir.join("instgroups.json")).unwrap();
        assert!(!groups.contains("Old") && !groups.contains("\"G\""));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn delete_refuses_foreign_paths() {
        let dir = scratch_dir();
        let other = scratch_dir();
        let inst = make_instance(&other, "Old");
        assert!(delete_instance(&dir, &inst).is_err());
        assert!(other.join("Old").exists());
        fs::remove_dir_all(dir).unwrap();
        fs::remove_dir_all(other).unwrap();
    }

    #[test]
    fn group_change_preserves_hidden_flag() {
        let dir = scratch_dir();
        fs::write(
            groups_path(&dir),
            r#"{"formatVersion":"1","groups":{"A":{"hidden":true,"instances":["x","y"]}}}"#,
        )
        .unwrap();
        set_instance_group(&dir, "z", Some("A")).unwrap();
        let v: Value =
            serde_json::from_str(&fs::read_to_string(groups_path(&dir)).unwrap()).unwrap();
        assert_eq!(v["groups"]["A"]["hidden"], true);
        assert_eq!(v["groups"]["A"]["instances"], json!(["x", "y", "z"]));
        fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(test)]
mod server_join_tests {
    use super::*;

    #[test]
    fn set_server_join_keeps_key_case() {
        let dir = std::env::temp_dir().join(format!("prism-tui-sj-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("Inst")).unwrap();
        fs::write(
            dir.join("Inst/instance.cfg"),
            "[General]\nJavaPath=/usr/bin/java\nname=Inst\n",
        )
        .unwrap();
        let mut inst = Instance::load(dir.join("Inst"), &Default::default()).unwrap();
        inst.set_server_join(true, Some("mc.example.com".into()))
            .unwrap();

        let cfg = fs::read_to_string(dir.join("Inst/instance.cfg")).unwrap();
        assert!(cfg.contains("JavaPath=/usr/bin/java"));
        assert!(cfg.contains("JoinServerOnLaunch=true"));
        assert!(cfg.contains("JoinServerOnLaunchAddress=mc.example.com"));
        fs::remove_dir_all(dir).unwrap();
    }
}

/// Read all `key=value` pairs of `[section]` (keys keep their case).
pub fn read_cfg_values(content: &str, section: &str) -> std::collections::HashMap<String, String> {
    let header = format!("[{}]", section);
    let mut in_section = false;
    let mut out = std::collections::HashMap::new();
    for line in content.lines() {
        let t = line.trim();
        if t.starts_with('[') && t.ends_with(']') {
            in_section = t == header;
        } else if in_section && let Some((k, v)) = t.split_once('=') {
            out.insert(k.trim().to_string(), decode_ini_value(v));
        }
    }
    out
}

#[cfg(test)]
mod read_tests {
    use super::*;

    #[test]
    fn reads_decode_prism_escapes() {
        let m = read_cfg_values(
            "[General]\nJavaPath=C:\\\\Java\\\\javaw.exe\nX=\"a,b\"\n",
            "General",
        );
        assert_eq!(m["JavaPath"], r"C:\Java\javaw.exe");
        assert_eq!(m["X"], "a,b");
    }

    #[test]
    fn reads_only_requested_section_with_case() {
        let m = read_cfg_values(
            "[General]\nJavaPath=/j\nJvmArgs=-Xss1M -Dx=y\n[B]\nz=1\n",
            "General",
        );
        assert_eq!(m.get("JavaPath").map(String::as_str), Some("/j"));
        assert_eq!(m.get("JvmArgs").map(String::as_str), Some("-Xss1M -Dx=y"));
        assert!(!m.contains_key("z"));
    }
}
