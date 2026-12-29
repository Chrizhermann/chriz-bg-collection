// Portable mod choices export/import bridge over the active recipe and managed installs.

/// Result of saving a portable mod-choices JSON file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModChoicesExportResponse {
    pub path: String,
    pub selected_choice_count: usize,
    pub customized_count: usize,
}

/// Result of loading mod choices from a file or an existing managed installation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModChoicesImportResponse {
    pub evaluation: EvaluateBuildResponse,
    pub manual_breakpoints: Vec<bg_engine::manual_checkpoint::ManualBreakpoint>,
    pub source_label: String,
    pub source_recipe_version: String,
    pub customized_count: usize,
    pub notes: Vec<String>,
}

fn mod_choices_utc_timestamp(now: time::OffsetDateTime) -> String {
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        now.year(),
        u8::from(now.month()),
        now.day(),
        now.hour(),
        now.minute(),
        now.second(),
    )
}

fn sanitize_mod_choices_file_stem(raw: &str) -> String {
    let cleaned = raw
        .chars()
        .map(|ch| {
            if ch.is_control()
                || matches!(
                    ch,
                    '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'
                )
            {
                '-'
            } else {
                ch
            }
        })
        .collect::<String>();
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim_matches(|ch| ch == '.' || ch == ' ');
    let limited: String = trimmed.chars().take(80).collect();
    if limited.is_empty() {
        "Mod Choices".to_owned()
    } else {
        limited
    }
}

fn mod_choices_error(code: &str, message: impl Into<String>, recovery: &str, detail: impl Into<String>) -> CommandError {
    CommandError::new(code, message.into(), recovery, detail.into())
}

fn path_starts_with_normalized(candidate: &Path, root: &Path) -> bool {
    let norm = |path: &Path| {
        let mut s = bg_engine::reparse::display_windows_path(path)
            .to_string_lossy()
            .replace('\\', "/");
        while s.ends_with('/') && s.len() > 3 {
            s.pop();
        }
        s.to_ascii_lowercase()
    };
    let c = norm(candidate);
    let r = norm(root);
    if c == r {
        return true;
    }
    let prefix = if r.ends_with('/') { r } else { format!("{r}/") };
    c.starts_with(&prefix)
}

fn write_mod_choices_safely(
    raw_destination: PathBuf,
    json: &str,
    protected_roots: &[PathBuf],
) -> Result<PathBuf, CommandError> {
    let mut destination = if raw_destination.extension().is_none() {
        raw_destination.with_extension("json")
    } else {
        raw_destination
    };
    if !destination.is_absolute() {
        return Err(mod_choices_error(
            "mod_choices_path_invalid",
            "Choose an absolute folder and file name for the mod choices file.",
            "Select a normal folder such as Documents or Desktop and try again.",
            format!("non-absolute destination: {}", destination.display()),
        ));
    }
    let parent = destination.parent().ok_or_else(|| {
        mod_choices_error(
            "mod_choices_path_invalid",
            "Choose a folder for the mod choices file.",
            "Select a normal folder such as Documents or Desktop and try again.",
            format!("destination has no parent: {}", destination.display()),
        )
    })?;
    let canonical_parent = bg_engine::reparse::canonicalize_flexible(parent).map_err(|error| {
        mod_choices_error(
            "mod_choices_path_invalid",
            "The chosen folder could not be opened.",
            "Select an existing folder such as Documents or Desktop and try again.",
            error.to_string(),
        )
    })?;
    let file_name = destination.file_name().ok_or_else(|| {
        mod_choices_error(
            "mod_choices_path_invalid",
            "Choose a file name for the mod choices file.",
            "Enter a file name ending in .json and try again.",
            format!("destination has no file name: {}", destination.display()),
        )
    })?;
    destination = canonical_parent.join(file_name);

    if is_creator_protected_destination(&destination)
        || protected_roots
            .iter()
            .any(|root| path_starts_with_normalized(&destination, root))
    {
        return Err(mod_choices_error(
            "mod_choices_unsafe_path",
            "Save the mod choices file outside game and installation folders.",
            "Choose a folder such as Documents or Desktop so future game updates never remove your export.",
            format!("refused destination inside protected root: {}", destination.display()),
        ));
    }

    if let Ok(meta) = fs::symlink_metadata(&destination) {
        if meta.is_dir() || bg_engine::reparse::metadata_is_link(&destination, &meta) {
            return Err(mod_choices_error(
                "mod_choices_unsafe_path",
                "That destination cannot be overwritten safely.",
                "Choose a new .json file name in a normal folder and try again.",
                format!("destination is directory or link: {}", destination.display()),
            ));
        }
    }

    let tmp_name = format!(
        ".chriz-choices-{}-{}.tmp",
        std::process::id(),
        NEXT_CHOICES_TEMP_ID.fetch_add(1, Ordering::Relaxed)
    );
    let tmp_path = canonical_parent.join(tmp_name);
    let bytes = json.as_bytes();
    if let Err(error) = fs::write(&tmp_path, bytes) {
        let _ = fs::remove_file(&tmp_path);
        return Err(mod_choices_error(
            "mod_choices_write_failed",
            "The mod choices file could not be saved.",
            "Check that you have write permission in the chosen folder and try again.",
            error.to_string(),
        ));
    }
    if destination.exists() {
        let _ = fs::remove_file(&destination);
    }
    if let Err(error) = fs::rename(&tmp_path, &destination) {
        let _ = fs::remove_file(&tmp_path);
        return Err(mod_choices_error(
            "mod_choices_write_failed",
            "The mod choices file could not be saved.",
            "Close any program using that file and try again.",
            error.to_string(),
        ));
    }
    Ok(destination)
}

static NEXT_CHOICES_TEMP_ID: AtomicU64 = AtomicU64::new(0);

impl NativeBridge {
    /// Default file name shown in the Save dialog for exporting mod choices.
    pub fn default_mod_choices_file_name(&self, label: Option<&str>) -> String {
        let base = label
            .map(sanitize_mod_choices_file_stem)
            .filter(|s| !s.is_empty() && s != "Mod Choices")
            .unwrap_or_else(|| sanitize_mod_choices_file_stem(self.flavor.product_name));
        format!("{base} - Mod Choices.json")
    }

    /// Suggested default file name for exporting choices from an existing managed installation.
    pub fn default_installation_choices_file_name(&self, install_id: &str) -> String {
        let label = self
            .resolve_choices_install_label(install_id)
            .unwrap_or_else(|| self.flavor.product_name.to_owned());
        self.default_mod_choices_file_name(Some(&label))
    }

    fn resolve_choices_install_label(&self, install_id: &str) -> Option<String> {
        let cards = self.registry_cards().ok()?;
        cards
            .into_iter()
            .find(|card| card.record.install_id == install_id)
            .map(|card| card.record.display_name)
    }

    fn protected_choices_roots(&self) -> Vec<PathBuf> {
        let mut roots = Vec::new();
        if let Ok(managed) = self.registered_install_roots() {
            roots.extend(managed);
        }
        let runtime = self.runtime_lock();
        for candidate in runtime.candidates.values() {
            roots.push(candidate.root.clone());
        }
        roots
    }

    fn active_recipe_version(&self) -> String {
        bg_engine::cli::recipe_release_version(&self.recipe)
            .ok()
            .flatten()
            .unwrap_or_else(|| "local".to_owned())
    }

    fn resolve_choices_install_target(
        &self,
        install_id: &str,
    ) -> Result<(PathBuf, Option<String>, String), CommandError> {
        if let Some(card) = self
            .registry_cards()?
            .into_iter()
            .find(|card| card.record.install_id == install_id)
        {
            return Ok((
                card.record.managed_root,
                Some(card.record.recipe_sha256),
                card.record.display_name,
            ));
        }
        if let Some(card) = self
            .campaign_cards()?
            .into_iter()
            .find(|card| card.record.install_id == install_id)
        {
            return Ok((
                card.record.managed_root,
                Some(card.record.recipe_sha256),
                self.flavor.default_installation_name.to_owned(),
            ));
        }
        Err(unknown_managed_install(install_id))
    }

    /// Exports the current Customize selection and manual-mod pauses to a portable JSON file.
    pub fn export_mod_choices(
        &self,
        selection: &NormalizedSelection,
        manual_breakpoints: &[bg_engine::manual_checkpoint::ManualBreakpoint],
        label: Option<&str>,
        destination: Option<PathBuf>,
    ) -> Result<Option<ModChoicesExportResponse>, CommandError> {
        let Some(raw_destination) = destination else {
            return Ok(None);
        };
        let manifest = Manifest::load(&self.recipe).map_err(|error| {
            mod_choices_error(
                "recipe_load_failed",
                "The collection choices could not be loaded.",
                "Repair or reinstall the app, then try again.",
                error.to_string(),
            )
        })?;
        let recipe_version = self.active_recipe_version();
        let exported_at = mod_choices_utc_timestamp(time::OffsetDateTime::now_utc());
        let file = bg_engine::mod_choices::build_mod_choices_file(
            &manifest,
            self.flavor.key,
            self.flavor.product_name,
            &recipe_version,
            &exported_at,
            label,
            selection,
            manual_breakpoints,
        )
        .map_err(|error| {
            mod_choices_error(
                "mod_choices_export_failed",
                "Your mod choices could not be exported.",
                "Check your selections in Customize and try again.",
                error.to_string(),
            )
        })?;
        let json = bg_engine::mod_choices::serialize_mod_choices_file(&file).map_err(|error| {
            mod_choices_error(
                "mod_choices_export_failed",
                "Your mod choices could not be saved.",
                "Try again.",
                error.to_string(),
            )
        })?;
        let saved_path =
            write_mod_choices_safely(raw_destination, &json, &self.protected_choices_roots())?;
        Ok(Some(ModChoicesExportResponse {
            path: display_windows_path(&saved_path)?,
            selected_choice_count: file.summary.selected_choice_count,
            customized_count: file.summary.customized_count,
        }))
    }

    /// Exports the frozen mod choices from an existing managed installation.
    pub fn export_installation_choices(
        &self,
        install_id: &str,
        destination: Option<PathBuf>,
    ) -> Result<Option<ModChoicesExportResponse>, CommandError> {
        let Some(raw_destination) = destination else {
            return Ok(None);
        };
        let (managed_root, recipe_sha256, display_name) =
            self.resolve_choices_install_target(install_id)?;
        let exported_at = mod_choices_utc_timestamp(time::OffsetDateTime::now_utc());
        let file = bg_engine::cli::read_managed_install_choices(
            &managed_root,
            install_id,
            recipe_sha256.as_deref(),
            &display_name,
            self.flavor.key,
            self.flavor.product_name,
            &exported_at,
        )
        .map_err(CommandError::from_cli)?;
        let json = bg_engine::mod_choices::serialize_mod_choices_file(&file).map_err(|error| {
            mod_choices_error(
                "mod_choices_export_failed",
                "Your mod choices could not be saved.",
                "Try again.",
                error.to_string(),
            )
        })?;
        let saved_path =
            write_mod_choices_safely(raw_destination, &json, &self.protected_choices_roots())?;
        Ok(Some(ModChoicesExportResponse {
            path: display_windows_path(&saved_path)?,
            selected_choice_count: file.summary.selected_choice_count,
            customized_count: file.summary.customized_count,
        }))
    }

    /// Loads a mod-choices JSON file (or `install-receipt.json`) against the active recipe.
    pub fn import_mod_choices(
        &self,
        source: Option<PathBuf>,
    ) -> Result<Option<ModChoicesImportResponse>, CommandError> {
        use std::io::Read as _;
        let Some(path) = source else {
            return Ok(None);
        };
        let meta = fs::symlink_metadata(&path).map_err(|error| {
            mod_choices_error(
                "mod_choices_read_failed",
                "The chosen file could not be opened.",
                "Choose a valid mod choices JSON file and try again.",
                error.to_string(),
            )
        })?;
        if !meta.is_file() || bg_engine::reparse::metadata_is_link(&path, &meta) {
            return Err(mod_choices_error(
                "mod_choices_read_failed",
                "Choose a regular JSON file.",
                "Select a mod choices JSON file exported from Customize and try again.",
                format!("not a regular file: {}", path.display()),
            ));
        }
        let file = fs::File::open(&path).map_err(|error| {
            mod_choices_error(
                "mod_choices_read_failed",
                "The chosen file could not be read.",
                "Check file permissions and try again.",
                error.to_string(),
            )
        })?;
        let mut bytes = Vec::new();
        file.take((bg_engine::mod_choices::MAX_MOD_CHOICES_BYTES + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|error| {
                mod_choices_error(
                    "mod_choices_read_failed",
                    "The chosen file could not be read.",
                    "Check file permissions and try again.",
                    error.to_string(),
                )
            })?;
        let fallback_label = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("Saved choices");
        Ok(Some(self.import_mod_choices_bytes(&bytes, fallback_label)?))
    }

    /// Copies the frozen mod choices from an existing managed installation into Customize.
    pub fn load_installation_choices(
        &self,
        install_id: &str,
    ) -> Result<ModChoicesImportResponse, CommandError> {
        let (managed_root, recipe_sha256, display_name) =
            self.resolve_choices_install_target(install_id)?;
        let exported_at = mod_choices_utc_timestamp(time::OffsetDateTime::now_utc());
        let file = bg_engine::cli::read_managed_install_choices(
            &managed_root,
            install_id,
            recipe_sha256.as_deref(),
            &display_name,
            self.flavor.key,
            self.flavor.product_name,
            &exported_at,
        )
        .map_err(CommandError::from_cli)?;
        let json = bg_engine::mod_choices::serialize_mod_choices_file(&file).map_err(|error| {
            mod_choices_error(
                "mod_choices_read_failed",
                "The installation's saved choices could not be read.",
                "Try exporting your choices to a file instead.",
                error.to_string(),
            )
        })?;
        self.import_mod_choices_bytes(json.as_bytes(), &display_name)
    }

    fn import_mod_choices_bytes(
        &self,
        bytes: &[u8],
        fallback_label: &str,
    ) -> Result<ModChoicesImportResponse, CommandError> {
        let manifest = Manifest::load(&self.recipe).map_err(|error| {
            mod_choices_error(
                "recipe_load_failed",
                "The collection choices could not be loaded.",
                "Repair or reinstall the app, then try again.",
                error.to_string(),
            )
        })?;
        let recipe_version = self.active_recipe_version();
        let imported = bg_engine::mod_choices::import_mod_choices_json(
            bytes,
            fallback_label,
            self.flavor.key,
            &manifest,
            &recipe_version,
        )
        .map_err(|error| {
            let (code, recovery) = match error {
                bg_engine::mod_choices::ModChoicesError::WrongFlavor => (
                    "mod_choices_wrong_flavor",
                    "Choose a choices file exported from this app.",
                ),
                bg_engine::mod_choices::ModChoicesError::TooLarge => (
                    "mod_choices_too_large",
                    "Choose a mod choices JSON file exported from Customize.",
                ),
                _ => (
                    "mod_choices_invalid",
                    "Choose a mod choices JSON file exported from Customize (or an installation's install-receipt.json).",
                ),
            };
            let message = error.to_string();
            mod_choices_error(code, message.clone(), recovery, message)
        })?;
        Ok(ModChoicesImportResponse {
            evaluation: project_evaluation(imported.evaluation, &manifest),
            manual_breakpoints: imported.manual_breakpoints,
            source_label: imported.source_label,
            source_recipe_version: imported.source_recipe_version,
            customized_count: imported.customized_count,
            notes: imported.notes,
        })
    }
}
