//! Narrow, audited compatibility fixes to a staged EET installer, never its archive/cache.

use std::io::Read;
use std::path::Path;

use serde::Serialize;

use crate::digest::sha256_bytes;
use crate::held_folder::{EntryError, EntryErrorKind, HeldFolder};
use crate::manifest::GameRoot;

pub(crate) struct EetCompatibilityInput<'a> {
    pub mod_id: &'a str,
    pub artifact_id: &'a str,
    /// SHA-256 of the archive the staged EET files came from.
    pub artifact_sha256: &'a str,
    pub target: GameRoot,
    pub tp2: &'a str,
    pub components: &'a [u32],
    pub target_root: &'a Path,
}

/// Written into each affected invocation's evidence directory, including old frozen retries.
#[derive(Debug, Serialize)]
pub(crate) struct EetCompatibilityEvidence {
    fix_id: &'static str,
    artifact_id: String,
    archive_sha256: String,
    relative_path: &'static str,
    observed_before_sha256: String,
    observed_after_sha256: String,
    changed: bool,
}

// Both installers include this library, as do unrelated EET-aware mods. Only change the
// two installers. Use a short game-relative path so neither WeiDU nor the EET_end shell
// commands have to expand, encode or quote the player's actual Documents path.
const PROFILE_OVERRIDE: &str = r#"
// CEBG: keep EET setup files inside this staged game.
ACTION_IF ~%MOD_FOLDER%~ STR_EQ ~EET~ BEGIN
  DEFINE_ACTION_FUNCTION GET_USER_DIRECTORY
    RET user_directory
  BEGIN
    OUTER_SPRINT user_directory ~EET\cebg-profile~
  END
END ELSE ACTION_IF ~%MOD_FOLDER%~ STR_EQ ~EET_end~ BEGIN
  OUTER_SPRINT USER_DIRECTORY ~EET\cebg-profile~
END
"#;

/// EET core normally locates stock BG2 in Documents and derives the shared EET profile
/// from that name. EET_end uses WeiDU's USER_DIRECTORY instead. Both must see the same
/// private scratch profile. CEBG seeds the final player profile separately from WeiDU.log.
pub(crate) fn prepare(
    input: EetCompatibilityInput<'_>,
) -> Result<Option<EetCompatibilityEvidence>, String> {
    let tp2 = input.tp2.replace('\\', "/");
    let installer = match input.mod_id {
        "eet" => "EET/EET.tp2",
        "eet-end" => "EET_end/EET_end.tp2",
        _ => return Ok(None),
    };
    if !cfg!(windows)
        || input.target != GameRoot::Bg2
        || !input.components.contains(&0)
        || !tp2.eq_ignore_ascii_case(installer)
    {
        return Ok(None);
    }
    let (before, after) = patch_file(input.target_root)?;
    Ok(Some(EetCompatibilityEvidence {
        fix_id: "eet-windows-staged-profile-v2",
        artifact_id: input.artifact_id.to_owned(),
        archive_sha256: input.artifact_sha256.to_ascii_lowercase(),
        relative_path: "EET/lib/macros.tph",
        changed: before != after,
        observed_before_sha256: before,
        observed_after_sha256: after,
    }))
}

fn corrected_bytes(input: &[u8]) -> Vec<u8> {
    let mut bytes = input.to_vec();
    // Idempotence for our own footer, including retries of older frozen campaigns.
    // Keep all upstream bytes intact, even mixed endings and legacy encodings.
    if !input.ends_with(PROFILE_OVERRIDE.as_bytes()) {
        bytes.extend_from_slice(PROFILE_OVERRIDE.as_bytes());
    }
    bytes
}

fn patch_file(target_root: &Path) -> Result<(String, String), String> {
    let eet = HeldFolder::open(target_root, ["EET"]).map_err(path_error)?;
    patch_in_folder(&eet)
}

fn prepare_profile(eet: &HeldFolder) -> Result<(), String> {
    let profile = eet
        .open_or_create_below(["cebg-profile"])
        .map_err(path_error)?;
    let saves = profile.open_or_create_below(["save"]).map_err(path_error)?;
    // WeiDU may overwrite these on retry. Never point it at a link outside staging.
    for (folder, name) in [
        (&profile, "Baldur.lua"),
        (&saves, "saves.tra"),
        (&saves, "saves.txt"),
    ] {
        match folder.open_file(name) {
            Ok((file, _)) => {
                if crate::held_folder::link_count(&file).map_err(|e| e.to_string())? != 1 {
                    return Err(format!(
                        "EET setup file has multiple links: {}",
                        folder.path().join(name).display()
                    ));
                }
            }
            Err(error) if matches!(error.kind, EntryErrorKind::Missing) => (),
            Err(error) => return Err(path_error(error)),
        }
    }
    Ok(())
}

/// Rewrite only the staged copy through its held parent, even if an ancestor is redirected.
fn patch_in_folder(eet: &HeldFolder) -> Result<(String, String), String> {
    let folder = eet.open_below(["lib"]).map_err(path_error)?;
    let path = folder.path().join(MACROS);
    // The file is closed again before it is replaced: Windows does not replace a file that is
    // open without delete sharing.
    let before = {
        let (file, _) = folder.open_file(MACROS).map_err(path_error)?;
        let mut bytes = Vec::new();
        (&file)
            .read_to_end(&mut bytes)
            .map_err(|error| format!("Read EET compatibility path {}: {error}", path.display()))?;
        bytes
    };
    prepare_profile(eet)?;
    let after = corrected_bytes(&before);
    if before != after {
        folder.replace_file(MACROS, &after).map_err(|error| {
            format!("Replace EET compatibility path {}: {error}", path.display())
        })?;
    }
    Ok((sha256_bytes(&before), sha256_bytes(&after)))
}

const MACROS: &str = "macros.tph";

fn path_error(error: EntryError) -> String {
    let path = error.path.display();
    match error.kind {
        EntryErrorKind::Missing => format!("EET compatibility path is missing: {path}"),
        EntryErrorKind::NotDirect => {
            format!("EET compatibility path is not a direct file/directory: {path}")
        }
        EntryErrorKind::Io(error) => format!("Inspect EET compatibility path {path}: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::held_folder::tests::entries;
    #[cfg(windows)]
    use crate::held_folder::tests::junction;

    use std::fs;

    const ARTIFACT_ID: &str = "eet-official-74e91d72bca5d073fa11c1d088b90d7ff0c7105d";
    const ARCHIVE_SHA256: &str = "9834a53322b7fe9d8923bfde36c0e6bc8bef54d730d32ac29286b80d6f08287e";
    // Full upstream EET/lib/macros.tph, LF bytes, at the exact artifact commit above.
    #[cfg(windows)]
    const ORIGINAL_SHA256: &str =
        "f7c6fc721f05d7bb38149f8f935153f80f6f4b0040df5ea637a5d7b955287168";

    // Upstream match text: EET/lib/macros.tph at 74e91d72bca5d073fa11c1d088b90d7ff0c7105d.
    // GET_USER_DIRECTORY was contributed by Argent77 in upstream commit 38db44c2 (2024).
    // See THIRD_PARTY_NOTICES.md and docs/audits/2026-09-07-eet-attribution.md for provenance
    // and the upstream GPLv3 statement. CEBG's MIT license does not relicense this excerpt.
    // CORRECTED_BATCH records CEBG's 2026-09-07 correction to the Windows path handling.
    const ORIGINAL_BATCH: &str = r#"@echo off
for /f "tokens=3,*" %%a in ('reg query "HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders" /v Personal') do set DOC_DIR=%%a
for /f "delims=" %%a in ('echo %DOC_DIR%') do echo %%a>"${temp_directory}\documents_path.txt""#;

    const CORRECTED_BATCH: &str = r#"@echo off
setlocal DisableDelayedExpansion
for /f "tokens=2,*" %%a in ('reg query "HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders" /v Personal') do set "DOC_DIR=%%b"
for /f "delims=" %%a in ('echo "%DOC_DIR%"') do >"${temp_directory}\documents_path.txt" echo %%~a
endlocal"#;

    fn fixture() -> (String, String) {
        let original = format!("unrelated prefix\n{ORIGINAL_BATCH}\nunrelated suffix\n");
        let corrected = format!("{original}{PROFILE_OVERRIDE}");
        (original, corrected)
    }

    /// The fixture's original and corrected hashes.
    #[cfg(windows)]
    fn fixture_hashes() -> (String, String) {
        let (original, corrected) = fixture();
        (
            sha256_bytes(original.as_bytes()),
            sha256_bytes(corrected.as_bytes()),
        )
    }

    /// A staged `game` folder below `parent` whose macros.tph is the fixture's original.
    fn staged_game(parent: &Path) -> std::path::PathBuf {
        let game = parent.join("game");
        std::fs::create_dir_all(game.join("EET").join("lib")).unwrap();
        std::fs::write(game.join("EET").join("lib").join(MACROS), fixture().0).unwrap();
        game
    }

    fn macros_text(game: &Path) -> String {
        std::fs::read_to_string(game.join("EET").join("lib").join(MACROS)).unwrap()
    }

    #[test]
    fn eet_compat_is_idempotent_on_original_v1_and_hand_edited_sources() {
        let original = fixture().0;
        let previous = original.replace(ORIGINAL_BATCH, CORRECTED_BATCH);
        for input in [
            original.as_bytes(),
            previous.as_bytes(),
            b"// hand edit with no final newline",
            b"// mixed\r\n// legacy \xff\n",
            b"",
        ] {
            let first = corrected_bytes(input);
            assert_eq!(first, [input, PROFILE_OVERRIDE.as_bytes()].concat());
            assert_eq!(corrected_bytes(&first), first);
        }
    }

    #[test]
    fn eet_compat_preserves_crlf_in_the_source() {
        let original = fixture().0.replace('\n', "\r\n");
        assert_eq!(
            corrected_bytes(original.as_bytes()),
            format!("{original}{PROFILE_OVERRIDE}").as_bytes()
        );
    }

    #[test]
    fn eet_compat_fresh_then_retry_keeps_source_cache_unchanged() {
        let (original, corrected) = fixture();
        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join("staged");
        std::fs::create_dir_all(target.join("EET/lib")).unwrap();
        let cache = temp.path().join("verified-cache-macros.tph");
        std::fs::write(&cache, &original).unwrap();
        std::fs::copy(&cache, target.join("EET/lib/macros.tph")).unwrap();
        let old = sha256_bytes(original.as_bytes());
        let new = sha256_bytes(corrected.as_bytes());
        assert_eq!(patch_file(&target).unwrap(), (old.clone(), new.clone()));
        assert_eq!(patch_file(&target).unwrap(), (new.clone(), new));
        assert_eq!(std::fs::read_to_string(cache).unwrap(), original);
        // Replaced in place: the corrected file alone, with no temporary file left behind.
        assert_eq!(macros_text(&target), corrected);
        assert_eq!(entries(&target.join("EET/lib")), [MACROS]);
    }

    #[test]
    fn eet_compat_publishes_a_regular_file_and_leaves_no_temporary_behind() {
        let (original, corrected) = fixture();
        let temp = tempfile::tempdir().unwrap();
        let lib = temp.path().join("EET/lib");
        std::fs::create_dir_all(&lib).unwrap();
        std::fs::write(lib.join("macros.tph"), &original).unwrap();

        patch_file(temp.path()).unwrap();

        assert_eq!(
            std::fs::read_to_string(lib.join("macros.tph")).unwrap(),
            corrected
        );
        let names = std::fs::read_dir(&lib)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect::<Vec<_>>();
        assert_eq!(names, ["macros.tph"]);
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_TEMPORARY;

            let attributes = std::fs::metadata(lib.join("macros.tph"))
                .unwrap()
                .file_attributes();
            assert_eq!(attributes & FILE_ATTRIBUTE_TEMPORARY, 0);
        }
    }

    #[test]
    fn eet_compat_other_mods_components_and_targets_do_not_touch_files() {
        let temp = tempfile::tempdir().unwrap();
        for (mod_id, target, tp2, components) in [
            ("other", GameRoot::Bg2, "EET/EET.tp2", &[0][..]),
            ("eet", GameRoot::Bg1, "EET/EET.tp2", &[0][..]),
            ("eet", GameRoot::Bg2, "other.tp2", &[0][..]),
            ("eet", GameRoot::Bg2, "EET/EET.tp2", &[100][..]),
            ("eet-end", GameRoot::Bg2, "EET/EET.tp2", &[0][..]),
            ("eet-end", GameRoot::Bg2, "EET_end/EET_end.tp2", &[1][..]),
        ] {
            assert!(prepare(EetCompatibilityInput {
                mod_id,
                artifact_id: ARTIFACT_ID,
                artifact_sha256: ARCHIVE_SHA256,
                target,
                tp2,
                components,
                target_root: temp.path()
            })
            .unwrap()
            .is_none());
        }
        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 0);
    }

    #[cfg(windows)]
    #[test]
    fn eet_compat_core_and_end_share_one_profile_across_versions_and_retries() {
        for (id, hash, bytes) in [
            (ARTIFACT_ID, ARCHIVE_SHA256, fixture().0),
            (
                ARTIFACT_ID,
                "changed-download",
                format!("// changed\r\n{ORIGINAL_BATCH}\n"),
            ),
            (
                "new-eet",
                "new-hash",
                "// different upstream helper".to_owned(),
            ),
        ] {
            let temp = tempfile::tempdir().unwrap();
            let game = staged_game(temp.path());
            fs::write(game.join("EET/lib/macros.tph"), &bytes).unwrap();
            for (mod_id, tp2, changed) in [
                ("eet", r"eet\eet.tp2", true),
                ("eet", "EET/EET.tp2", false),
                ("eet-end", "EET_end/EET_end.tp2", false),
            ] {
                let e = prepare(EetCompatibilityInput {
                    mod_id,
                    artifact_id: id,
                    artifact_sha256: hash,
                    target: GameRoot::Bg2,
                    tp2,
                    components: &[0],
                    target_root: &game,
                })
                .unwrap()
                .unwrap();
                assert_eq!(e.changed, changed);
                assert_eq!(e.artifact_id, id);
                assert_eq!(e.archive_sha256, hash);
                assert_eq!(macros_text(&game), format!("{bytes}{PROFILE_OVERRIDE}"));
                assert!(game.join("EET/cebg-profile/save").is_dir());
                fs::write(game.join("EET/cebg-profile/Baldur.lua"), "state").unwrap();
            }
        }
    }

    #[test]
    fn eet_compat_refuses_hardlinked_profile_outputs_on_retry() {
        for name in ["Baldur.lua", "save/saves.txt", "save/saves.tra"] {
            let temp = tempfile::tempdir().unwrap();
            let game = staged_game(temp.path());
            let outside = temp.path().join("outside");
            fs::write(&outside, "untouched").unwrap();
            fs::create_dir_all(game.join("EET/cebg-profile/save")).unwrap();
            fs::hard_link(&outside, game.join("EET/cebg-profile").join(name)).unwrap();
            assert!(patch_file(&game).unwrap_err().contains("multiple links"));
            assert_eq!(fs::read_to_string(outside).unwrap(), "untouched");
            assert_eq!(macros_text(&game), fixture().0);
        }
    }

    #[cfg(windows)]
    #[test]
    fn eet_compat_never_follows_profile_junctions() {
        for name in [
            "cebg-profile",
            "cebg-profile/save",
            "cebg-profile/Baldur.lua",
            "cebg-profile/save/saves.txt",
            "cebg-profile/save/saves.tra",
        ] {
            let temp = tempfile::tempdir().unwrap();
            let game = staged_game(temp.path());
            let outside = temp.path().join("outside");
            fs::create_dir(&outside).unwrap();
            let p = game.join("EET").join(name.replace('/', "\\"));
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            junction(&p, &outside);
            assert!(patch_file(&game).unwrap_err().contains("not a direct"));
            assert!(entries(&outside).is_empty());
            assert_eq!(macros_text(&game), fixture().0);
        }
    }

    #[test]
    fn eet_compat_requires_the_staged_folders_and_creates_none() {
        let temp = tempfile::tempdir().unwrap();
        let error = patch_file(temp.path()).unwrap_err();
        assert!(error.contains("is missing"), "{error}");
        std::fs::create_dir_all(temp.path().join("EET/lib")).unwrap();
        let error = patch_file(temp.path()).unwrap_err();
        assert!(error.contains("is missing"), "{error}");
        std::fs::create_dir(temp.path().join("EET/lib").join(MACROS)).unwrap();
        let error = patch_file(temp.path()).unwrap_err();
        assert!(error.contains("not a direct file/directory"), "{error}");

        assert_eq!(entries(&temp.path().join("EET")), ["lib"]);
        assert_eq!(entries(&temp.path().join("EET/lib")), [MACROS]);
        assert_eq!(
            entries(&temp.path().join("EET/lib").join(MACROS)),
            Vec::<String>::new()
        );
    }

    /// The target root, EET, lib and macros.tph itself are junctions in turn. None of them is
    /// followed, and the file they point to is never touched.
    #[cfg(windows)]
    #[test]
    fn eet_compat_never_writes_through_a_junction_at_any_level() {
        let temp = tempfile::tempdir().unwrap();
        let outside = staged_game(&temp.path().join("outside"));
        let outside_lib = outside.join("EET").join("lib");

        let linked_root = temp.path().join("linked-root");
        junction(&linked_root, &outside);
        let linked_eet = temp.path().join("linked-eet");
        std::fs::create_dir(&linked_eet).unwrap();
        junction(&linked_eet.join("EET"), &outside.join("EET"));
        let linked_lib = temp.path().join("linked-lib");
        std::fs::create_dir_all(linked_lib.join("EET")).unwrap();
        junction(&linked_lib.join("EET").join("lib"), &outside_lib);
        let linked_file = temp.path().join("linked-file");
        std::fs::create_dir_all(linked_file.join("EET").join("lib")).unwrap();
        junction(
            &linked_file.join("EET").join("lib").join(MACROS),
            &outside_lib,
        );

        for (target, refused) in [
            (&linked_root, linked_root.clone()),
            (&linked_eet, linked_eet.join("EET")),
            (&linked_lib, linked_lib.join("EET").join("lib")),
            (
                &linked_file,
                linked_file.join("EET").join("lib").join(MACROS),
            ),
        ] {
            let error = patch_file(target).unwrap_err();
            assert!(
                error.contains(&format!(
                    "not a direct file/directory: {}",
                    refused.display()
                )),
                "{error}"
            );
        }
        assert_eq!(macros_text(&outside), fixture().0);
        assert_eq!(entries(&outside_lib), [MACROS]);
    }

    /// Nothing above the target root is inspected. A link there, such as a cloud-files folder or
    /// a volume mounted in a folder, is no reason to refuse, and the real file is corrected.
    #[cfg(windows)]
    #[test]
    fn eet_compat_patches_below_a_link_above_the_target_root() {
        let temp = tempfile::tempdir().unwrap();
        let (old, new) = fixture_hashes();
        let real = temp.path().join("real");
        let game = staged_game(&real);
        let link = temp.path().join("link");
        junction(&link, &real);

        assert_eq!(patch_file(&link.join("game")).unwrap(), (old, new));

        assert_eq!(macros_text(&game), fixture().1);
        assert_eq!(entries(&game.join("EET").join("lib")), [MACROS]);
    }

    /// Re-pointing a link above the target root after the folders were opened redirects every
    /// path through it. The file must still be read and replaced in the folder that was checked.
    #[cfg(windows)]
    #[test]
    fn eet_compat_replaces_the_held_file_after_a_link_above_is_repointed() {
        let temp = tempfile::tempdir().unwrap();
        let (old, new) = fixture_hashes();
        let checked = staged_game(&temp.path().join("checked"));
        // Reading through the redirected path would patch the wrong source.
        let other = staged_game(&temp.path().join("other"));
        std::fs::write(other.join("EET").join("lib").join(MACROS), "user changes").unwrap();
        let link = temp.path().join("link");
        junction(&link, &temp.path().join("checked"));

        let folder = HeldFolder::open(&link.join("game"), ["EET"]).unwrap();
        std::fs::remove_dir(&link).unwrap();
        junction(&link, &temp.path().join("other"));
        assert_eq!(patch_in_folder(&folder).unwrap(), (old, new));
        drop(folder);

        assert_eq!(macros_text(&checked), fixture().1);
        assert_eq!(entries(&checked.join("EET").join("lib")), [MACROS]);
        assert_eq!(macros_text(&other), "user changes");
        assert!(checked.join("EET/cebg-profile/save").is_dir());
        assert!(!other.join("EET/cebg-profile").exists());
        assert_eq!(entries(&other.join("EET").join("lib")), [MACROS]);
    }

    /// Opt-in acceptance against locally verified upstream files, with no network or game.
    #[cfg(windows)]
    #[test]
    #[ignore = "requires CEBG_EET_SOURCE and CEBG_WEIDU_EXE verified local files"]
    fn eet_compat_official_source_and_real_weidu_macro_smoke() {
        use std::process::Command;
        let source = std::env::var_os("CEBG_EET_SOURCE").expect("CEBG_EET_SOURCE");
        let weidu = std::env::var_os("CEBG_WEIDU_EXE").expect("CEBG_WEIDU_EXE");
        assert_eq!(
            sha256_bytes(&std::fs::read(&source).unwrap()),
            ORIGINAL_SHA256
        );
        assert_eq!(
            sha256_bytes(&std::fs::read(&weidu).unwrap()),
            "ad70f5897a6d0ba4b0d226f845a9b14cf345f56cc9697ca8d05cac9fe4932c1a"
        );
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(temp.path().join("EET/lib")).unwrap();
        let staged = temp.path().join("EET/lib/macros.tph");
        std::fs::copy(&source, &staged).unwrap();
        for changed in [true, false] {
            let evidence = prepare(EetCompatibilityInput {
                mod_id: "eet",
                artifact_id: ARTIFACT_ID,
                artifact_sha256: ARCHIVE_SHA256,
                target: GameRoot::Bg2,
                tp2: "EET/EET.tp2",
                components: &[0, 100],
                target_root: temp.path(),
            })
            .unwrap()
            .unwrap();
            assert_eq!(evidence.changed, changed);
            assert_eq!(
                evidence.observed_after_sha256,
                sha256_bytes(&fs::read(&staged).unwrap())
            );
        }
        assert_eq!(sha256_bytes(&fs::read(&source).unwrap()), ORIGINAL_SHA256);
        // Stand in for the registry even if the override regresses. Never use real profiles.
        let query = r#"reg query "HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders" /v Personal"#;
        let library = fs::read_to_string(&staged)
            .unwrap()
            .replace(query, "type registry.txt");
        fs::write(&staged, library).unwrap();
        fs::write(temp.path().join("registry.txt"), "unavailable").unwrap();
        for (folder, action, expected) in [
            (
                "EET",
                "LAF GET_USER_DIRECTORY RET user_directory END\nPRINT ~RESULT=%user_directory%~",
                r"EET\cebg-profile",
            ),
            (
                "EET_end",
                "PRINT ~RESULT=%USER_DIRECTORY%~",
                r"EET\cebg-profile",
            ),
            ("Other", "PRINT ~RESULT=%USER_DIRECTORY%~", "standin"),
        ] {
            let tp2 = format!("{folder}/{folder}.tp2");
            fs::create_dir_all(temp.path().join(folder)).unwrap();
            fs::write(temp.path().join(&tp2), format!(
                "BACKUP ~{folder}/backup~\nAUTHOR ~CEBG fixture~\nALWAYS\nOUTER_SPRINT USER_DIRECTORY ~standin~\nINCLUDE ~EET/lib/macros.tph~\n{action}\nEND\nBEGIN ~probe~\n"
            )).unwrap();
            let output = Command::new(&weidu)
                .current_dir(temp.path())
                .args([
                    &tp2,
                    "--nogame",
                    "--force-install-list",
                    "0",
                    "--no-exit-pause",
                    "--noautoupdate",
                    "--quick-log",
                ])
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                output.status.success() && stdout.contains(&format!("RESULT={expected}")),
                "stdout: {stdout}\nstderr: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }

    #[cfg(windows)]
    #[test]
    fn eet_compat_legacy_fixture_preserves_spaces_metacharacters_and_expanded_variables() {
        use std::process::Command;
        let temp = tempfile::tempdir().unwrap();
        let registry_line = temp.path().join("registry.txt");
        let output_path = temp.path().join("documents_path.txt");
        let batch_path = temp.path().join("probe.bat");
        let query = "reg query \"HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\User Shell Folders\" /v Personal";
        let batch = CORRECTED_BATCH
            .replace(query, &format!("type \"{}\"", registry_line.display()))
            .replace("${temp_directory}", &temp.path().display().to_string());
        std::fs::write(&batch_path, batch.replace('\n', "\r\n")).unwrap();
        for value in [
            r"C:\Users\Dan Example\Documents",
            r"C:\Users\Dan & Jane!\Documents",
            r"%CEBG_TEST_PROFILE%\Documents",
        ] {
            std::fs::write(
                &registry_line,
                format!("\r\nHKEY_TEST\r\n    Personal    REG_EXPAND_SZ    {value}\r\n"),
            )
            .unwrap();
            let output = Command::new("cmd.exe")
                .args(["/d", "/v:off", "/c"])
                .arg(&batch_path)
                .env("CEBG_TEST_PROFILE", r"C:\Users\Dan & Jane!")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(
                std::fs::read_to_string(&output_path).unwrap().trim_end(),
                value.replace("%CEBG_TEST_PROFILE%", r"C:\Users\Dan & Jane!")
            );
        }
    }
}
