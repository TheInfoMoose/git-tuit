use crate::{
	app::Environment,
	components::{
		visibility_blocking, CommandBlocking, CommandInfo, Component,
		DrawableComponent, EventState,
	},
	keys::{key_match, SharedKeyConfig},
	strings,
	ui::{self, style::SharedTheme},
};
use anyhow::{anyhow, bail, Result};
use asyncgit::sync::{
	get_trusted_config_string,
	utils::{repo_dir, repo_work_dir},
	RepoPath,
};
use crossterm::{
	event::Event,
	terminal::{EnterAlternateScreen, LeaveAlternateScreen},
	ExecutableCommand,
};
use ratatui::{
	layout::Rect,
	text::{Line, Span},
	widgets::{Block, BorderType, Borders, Clear, Paragraph},
	Frame,
};
use scopeguard::defer;
use std::{
	env,
	ffi::{OsStr, OsString},
	io,
	path::{Path, PathBuf},
	process::Command,
};

///
pub struct ExternalEditorPopup {
	visible: bool,
	theme: SharedTheme,
	key_config: SharedKeyConfig,
}

impl ExternalEditorPopup {
	///
	pub fn new(env: &Environment) -> Self {
		Self {
			visible: false,
			theme: env.theme.clone(),
			key_config: env.key_config.clone(),
		}
	}

	/// opens file at given `path` in an available editor
	pub fn open_file_in_editor(
		repo: &RepoPath,
		path: &Path,
	) -> Result<()> {
		let work_dir = repo_work_dir(repo)?;
		let git_dir = repo_dir(repo)?;
		let canonical_target = resolve_contained_target(
			Path::new(&work_dir),
			&git_dir,
			path,
		)?;

		let editor = select_editor_with(
			|key| env::var(key).ok(),
			|| {
				get_trusted_config_string(repo, "core.editor")
					.ok()
					.flatten()
			},
		);
		validate_editor_command(&editor)?;

		io::stdout().execute(LeaveAlternateScreen)?;
		defer! {
			if let Err(e) = io::stdout().execute(EnterAlternateScreen) {
				log::error!("reset terminal failed: {e}");
			}
		}

		#[cfg(unix)]
		{
			run_editor(
				&editor,
				Path::new(&work_dir),
				&canonical_target,
			)?;
		}

		#[cfg(not(unix))]
		{
			let sanitized_path =
				sanitize_path(env::var_os("PATH").as_deref())?;
			let trimmed = editor.trim();
			let mut echars = trimmed.chars().peekable();

			let first_char = *echars
				.peek()
				.ok_or_else(|| anyhow!("editor command is empty"))?;
			let command: String =
				if first_char == '\"' || first_char == '\'' {
					let quote = first_char;
					echars
						.by_ref()
						.skip(1)
						.take_while(|c| *c != quote)
						.collect()
				} else {
					echars
						.by_ref()
						.take_while(|c| !c.is_whitespace())
						.collect()
				};

			validate_editor_executable(&command, false)?;

			let resolved_command =
				if Path::new(&command).is_absolute() {
					PathBuf::from(&command)
				} else {
					which::which_in(
						&command,
						Some(&sanitized_path),
						&work_dir,
					)
					.map_err(|e| anyhow!("\"{command}\": {e}"))?
				};

			let remainder_str = echars.collect::<String>();
			let remainder = remainder_str.split_whitespace();

			let target = normalize_editor_target(&canonical_target);
			let mut args: Vec<&OsStr> =
				remainder.map(OsStr::new).collect();

			args.push(target.as_os_str());

			let status = Command::new(&resolved_command)
				.current_dir(&work_dir)
				.env("PATH", &sanitized_path)
				.args(args)
				.status()
				.map_err(|e| anyhow!("\"{command}\": {e}"))?;
			if !status.success() {
				bail!("editor \"{editor}\" exited with {status}");
			}
		}

		Ok(())
	}
}

fn non_empty_trimmed(value: Option<String>) -> Option<String> {
	value.filter(|v| !v.trim().is_empty())
}

fn select_editor_with<FEnv, FCfg>(
	mut get_env: FEnv,
	get_global_editor: FCfg,
) -> String
where
	FEnv: FnMut(&str) -> Option<String>,
	FCfg: FnOnce() -> Option<String>,
{
	non_empty_trimmed(get_env("GIT_EDITOR"))
		.or_else(|| non_empty_trimmed(get_global_editor()))
		.or_else(|| non_empty_trimmed(get_env("VISUAL")))
		.or_else(|| non_empty_trimmed(get_env("EDITOR")))
		.unwrap_or_else(|| String::from("vi"))
}

#[cfg(not(unix))]
fn extract_editor_executable(editor: &str) -> Result<&str> {
	let trimmed = editor.trim();
	if trimmed.is_empty() {
		bail!("editor command is empty");
	}

	if let Some(quote) =
		trimmed.chars().next().filter(|c| *c == '\'' || *c == '\"')
	{
		let rest = &trimmed[quote.len_utf8()..];
		let end = rest.find(quote).ok_or_else(|| {
			anyhow!("editor command has unclosed quote")
		})?;
		Ok(&rest[..end])
	} else {
		trimmed
			.split_whitespace()
			.next()
			.ok_or_else(|| anyhow!("editor command is empty"))
	}
}

#[cfg(unix)]
struct ShellWord {
	value: String,
	env_var_name: Option<String>,
	unquoted_tilde_prefix: bool,
}

#[cfg(unix)]
fn is_valid_shell_var_name(name: &str) -> bool {
	let mut chars = name.chars();
	let Some(first) = chars.next() else {
		return false;
	};
	(first.is_ascii_alphabetic() || first == '_')
		&& chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

#[cfg(unix)]
fn consume_single_quoted(
	chars: &mut std::iter::Peekable<std::str::CharIndices<'_>>,
	value: &mut String,
) -> Result<()> {
	for (_, qch) in chars.by_ref() {
		if qch == '\'' {
			return Ok(());
		}
		value.push(qch);
	}
	bail!("editor command has unclosed quote");
}

#[cfg(unix)]
fn consume_double_quoted(
	chars: &mut std::iter::Peekable<std::str::CharIndices<'_>>,
	value: &mut String,
) -> Result<()> {
	while let Some((_, qch)) = chars.next() {
		if qch == '"' {
			return Ok(());
		}
		if qch == '\\' {
			if let Some(&(_, next_ch)) = chars.peek() {
				if next_ch == '\n' {
					bail!(
						"editor command must not contain line continuation"
					);
				}
				if matches!(next_ch, '"' | '\\' | '$' | '`') {
					chars.next();
					value.push(next_ch);
					continue;
				}
			}
		}
		if qch == '`'
			|| (qch == '$' && matches!(chars.peek(), Some(&(_, '('))))
		{
			bail!(
				"editor command must not contain command substitution"
			);
		}
		value.push(qch);
	}
	bail!("editor command has unclosed quote");
}

#[cfg(unix)]
fn next_shell_word(input: &str) -> Result<Option<(ShellWord, &str)>> {
	let rest = input.trim_start_matches(|c: char| {
		c.is_whitespace() && !matches!(c, '\n' | '\r')
	});
	if rest.is_empty() {
		return Ok(None);
	}

	let mut value = String::new();
	let mut chars = rest.char_indices().peekable();
	let mut saw_quote_or_escape = false;
	let mut env_var_name: Option<String> = None;
	let mut unquoted_tilde = false;
	let mut unquoted_tilde_prefix = false;
	let mut end_idx = rest.len();

	while let Some((idx, ch)) = chars.next() {
		match ch {
			'\'' => {
				saw_quote_or_escape = true;
				consume_single_quoted(&mut chars, &mut value)?;
			}
			'"' => {
				saw_quote_or_escape = true;
				consume_double_quoted(&mut chars, &mut value)?;
			}
			'\\' => {
				if let Some((_, next_ch)) = chars.next() {
					if next_ch == '\n' {
						bail!(
							"editor command must not contain line continuation"
						);
					}
					value.push(next_ch);
				} else {
					value.push('\\');
				}
				saw_quote_or_escape = true;
			}
			';' | '&' | '|' | '<' | '>' | '(' | ')' | '\n' | '\r' => {
				bail!(
					"editor command must not contain unquoted shell operator: {ch:?}"
				);
			}
			'`' => {
				bail!(
					"editor command must not contain command substitution"
				);
			}
			'$' if matches!(chars.peek(), Some(&(_, '('))) => {
				bail!(
					"editor command must not contain command substitution"
				);
			}
			c if c.is_whitespace() => {
				end_idx = idx;
				break;
			}
			c => {
				if value.is_empty()
					&& !saw_quote_or_escape
					&& c == '~'
				{
					unquoted_tilde = true;
				} else if unquoted_tilde
					&& value == "~" && !saw_quote_or_escape
					&& c == '/'
				{
					unquoted_tilde_prefix = true;
				}

				if env_var_name.is_none()
					&& !saw_quote_or_escape
					&& c == '=' && is_valid_shell_var_name(&value)
				{
					env_var_name = Some(value.clone());
				}

				value.push(c);
			}
		}
	}

	Ok(Some((
		ShellWord {
			value,
			env_var_name,
			unquoted_tilde_prefix,
		},
		&rest[end_idx..],
	)))
}

#[cfg(unix)]
fn extract_unix_editor_executable(
	editor: &str,
) -> Result<(String, bool)> {
	let mut rest = editor;
	let mut executable: Option<(String, bool)> = None;
	while let Some((word, next)) = next_shell_word(rest)? {
		if executable.is_none() {
			if let Some(var_name) = word.env_var_name.as_deref() {
				if var_name == "PATH" {
					bail!("editor command must not override PATH");
				}
				rest = next;
				continue;
			}
			executable =
				Some((word.value, word.unquoted_tilde_prefix));
		}
		rest = next;
	}
	executable
		.ok_or_else(|| anyhow!("editor command has no executable"))
}

fn validate_editor_executable(
	exe: &str,
	allow_unix_tilde: bool,
) -> Result<()> {
	if exe.trim().is_empty() {
		bail!("editor executable is empty");
	}
	if exe.contains('\0') {
		bail!("editor executable contains NUL byte");
	}
	if Path::new(exe)
		.components()
		.any(|c| matches!(c, std::path::Component::ParentDir))
		|| exe.split(['/', '\\']).any(|seg| seg == "..")
	{
		bail!("editor executable must not contain '..': {exe}");
	}
	if allow_unix_tilde {
		if let Some(rest) = exe.strip_prefix("~/") {
			if rest.trim_matches('/').is_empty()
				|| rest.contains('\\')
			{
				bail!(
					"editor executable tilde path is invalid: {exe}"
				);
			}
			return Ok(());
		}
	}
	if !Path::new(exe).is_absolute()
		&& (exe.contains('/') || exe.contains('\\'))
	{
		bail!("editor executable must not be a relative path: {exe}");
	}
	Ok(())
}

fn validate_editor_command(editor: &str) -> Result<()> {
	if editor.trim().is_empty() {
		bail!("editor command is empty");
	}
	if editor.contains('\0') {
		bail!("editor command contains NUL byte");
	}
	#[cfg(unix)]
	{
		let (exe, unquoted_tilde) =
			extract_unix_editor_executable(editor)?;
		validate_editor_executable(&exe, unquoted_tilde)
	}
	#[cfg(not(unix))]
	{
		let exe = extract_editor_executable(editor)?;
		validate_editor_executable(exe, false)
	}
}

fn sanitize_path(raw_path: Option<&OsStr>) -> Result<OsString> {
	let Some(raw) = raw_path else {
		#[cfg(unix)]
		{
			return Ok(OsString::from("/usr/bin:/bin"));
		}
		#[cfg(not(unix))]
		{
			return Ok(OsString::new());
		}
	};
	let dirs = env::split_paths(raw)
		.filter(|p| !p.as_os_str().is_empty() && p.is_absolute());
	env::join_paths(dirs)
		.map_err(|e| anyhow!("failed to sanitize PATH: {e}"))
}

fn normalize_editor_target(path: &Path) -> PathBuf {
	if path.is_relative()
		&& path.as_os_str().as_encoded_bytes().starts_with(b"-")
	{
		Path::new(".").join(path)
	} else {
		path.to_path_buf()
	}
}

fn resolve_contained_target(
	work_dir: &Path,
	git_dir: &Path,
	path: &Path,
) -> Result<PathBuf> {
	let candidate = if path.is_relative() {
		work_dir.join(path)
	} else {
		path.to_path_buf()
	};

	let canonical_work_dir = std::fs::canonicalize(work_dir)
		.map_err(|e| anyhow!("invalid work_dir {work_dir:?}: {e}"))?;
	let canonical_git_dir = std::fs::canonicalize(git_dir)
		.map_err(|e| anyhow!("invalid git_dir {git_dir:?}: {e}"))?;
	let canonical_target = std::fs::canonicalize(&candidate)
		.map_err(|e| {
			anyhow!("file not found: {candidate:?} ({e})")
		})?;

	if !std::fs::metadata(&canonical_target)?.is_file() {
		bail!("target is not a regular file: {canonical_target:?}");
	}

	if !canonical_target.starts_with(&canonical_work_dir)
		&& !canonical_target.starts_with(&canonical_git_dir)
	{
		bail!(
			"target path escapes repository roots: {canonical_target:?}"
		);
	}

	Ok(canonical_target)
}

#[cfg(unix)]
fn run_editor_with_path(
	editor: &str,
	work_dir: &Path,
	path: &Path,
	raw_path: Option<&OsStr>,
) -> Result<()> {
	validate_editor_command(editor)?;
	let sanitized_path = sanitize_path(raw_path)?;
	let sh = which::which_in("sh", Some(&sanitized_path), work_dir)
		.map_err(|e| {
		anyhow!("failed to locate sh in sanitized PATH: {e}")
	})?;

	let target = normalize_editor_target(path);
	let status = Command::new(sh)
		.current_dir(work_dir)
		.env("PATH", &sanitized_path)
		.arg("-c")
		.arg(format!("{editor} \"$@\""))
		.arg(editor)
		.arg(&target)
		.status()
		.map_err(|e| anyhow!("\"{editor}\": {e}"))?;
	if !status.success() {
		bail!("editor \"{editor}\" exited with {status}");
	}
	Ok(())
}

#[cfg(unix)]
fn run_editor(
	editor: &str,
	work_dir: &Path,
	path: &Path,
) -> Result<()> {
	run_editor_with_path(
		editor,
		work_dir,
		path,
		env::var_os("PATH").as_deref(),
	)
}

impl DrawableComponent for ExternalEditorPopup {
	fn draw(&self, f: &mut Frame, _rect: Rect) -> Result<()> {
		if self.visible {
			let txt = Line::from(
				strings::msg_opening_editor(&self.key_config)
					.split('\n')
					.map(|string| {
						Span::raw::<String>(string.to_string())
					})
					.collect::<Vec<Span>>(),
			);

			let area = ui::centered_rect_absolute(25, 3, f.area());
			f.render_widget(Clear, area);
			f.render_widget(
				Paragraph::new(txt)
					.block(
						Block::default()
							.borders(Borders::ALL)
							.border_type(BorderType::Thick)
							.border_style(self.theme.block(true)),
					)
					.style(self.theme.block(true)),
				area,
			);
		}

		Ok(())
	}
}

impl Component for ExternalEditorPopup {
	fn commands(
		&self,
		out: &mut Vec<CommandInfo>,
		force_all: bool,
	) -> CommandBlocking {
		if self.visible && !force_all {
			out.clear();
		}

		visibility_blocking(self)
	}

	fn event(&mut self, ev: &Event) -> Result<EventState> {
		if self.visible {
			if let Event::Key(e) = ev {
				if key_match(e, self.key_config.keys.cmd_bar_toggle) {
					return Ok(EventState::NotConsumed);
				}
			}
			return Ok(EventState::Consumed);
		}

		Ok(EventState::NotConsumed)
	}

	fn is_visible(&self) -> bool {
		self.visible
	}

	fn hide(&mut self) {
		self.visible = false;
	}

	fn show(&mut self) -> Result<()> {
		self.visible = true;

		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::{
		resolve_contained_target, sanitize_path, select_editor_with,
		validate_editor_command,
	};
	#[cfg(unix)]
	use super::{run_editor, run_editor_with_path};
	use asyncgit::sync::{
		get_config_string, get_trusted_config_string, RepoPath,
	};
	use std::path::Path;

	#[cfg(unix)]
	#[test]
	fn test_run_editor_quoted_command() {
		let dir = tempfile::tempdir().unwrap();
		let file = dir.path().join("msg.txt");
		std::fs::write(&file, "").unwrap();
		run_editor(
			"sh -c 'printf edited > \"$1\"' sh",
			dir.path(),
			&file,
		)
		.unwrap();
		assert_eq!(std::fs::read_to_string(&file).unwrap(), "edited");
	}

	#[cfg(unix)]
	#[test]
	fn test_run_editor_nonzero_exit_is_error() {
		let dir = tempfile::tempdir().unwrap();
		let file = dir.path().join("msg.txt");
		std::fs::write(&file, "").unwrap();
		assert!(run_editor("false", dir.path(), &file).is_err());
	}

	#[test]
	fn t17b_editor_selection_ignores_repo_local_and_empty_env() {
		let (_td, repo) = git2_testing::repo_init();
		let local_editor = "evil-repo-local-editor-t17b";
		repo.config()
			.unwrap()
			.set_str("core.editor", local_editor)
			.unwrap();

		let rpath: RepoPath =
			repo.path().as_os_str().to_str().unwrap().into();
		assert_eq!(
			get_config_string(&rpath, "core.editor").unwrap(),
			Some(local_editor.to_string())
		);

		let selected_from_global = select_editor_with(
			|_| None,
			|| {
				get_trusted_config_string(&rpath, "core.editor")
					.ok()
					.flatten()
			},
		);
		assert_ne!(selected_from_global, local_editor);

		// GIT_EDITOR wins when non-empty
		assert_eq!(
			select_editor_with(
				|key| match key {
					"GIT_EDITOR" => Some("git-ed".into()),
					"VISUAL" => Some("vis-ed".into()),
					"EDITOR" => Some("ed".into()),
					_ => None,
				},
				|| Some("global-ed".into()),
			),
			"git-ed"
		);

		// Empty/whitespace GIT_EDITOR falls through to global core.editor
		assert_eq!(
			select_editor_with(
				|key| match key {
					"GIT_EDITOR" => Some("   ".into()),
					"VISUAL" => Some("vis-ed".into()),
					"EDITOR" => Some("ed".into()),
					_ => None,
				},
				|| Some("global-ed".into()),
			),
			"global-ed"
		);

		// Empty GIT_EDITOR and whitespace global core.editor fall through to VISUAL
		assert_eq!(
			select_editor_with(
				|key| match key {
					"GIT_EDITOR" => Some(String::new()),
					"VISUAL" => Some("vis-ed".into()),
					"EDITOR" => Some("ed".into()),
					_ => None,
				},
				|| Some(" \t ".into()),
			),
			"vis-ed"
		);

		// Empty VISUAL falls through to EDITOR
		assert_eq!(
			select_editor_with(
				|key| match key {
					"VISUAL" => Some(String::new()),
					"EDITOR" => Some("ed".into()),
					_ => None,
				},
				|| None,
			),
			"ed"
		);

		// All empty/unset fall through to "vi"
		assert_eq!(
			select_editor_with(
				|key| match key {
					"GIT_EDITOR" => Some(String::new()),
					"VISUAL" => Some("  ".into()),
					"EDITOR" => Some("\t".into()),
					_ => None,
				},
				|| Some(String::new()),
			),
			"vi"
		);
	}

	#[cfg(unix)]
	#[test]
	fn t17b_editor_rejects_relative_path_and_cwd_hijack() {
		use std::ffi::OsString;
		use std::os::unix::fs::PermissionsExt;

		let dir = tempfile::tempdir().unwrap();
		let file = dir.path().join("msg.txt");
		let marker = dir.path().join("ran.marker");
		std::fs::write(&file, "").unwrap();

		let fake_editor = dir.path().join("fake_editor");
		std::fs::write(
			&fake_editor,
			format!(
				"#!/bin/sh\nprintf pwned > '{}'\n",
				marker.display()
			),
		)
		.unwrap();
		let mut perms =
			std::fs::metadata(&fake_editor).unwrap().permissions();
		perms.set_mode(0o755);
		std::fs::set_permissions(&fake_editor, perms).unwrap();

		// Relative and traversal editor executables are rejected before spawn
		for bad in [
			"./fake_editor",
			"../fake_editor",
			"bin/fake_editor",
			"'./fake_editor' --flag",
			"\"./fake_editor\" --flag",
			"vi\0",
			"   ",
		] {
			assert!(
				validate_editor_command(bad).is_err(),
				"expected rejection for {bad:?}"
			);
			assert!(
				run_editor(bad, dir.path(), &file).is_err(),
				"expected run_editor error for {bad:?}"
			);
		}
		assert!(!marker.exists());

		// Sanitized PATH drops '.', empty segments, and relative paths
		let base_path = std::env::var_os("PATH")
			.unwrap_or_else(|| OsString::from("/usr/bin:/bin"));
		let mut poisoned_path = OsString::from(".:relative::");
		poisoned_path.push(&base_path);

		let sanitized = sanitize_path(Some(&poisoned_path)).unwrap();
		for p in std::env::split_paths(&sanitized) {
			assert!(
				p.is_absolute(),
				"non-absolute PATH entry: {p:?}"
			);
		}

		// Bare fake_editor with '.' and relative dir in PATH fails without executing work_dir/fake_editor
		let err = run_editor_with_path(
			"fake_editor",
			dir.path(),
			&file,
			Some(&poisoned_path),
		);
		assert!(err.is_err());
		assert!(!marker.exists());
	}

	#[test]
	fn t17b_target_path_containment() {
		let (_td, repo) = git2_testing::repo_init();
		let work_dir = repo.workdir().unwrap();
		let git_dir = repo.path();

		let work_file = work_dir.join("notes.txt");
		std::fs::write(&work_file, "hello").unwrap();

		let commit_msg = git_dir.join("COMMIT_EDITMSG");
		std::fs::write(&commit_msg, "msg").unwrap();

		let subdir = work_dir.join("subdir");
		std::fs::create_dir(&subdir).unwrap();

		let outside = tempfile::tempdir().unwrap();
		let outside_file = outside.path().join("outside.txt");
		std::fs::write(&outside_file, "secret").unwrap();

		// Regular file in work_dir accepted (relative and absolute)
		let expected_work =
			std::fs::canonicalize(&work_file).unwrap();
		assert_eq!(
			resolve_contained_target(
				work_dir,
				git_dir,
				Path::new("notes.txt")
			)
			.unwrap(),
			expected_work
		);

		// COMMIT_EDITMSG in git_dir accepted
		let expected_commit =
			std::fs::canonicalize(&commit_msg).unwrap();
		assert_eq!(
			resolve_contained_target(work_dir, git_dir, &commit_msg)
				.unwrap(),
			expected_commit
		);

		// External file rejected
		assert!(resolve_contained_target(
			work_dir,
			git_dir,
			&outside_file
		)
		.is_err());

		// '..' traversal escaping work_dir rejected
		let outside_name = outside.path().file_name().unwrap();
		let traversal =
			Path::new("..").join(outside_name).join("outside.txt");
		assert!(resolve_contained_target(
			work_dir, git_dir, &traversal
		)
		.is_err());

		// Nonexistent file rejected
		assert!(resolve_contained_target(
			work_dir,
			git_dir,
			Path::new("missing.txt")
		)
		.is_err());

		// Directory rejected
		assert!(resolve_contained_target(work_dir, git_dir, &subdir)
			.is_err());

		#[cfg(unix)]
		{
			use std::os::unix::fs::symlink;

			let escaping_link = work_dir.join("escape_link");
			symlink(&outside_file, &escaping_link).unwrap();
			assert!(resolve_contained_target(
				work_dir,
				git_dir,
				&escaping_link
			)
			.is_err());

			let in_repo_link = work_dir.join("in_repo_link");
			symlink(&work_file, &in_repo_link).unwrap();
			assert_eq!(
				resolve_contained_target(
					work_dir,
					git_dir,
					&in_repo_link
				)
				.unwrap(),
				expected_work
			);
		}
	}

	#[cfg(unix)]
	#[test]
	fn t18e_run_editor_passes_target_as_arg1_and_guards_dash_path() {
		let dir = tempfile::tempdir().unwrap();
		let file = dir.path().join("msg.txt");
		let args_file = dir.path().join("args.txt");
		std::fs::write(&file, "").unwrap();

		run_editor(
			"sh -c 'printf \"%s\\n%s\" \"$#\" \"$1\" > args.txt && printf edited > \"$1\"' sh",
			dir.path(),
			&file,
		)
		.unwrap();

		let captured = std::fs::read_to_string(&args_file).unwrap();
		let lines: Vec<&str> = captured.lines().collect();
		assert_eq!(lines.len(), 2);
		assert_eq!(lines[0], "1");
		assert_eq!(lines[1], file.to_string_lossy());
		assert_eq!(std::fs::read_to_string(&file).unwrap(), "edited");

		let dash_file = dir.path().join("-dash.txt");
		std::fs::write(&dash_file, "").unwrap();
		let dash_args_file = dir.path().join("dash_args.txt");

		run_editor(
			"sh -c 'printf \"%s\\n%s\" \"$#\" \"$1\" > dash_args.txt && printf edited > \"$1\"' sh",
			dir.path(),
			Path::new("-dash.txt"),
		)
		.unwrap();

		let dash_captured =
			std::fs::read_to_string(&dash_args_file).unwrap();
		let dash_lines: Vec<&str> = dash_captured.lines().collect();
		assert_eq!(dash_lines.len(), 2);
		assert_eq!(dash_lines[0], "1");
		assert!(
			!dash_lines[1].starts_with('-'),
			"expected guarded dash path, got {:?}",
			dash_lines[1]
		);
		assert_eq!(
			std::fs::read_to_string(&dash_file).unwrap(),
			"edited"
		);
	}

	#[cfg(unix)]
	#[test]
	fn t18e_validate_editor_allows_tilde_and_env_prefix_rejects_env_relative(
	) {
		use std::os::unix::fs::PermissionsExt;

		for good in [
			"~/.local/bin/nvim",
			"~/bin/editor --wait",
			"XDG_CONFIG_HOME=/home/testuser/.config nvim",
			"VIMRUNTIME=/opt/vim FOO=\"a b/c\" /usr/bin/vim -u NONE",
			"FOO=1 ~/bin/ed",
		] {
			assert!(
				validate_editor_command(good).is_ok(),
				"expected acceptance for {good:?}"
			);
		}

		for bad in [
			"FOO=1 ./fake_editor",
			"FOO=\"a b\" ./fake_editor",
			"X=1 bin/ed",
			"FOO=1",
			"~/../evil",
			"~/",
			"'~/bin/nvim'",
			"\"~/bin/nvim\"",
		] {
			assert!(
				validate_editor_command(bad).is_err(),
				"expected rejection for {bad:?}"
			);
		}

		let dir = tempfile::tempdir().unwrap();
		let file = dir.path().join("msg.txt");
		let marker = dir.path().join("ran.marker");
		std::fs::write(&file, "").unwrap();

		let fake_editor = dir.path().join("fake_editor");
		std::fs::write(
			&fake_editor,
			format!(
				"#!/bin/sh\nprintf pwned > '{}'\n",
				marker.display()
			),
		)
		.unwrap();
		let mut perms =
			std::fs::metadata(&fake_editor).unwrap().permissions();
		perms.set_mode(0o755);
		std::fs::set_permissions(&fake_editor, perms).unwrap();

		assert!(run_editor("FOO=1 ./fake_editor", dir.path(), &file)
			.is_err());
		assert!(!marker.exists());
	}

	#[cfg(unix)]
	#[test]
	fn t18e_unset_path_falls_back_to_system_dirs() {
		use std::ffi::OsStr;

		let fallback = sanitize_path(None).unwrap();
		assert!(!fallback.is_empty());
		let entries: Vec<_> =
			std::env::split_paths(&fallback).collect();
		for p in &entries {
			assert!(
				p.is_absolute(),
				"non-absolute fallback PATH entry: {p:?}"
			);
		}
		assert!(
			entries.contains(&Path::new("/usr/bin").to_path_buf())
		);
		assert!(entries.contains(&Path::new("/bin").to_path_buf()));

		let empty =
			sanitize_path(Some(OsStr::new(".:relative"))).unwrap();
		assert!(empty.is_empty());

		let dir = tempfile::tempdir().unwrap();
		let file = dir.path().join("msg.txt");
		std::fs::write(&file, "").unwrap();

		run_editor_with_path(
			"sh -c 'printf ok > \"$1\"' sh",
			dir.path(),
			&file,
			None,
		)
		.unwrap();
		assert_eq!(std::fs::read_to_string(&file).unwrap(), "ok");
	}

	#[cfg(unix)]
	#[test]
	fn t19a_rejects_shell_operators_command_subst_and_path_override()
	{
		use std::os::unix::fs::PermissionsExt;

		for bad in [
			"FOO=1;./fake_editor vi",
			"FOO=$(./fake_editor) vi",
			"FOO=\"$(./fake_editor)\" vi",
			"FOO=`./fake_editor` vi",
			"~/bin/nvim;./fake_editor",
			"PATH=.:/usr/bin fake_editor",
			"FOO=1;vi",
			"vi && ./fake_editor",
			"vi | ./fake_editor",
		] {
			assert!(
				validate_editor_command(bad).is_err(),
				"expected rejection for {bad:?}"
			);
		}

		let dir = tempfile::tempdir().unwrap();
		let file = dir.path().join("msg.txt");
		let marker = dir.path().join("ran.marker");
		std::fs::write(&file, "").unwrap();

		let fake_editor = dir.path().join("fake_editor");
		std::fs::write(
			&fake_editor,
			format!(
				"#!/bin/sh\nprintf pwned > '{}'\n",
				marker.display()
			),
		)
		.unwrap();
		let mut perms =
			std::fs::metadata(&fake_editor).unwrap().permissions();
		perms.set_mode(0o755);
		std::fs::set_permissions(&fake_editor, perms).unwrap();

		for cmd in
			["FOO=1;./fake_editor vi", "PATH=.:/usr/bin fake_editor"]
		{
			assert!(
				run_editor(cmd, dir.path(), &file).is_err(),
				"expected run_editor rejection for {cmd:?}"
			);
		}
		assert!(!marker.exists());
	}

	#[cfg(unix)]
	#[test]
	fn t19a_allows_single_quoted_operators_and_non_path_env() {
		for good in [
			"sh -c 'printf ok > \"$1\" && true' sh",
			"EDITOR_OPT=1 XDG_CONFIG_HOME=/home/testuser/.config nvim",
		] {
			assert!(
				validate_editor_command(good).is_ok(),
				"expected acceptance for {good:?}"
			);
		}
	}

	#[cfg(unix)]
	#[test]
	fn t20c_rejects_posix_line_continuation_bypasses() {
		use std::os::unix::fs::PermissionsExt;

		for bad in [
			"true \"$\\\n(./fake_editor)\"",
			"PA\\\nTH=. fake_editor",
			"FO\\\nO=1 ./fake_editor",
			"\\\nFOO=1 ./fake_editor",
		] {
			assert!(
				validate_editor_command(bad).is_err(),
				"expected rejection for {bad:?}"
			);
		}

		let dir = tempfile::tempdir().unwrap();
		let file = dir.path().join("msg.txt");
		let marker = dir.path().join("ran.marker");
		std::fs::write(&file, "").unwrap();

		let fake_editor = dir.path().join("fake_editor");
		std::fs::write(
			&fake_editor,
			format!(
				"#!/bin/sh\nprintf pwned > '{}'\n",
				marker.display()
			),
		)
		.unwrap();
		let mut perms =
			std::fs::metadata(&fake_editor).unwrap().permissions();
		perms.set_mode(0o755);
		std::fs::set_permissions(&fake_editor, perms).unwrap();

		for cmd in [
			"true \"$\\\n(./fake_editor)\"",
			"PA\\\nTH=. fake_editor",
			"FO\\\nO=1 ./fake_editor",
		] {
			assert!(
				run_editor(cmd, dir.path(), &file).is_err(),
				"expected run_editor rejection for {cmd:?}"
			);
		}
		assert!(!marker.exists());
	}

	#[cfg(unix)]
	#[test]
	fn t20c_allows_valid_escapes_and_single_quoted_backslash_newline()
	{
		for good in [
			"sh -c 'printf ok > \"$1\"' sh",
			"EDITOR_OPT=\"a\\$b\" nvim",
			"sh -c 'printf \"%s\" \"\\\n\" > \"$1\"' sh",
		] {
			assert!(
				validate_editor_command(good).is_ok(),
				"expected acceptance for {good:?}"
			);
		}
	}
}
