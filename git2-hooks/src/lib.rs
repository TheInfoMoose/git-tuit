//! git2-rs addon supporting git hooks
//!
//! we look for hooks in the following locations:
//!  * whatever `config.hooksPath` points to
//!  * `.git/hooks/`
//!  * whatever list of paths provided as `other_paths` (in order)
//!
//! most basic hook is: [`hooks_pre_commit`]. see also other `hooks_*` functions.
//!
//! [`create_hook`] is useful to create git hooks from code (unittest make heavy usage of it)

#![forbid(unsafe_code)]
#![deny(
	mismatched_lifetime_syntaxes,
	unused_imports,
	unused_must_use,
	dead_code,
	unstable_name_collisions,
	unused_assignments
)]
#![deny(clippy::all, clippy::perf, clippy::pedantic, clippy::nursery)]
#![allow(
	clippy::missing_errors_doc,
	clippy::must_use_candidate,
	clippy::module_name_repetitions
)]

mod error;
mod hookspath;

use std::{
	ffi::OsStr,
	fs::{File, OpenOptions},
	io::{Read, Write},
	path::{Path, PathBuf},
};

pub use error::HooksError;
use error::Result;
use hookspath::HookPaths;

use git2::{Oid, Repository};

pub const HOOK_POST_COMMIT: &str = "post-commit";
pub const HOOK_PRE_COMMIT: &str = "pre-commit";
pub const HOOK_COMMIT_MSG: &str = "commit-msg";
pub const HOOK_PREPARE_COMMIT_MSG: &str = "prepare-commit-msg";
pub const HOOK_PRE_PUSH: &str = "pre-push";

const HOOK_COMMIT_MSG_TEMP_FILE: &str = "COMMIT_EDITMSG";
const MAX_COMMIT_MSG_BYTES: u64 = 1024 * 1024;

struct CommitEditMsgFile {
	path: PathBuf,
}

impl CommitEditMsgFile {
	fn create(path: PathBuf, content: &[u8]) -> Result<Self> {
		match std::fs::symlink_metadata(&path) {
			Ok(meta) => {
				if meta.file_type().is_symlink() || !meta.is_file() {
					return Err(HooksError::InvalidTempFile(path));
				}
				std::fs::remove_file(&path)?;
			}
			Err(err)
				if err.kind() == std::io::ErrorKind::NotFound => {}
			Err(err) => return Err(err.into()),
		}

		let mut opts = OpenOptions::new();
		opts.write(true).create_new(true);
		#[cfg(unix)]
		{
			use std::os::unix::fs::OpenOptionsExt;
			opts.mode(0o600);
		}
		let mut file = opts.open(&path)?;
		let guard = Self { path };
		file.write_all(content)?;
		drop(file);
		Ok(guard)
	}

	fn path(&self) -> &Path {
		&self.path
	}

	fn read_back(&self) -> Result<String> {
		let meta = std::fs::symlink_metadata(&self.path)?;
		if meta.file_type().is_symlink() || !meta.is_file() {
			return Err(HooksError::InvalidTempFile(
				self.path.clone(),
			));
		}

		let file = File::open(&self.path)?;
		let mut buf = Vec::new();
		file.take(MAX_COMMIT_MSG_BYTES + 1).read_to_end(&mut buf)?;
		if u64::try_from(buf.len()).unwrap_or(u64::MAX)
			> MAX_COMMIT_MSG_BYTES
		{
			return Err(HooksError::CommitMsgTooLarge {
				max: MAX_COMMIT_MSG_BYTES,
			});
		}

		let text = String::from_utf8(buf).map_err(|err| {
			std::io::Error::new(std::io::ErrorKind::InvalidData, err)
		})?;
		Ok(text)
	}
}

impl Drop for CommitEditMsgFile {
	fn drop(&mut self) {
		let _ = std::fs::remove_file(&self.path);
	}
}

/// Check if a given hook is present considering config/paths and optional extra paths.
pub fn hook_available(
	repo: &Repository,
	other_paths: Option<&[&str]>,
	hook: &str,
) -> Result<bool> {
	let hook = HookPaths::new(repo, other_paths, hook)?;
	Ok(hook.found())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrePushRef {
	pub local_ref: String,
	pub local_oid: Option<Oid>,
	pub remote_ref: String,
	pub remote_oid: Option<Oid>,
}

impl PrePushRef {
	pub fn new(
		local_ref: impl Into<String>,
		local_oid: Option<Oid>,
		remote_ref: impl Into<String>,
		remote_oid: Option<Oid>,
	) -> Self {
		Self {
			local_ref: local_ref.into(),
			local_oid,
			remote_ref: remote_ref.into(),
			remote_oid,
		}
	}

	fn format_oid(oid: Option<Oid>) -> String {
		// "If the foreign ref does not yet exist the <remote-object-name> will be the all-zeroes object name"
		// see https://git-scm.com/docs/githooks#_pre_push
		oid.map_or_else(|| "0".repeat(40), |id| id.to_string())
	}

	pub fn to_line(&self) -> String {
		format!(
			"{} {} {} {}",
			self.local_ref,
			Self::format_oid(self.local_oid),
			self.remote_ref,
			Self::format_oid(self.remote_oid)
		)
	}

	/// Validate `local_ref` and `remote_ref` against whitespace,
	/// control characters, and invalid git ref names.
	pub fn validate(&self) -> Result<()> {
		let local_is_delete =
			self.local_oid.is_none() && self.local_ref == "(delete)";
		if !local_is_delete {
			Self::validate_ref_name(&self.local_ref)?;
		}
		Self::validate_ref_name(&self.remote_ref)?;
		Ok(())
	}

	fn validate_ref_name(name: &str) -> Result<()> {
		if name.is_empty()
			|| name
				.chars()
				.any(|c| c.is_whitespace() || c.is_control())
			|| !git2::Reference::is_valid_name(name)
		{
			return Err(HooksError::InvalidRefName(name.to_string()));
		}
		Ok(())
	}

	/// Validate every entry and build stdin content for the pre-push hook.
	pub fn try_to_stdin(updates: &[Self]) -> Result<String> {
		for update in updates {
			update.validate()?;
		}
		Ok(Self::to_stdin(updates))
	}

	/// Build stdin content from a slice of updates (for pre-push hook)
	pub fn to_stdin(updates: &[Self]) -> String {
		let mut stdin = String::new();
		for update in updates {
			stdin.push_str(&update.to_line());
			stdin.push('\n');
		}
		stdin
	}
}

/// Response from running a hook
#[derive(Debug, PartialEq, Eq)]
pub struct HookRunResponse {
	/// path of the hook that was run
	pub hook: PathBuf,
	/// stdout output emitted by hook
	pub stdout: String,
	/// stderr output emitted by hook
	pub stderr: String,
	/// exit code as reported back from process calling the hook (0 = success)
	pub code: i32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum HookResult {
	/// No hook found
	NoHookFound,
	/// Hook executed (check `HookRunResponse.code` for success/failure)
	Run(HookRunResponse),
}

impl HookResult {
	/// helper to check if hook ran successfully (found and exit code 0)
	pub const fn is_successful(&self) -> bool {
		matches!(self, Self::Run(response) if response.is_successful())
	}
}

impl HookRunResponse {
	/// Check if the hook succeeded (exit code 0)
	pub const fn is_successful(&self) -> bool {
		self.code == 0
	}
}

/// helper method to create git hooks programmatically (heavy used in unittests)
pub fn create_hook(
	r: &Repository,
	hook: &str,
	hook_script: &[u8],
) -> Result<PathBuf> {
	let hook = HookPaths::new(r, None, hook)?;

	create_hook_in_path(&hook.hook, hook_script)?;

	Ok(hook.hook)
}

fn create_hook_in_path(
	path: &Path,
	hook_script: &[u8],
) -> Result<()> {
	#[cfg(unix)]
	let mut file = {
		use std::{
			fs::{OpenOptions, Permissions},
			os::unix::fs::{OpenOptionsExt, PermissionsExt},
		};

		let file = OpenOptions::new()
			.write(true)
			.create(true)
			.truncate(true)
			.mode(0o700)
			.open(path)?;
		let perms = Permissions::from_mode(0o700);
		file.set_permissions(perms)?;
		file
	};

	#[cfg(not(unix))]
	let mut file = File::create(path)?;

	file.write_all(hook_script)?;
	Ok(())
}

/// Git hook: `commit_msg`
///
/// This hook is documented here <https://git-scm.com/docs/githooks#_commit_msg>.
/// We use the same convention as other git clients to create a temp file containing
/// the commit message at `<.git|hooksPath>/COMMIT_EDITMSG` and pass it's relative path as the only
/// parameter to the hook script.
pub fn hooks_commit_msg(
	repo: &Repository,
	other_paths: Option<&[&str]>,
	msg: &mut String,
) -> Result<HookResult> {
	let hook = HookPaths::new(repo, other_paths, HOOK_COMMIT_MSG)?;

	if !hook.found() {
		return Ok(HookResult::NoHookFound);
	}

	let temp_file = CommitEditMsgFile::create(
		hook.git.join(HOOK_COMMIT_MSG_TEMP_FILE),
		msg.as_bytes(),
	)?;

	let res = hook.run_hook_os_str([temp_file.path()])?;

	// load possibly altered msg
	*msg = temp_file.read_back()?;

	Ok(res)
}

/// this hook is documented here <https://git-scm.com/docs/githooks#_pre_commit>
pub fn hooks_pre_commit(
	repo: &Repository,
	other_paths: Option<&[&str]>,
) -> Result<HookResult> {
	let hook = HookPaths::new(repo, other_paths, HOOK_PRE_COMMIT)?;

	if !hook.found() {
		return Ok(HookResult::NoHookFound);
	}

	hook.run_hook(&[])
}

/// this hook is documented here <https://git-scm.com/docs/githooks#_post_commit>
pub fn hooks_post_commit(
	repo: &Repository,
	other_paths: Option<&[&str]>,
) -> Result<HookResult> {
	let hook = HookPaths::new(repo, other_paths, HOOK_POST_COMMIT)?;

	if !hook.found() {
		return Ok(HookResult::NoHookFound);
	}

	hook.run_hook(&[])
}

/// this hook is documented here <https://git-scm.com/docs/githooks#_pre_push>
///
/// According to git documentation, pre-push hook receives:
/// - remote name as first argument (or URL if remote is not named)
/// - remote URL as second argument
/// - information about refs being pushed via stdin in format:
///   `<local-ref> SP <local-object-name> SP <remote-ref> SP <remote-object-name> LF`
///
/// If `remote` is `None` or empty, the `url` is used for both arguments as per Git spec.
///
/// Note: The hook is called even when `updates` is empty (matching Git's behavior).
/// This can occur when pushing tags that already exist on the remote.
pub fn hooks_pre_push(
	repo: &Repository,
	other_paths: Option<&[&str]>,
	remote: Option<&str>,
	url: &str,
	updates: &[PrePushRef],
) -> Result<HookResult> {
	let hook = HookPaths::new(repo, other_paths, HOOK_PRE_PUSH)?;

	if !hook.found() {
		return Ok(HookResult::NoHookFound);
	}

	// If a remote is not named (None or empty), the URL is passed for both arguments
	let remote_name = match remote {
		Some(r) if !r.is_empty() => r,
		_ => url,
	};

	let stdin_data = PrePushRef::try_to_stdin(updates)?;

	hook.run_hook_os_str_with_stdin(
		[remote_name, url],
		Some(stdin_data.as_bytes()),
	)
}

pub enum PrepareCommitMsgSource {
	Message,
	Template,
	Merge,
	Squash,
	Commit(git2::Oid),
}

/// this hook is documented here <https://git-scm.com/docs/githooks#_prepare_commit_msg>
#[allow(clippy::needless_pass_by_value)]
pub fn hooks_prepare_commit_msg(
	repo: &Repository,
	other_paths: Option<&[&str]>,
	source: PrepareCommitMsgSource,
	msg: &mut String,
) -> Result<HookResult> {
	let hook =
		HookPaths::new(repo, other_paths, HOOK_PREPARE_COMMIT_MSG)?;

	if !hook.found() {
		return Ok(HookResult::NoHookFound);
	}

	let temp_file = CommitEditMsgFile::create(
		hook.git.join(HOOK_COMMIT_MSG_TEMP_FILE),
		msg.as_bytes(),
	)?;

	let source_str = match source {
		PrepareCommitMsgSource::Message => "message",
		PrepareCommitMsgSource::Template => "template",
		PrepareCommitMsgSource::Merge => "merge",
		PrepareCommitMsgSource::Squash => "squash",
		PrepareCommitMsgSource::Commit(_) => "commit",
	};

	let oid_str = if let PrepareCommitMsgSource::Commit(id) = &source
	{
		Some(id.to_string())
	} else {
		None
	};

	let mut args: Vec<&OsStr> =
		vec![temp_file.path().as_os_str(), OsStr::new(source_str)];

	if let Some(id) = &oid_str {
		args.push(OsStr::new(id));
	}

	let res = hook.run_hook_os_str(args.as_slice())?;

	// load possibly altered msg
	*msg = temp_file.read_back()?;

	Ok(res)
}

#[cfg(test)]
mod tests {
	use super::*;
	use git2_testing::{repo_init, repo_init_bare};
	use pretty_assertions::assert_eq;
	use tempfile::TempDir;

	fn branch_update(
		repo: &Repository,
		remote: Option<&str>,
		branch: &str,
		remote_branch: Option<&str>,
		delete: bool,
	) -> PrePushRef {
		let local_ref = format!("refs/heads/{branch}");
		let local_oid = (!delete).then(|| {
			repo.find_branch(branch, git2::BranchType::Local)
				.unwrap()
				.get()
				.peel_to_commit()
				.unwrap()
				.id()
		});

		let remote_branch = remote_branch.unwrap_or(branch);
		let remote_ref = format!("refs/heads/{remote_branch}");
		let remote_oid = remote.and_then(|remote_name| {
			repo.find_reference(&format!(
				"refs/remotes/{remote_name}/{remote_branch}"
			))
			.ok()
			.and_then(|r| r.peel_to_commit().ok())
			.map(|c| c.id())
		});

		PrePushRef::new(local_ref, local_oid, remote_ref, remote_oid)
	}

	fn head_branch(repo: &Repository) -> String {
		repo.head().unwrap().shorthand().unwrap().to_string()
	}

	#[test]
	fn test_pre_push_ref_format() {
		let zero_oid = "0".repeat(40);
		let oid_a = "a".repeat(40);
		let oid_b = "b".repeat(40);

		// Both oids present
		let update = PrePushRef::new(
			"refs/heads/main",
			Some(git2::Oid::from_str(&oid_a).unwrap()),
			"refs/heads/main",
			Some(git2::Oid::from_str(&oid_b).unwrap()),
		);
		assert_eq!(
			update.to_line(),
			format!(
				"refs/heads/main {oid_a} refs/heads/main {oid_b}"
			)
		);

		// No remote oid (new branch)
		let update = PrePushRef::new(
			"refs/heads/feature",
			Some(git2::Oid::from_str(&oid_a).unwrap()),
			"refs/heads/feature",
			None,
		);
		assert_eq!(
			update.to_line(),
			format!("refs/heads/feature {oid_a} refs/heads/feature {zero_oid}")
		);

		// No local oid (delete)
		let update = PrePushRef::new(
			"refs/heads/old",
			None,
			"refs/heads/old",
			Some(git2::Oid::from_str(&oid_b).unwrap()),
		);
		assert_eq!(
			update.to_line(),
			format!(
				"refs/heads/old {zero_oid} refs/heads/old {oid_b}"
			)
		);

		// to_stdin adds newlines
		let updates = [
			PrePushRef::new(
				"refs/heads/a",
				Some(git2::Oid::from_str(&oid_a).unwrap()),
				"refs/heads/a",
				None,
			),
			PrePushRef::new(
				"refs/heads/b",
				Some(git2::Oid::from_str(&oid_b).unwrap()),
				"refs/heads/b",
				None,
			),
		];
		assert_eq!(
			PrePushRef::to_stdin(&updates),
			format!(
				"refs/heads/a {oid_a} refs/heads/a {zero_oid}\nrefs/heads/b {oid_b} refs/heads/b {zero_oid}\n"
			)
		);
	}

	#[test]
	fn test_smoke() {
		let (_td, repo) = repo_init();

		let mut msg = String::from("test");
		let res = hooks_commit_msg(&repo, None, &mut msg).unwrap();

		assert_eq!(res, HookResult::NoHookFound);

		let hook = b"#!/bin/sh
exit 0
        ";

		create_hook(&repo, HOOK_POST_COMMIT, hook).unwrap();

		let res = hooks_post_commit(&repo, None).unwrap();

		assert!(res.is_successful());
	}

	#[test]
	fn test_hooks_commit_msg_ok() {
		let (_td, repo) = repo_init();

		let hook = b"#!/bin/sh
exit 0
        ";

		create_hook(&repo, HOOK_COMMIT_MSG, hook).unwrap();

		let mut msg = String::from("test");
		let res = hooks_commit_msg(&repo, None, &mut msg).unwrap();

		assert!(res.is_successful());

		assert_eq!(msg, String::from("test"));
	}

	#[test]
	fn test_hooks_commit_msg_with_shell_command_ok() {
		let (_td, repo) = repo_init();

		let hook = br#"#!/bin/sh
COMMIT_MSG="$(cat "$1")"
printf "$COMMIT_MSG" | sed 's/sth/shell_command/g' > "$1"
exit 0
        "#;

		create_hook(&repo, HOOK_COMMIT_MSG, hook).unwrap();

		let mut msg = String::from("test_sth");
		let res = hooks_commit_msg(&repo, None, &mut msg).unwrap();

		assert!(res.is_successful());

		assert_eq!(msg, String::from("test_shell_command"));
	}

	#[test]
	fn test_pre_commit_sh() {
		let (_td, repo) = repo_init();

		let hook = b"#!/bin/sh
exit 0
        ";

		create_hook(&repo, HOOK_PRE_COMMIT, hook).unwrap();
		let res = hooks_pre_commit(&repo, None).unwrap();
		assert!(res.is_successful());
	}

	#[test]
	fn test_hook_with_missing_shebang() {
		const TEXT: &str = "Hello, world!";

		let (_td, repo) = repo_init();

		let hook = b"echo \"$@\"\nexit 42";

		create_hook(&repo, HOOK_PRE_COMMIT, hook).unwrap();

		let hook =
			HookPaths::new(&repo, None, HOOK_PRE_COMMIT).unwrap();

		assert!(hook.found());

		let result = hook.run_hook(&[TEXT]).unwrap();

		let HookResult::Run(response) = result else {
			unreachable!("run_hook should've run");
		};

		let stdout = response.stdout.as_str().trim_ascii_end();

		assert_eq!(response.code, 42);
		assert_eq!(response.hook, hook.hook);
		assert_eq!(stdout, TEXT, "{:?} != {TEXT:?}", stdout);
		assert_eq!(response.stderr, "");
	}

	#[test]
	fn test_no_hook_found() {
		let (_td, repo) = repo_init();

		let res = hooks_pre_commit(&repo, None).unwrap();
		assert_eq!(res, HookResult::NoHookFound);
	}

	#[test]
	fn test_other_path() {
		let (td, repo) = repo_init();

		let hook = b"#!/bin/sh
exit 0
        ";

		let custom_hooks_path = td.path().join(".myhooks");

		std::fs::create_dir(dbg!(&custom_hooks_path)).unwrap();
		create_hook_in_path(
			dbg!(custom_hooks_path.join(HOOK_PRE_COMMIT).as_path()),
			hook,
		)
		.unwrap();

		let res =
			hooks_pre_commit(&repo, Some(&["../.myhooks"])).unwrap();

		assert!(res.is_successful());
	}

	#[test]
	fn test_other_path_precedence() {
		let (td, repo) = repo_init();

		{
			let hook = b"#!/bin/sh
exit 0
        ";

			create_hook(&repo, HOOK_PRE_COMMIT, hook).unwrap();
		}

		{
			let reject_hook = b"#!/bin/sh
exit 1
        ";

			let custom_hooks_path = td.path().join(".myhooks");
			std::fs::create_dir(dbg!(&custom_hooks_path)).unwrap();
			create_hook_in_path(
				dbg!(custom_hooks_path
					.join(HOOK_PRE_COMMIT)
					.as_path()),
				reject_hook,
			)
			.unwrap();
		}

		let res =
			hooks_pre_commit(&repo, Some(&["../.myhooks"])).unwrap();

		assert!(res.is_successful());
	}

	#[test]
	fn test_pre_commit_fail_sh() {
		let (_td, repo) = repo_init();

		let hook = b"#!/bin/sh
echo 'rejected'
exit 1
        ";

		create_hook(&repo, HOOK_PRE_COMMIT, hook).unwrap();
		let res = hooks_pre_commit(&repo, None).unwrap();
		assert!(!res.is_successful());
	}

	#[test]
	fn test_env_containing_path() {
		const PATH_EXPORT: &str = "export PATH";

		let (_td, repo) = repo_init();

		let hook = b"#!/bin/sh
export
exit 1
        ";

		create_hook(&repo, HOOK_PRE_COMMIT, hook).unwrap();
		let res = hooks_pre_commit(&repo, None).unwrap();

		let HookResult::Run(response) = res else {
			unreachable!()
		};

		assert!(
			response
				.stdout
				.lines()
				.any(|line| line.starts_with(PATH_EXPORT)),
			"Could not find line starting with {PATH_EXPORT:?} in: {:?}",
			response.stdout
		);
	}

	#[test]
	fn test_pre_commit_fail_hookspath() {
		let (_td, repo) = repo_init();
		let hooks = TempDir::new().unwrap();

		let hook = b"#!/bin/sh
echo 'rejected'
exit 1
        ";

		create_hook_in_path(&hooks.path().join("pre-commit"), hook)
			.unwrap();

		repo.config()
			.unwrap()
			.set_str(
				"core.hooksPath",
				hooks.path().as_os_str().to_str().unwrap(),
			)
			.unwrap();

		let res = hooks_pre_commit(&repo, None).unwrap();

		let HookResult::Run(response) = res else {
			unreachable!()
		};

		assert_eq!(response.code, 1);
		assert_eq!(&response.stdout, "rejected\n");
	}

	#[test]
	fn test_pre_commit_fail_bare() {
		let (_td, repo) = repo_init_bare();

		let hook = b"#!/bin/sh
echo 'rejected'
exit 1
        ";

		create_hook(&repo, HOOK_PRE_COMMIT, hook).unwrap();
		let res = hooks_pre_commit(&repo, None).unwrap();
		assert!(!res.is_successful());
	}

	#[test]
	fn test_pre_commit_py() {
		let (_td, repo) = repo_init();

		// mirror how python pre-commit sets itself up
		#[cfg(not(windows))]
		let hook = b"#!/usr/bin/env python3
import sys
sys.exit(0)
        ";
		#[cfg(windows)]
		let hook = b"#!/bin/env python.exe
import sys
sys.exit(0)
        ";

		create_hook(&repo, HOOK_PRE_COMMIT, hook).unwrap();
		let res = hooks_pre_commit(&repo, None).unwrap();
		assert!(res.is_successful(), "{res:?}");
	}

	#[test]
	fn test_pre_commit_fail_py() {
		let (_td, repo) = repo_init();

		// mirror how python pre-commit sets itself up
		#[cfg(not(windows))]
		let hook = b"#!/usr/bin/env python3
import sys
sys.exit(1)
        ";
		#[cfg(windows)]
		let hook = b"#!/bin/env python.exe
import sys
sys.exit(1)
        ";

		create_hook(&repo, HOOK_PRE_COMMIT, hook).unwrap();
		let res = hooks_pre_commit(&repo, None).unwrap();
		assert!(!res.is_successful());
	}

	#[test]
	fn test_hooks_commit_msg_reject() {
		let (_td, repo) = repo_init();

		let hook = b"#!/bin/sh
	echo 'msg' > \"$1\"
	echo 'rejected'
	exit 1
        ";

		create_hook(&repo, HOOK_COMMIT_MSG, hook).unwrap();

		let mut msg = String::from("test");
		let res = hooks_commit_msg(&repo, None, &mut msg).unwrap();

		let HookResult::Run(response) = res else {
			unreachable!()
		};

		assert_eq!(response.code, 1);
		assert_eq!(&response.stdout, "rejected\n");

		assert_eq!(msg, String::from("msg\n"));
	}

	#[test]
	fn test_commit_msg_no_block_but_alter() {
		let (_td, repo) = repo_init();

		let hook = b"#!/bin/sh
echo 'msg' > \"$1\"
exit 0
        ";

		create_hook(&repo, HOOK_COMMIT_MSG, hook).unwrap();

		let mut msg = String::from("test");
		let res = hooks_commit_msg(&repo, None, &mut msg).unwrap();

		assert!(res.is_successful());
		assert_eq!(msg, String::from("msg\n"));
	}

	#[test]
	fn test_hook_pwd_in_bare_without_workdir() {
		let (_td, repo) = repo_init_bare();
		let git_root = repo.path().to_path_buf();

		let hook =
			HookPaths::new(&repo, None, HOOK_POST_COMMIT).unwrap();

		assert_eq!(hook.pwd, git_root);
	}

	#[test]
	fn test_hook_pwd() {
		let (_td, repo) = repo_init();
		let git_root = repo.path().to_path_buf();

		let hook =
			HookPaths::new(&repo, None, HOOK_POST_COMMIT).unwrap();

		assert_eq!(hook.pwd, git_root.parent().unwrap());
	}

	#[test]
	fn test_hooks_prep_commit_msg_success() {
		let (_td, repo) = repo_init();

		let hook = b"#!/bin/sh
echo \"msg:$2\" > \"$1\"
exit 0
        ";

		create_hook(&repo, HOOK_PREPARE_COMMIT_MSG, hook).unwrap();

		let mut msg = String::from("test");
		let res = hooks_prepare_commit_msg(
			&repo,
			None,
			PrepareCommitMsgSource::Message,
			&mut msg,
		)
		.unwrap();

		assert!(res.is_successful());
		assert_eq!(msg, String::from("msg:message\n"));
	}

	#[test]
	fn test_hooks_prep_commit_msg_reject() {
		let (_td, repo) = repo_init();

		let hook = b"#!/bin/sh
echo \"$2,$3\" > \"$1\"
echo 'rejected'
exit 2
        ";

		create_hook(&repo, HOOK_PREPARE_COMMIT_MSG, hook).unwrap();

		let mut msg = String::from("test");
		let res = hooks_prepare_commit_msg(
			&repo,
			None,
			PrepareCommitMsgSource::Commit(git2::Oid::ZERO_SHA1),
			&mut msg,
		)
		.unwrap();

		let HookResult::Run(response) = res else {
			unreachable!()
		};

		assert_eq!(response.code, 2);
		assert_eq!(&response.stdout, "rejected\n");

		assert_eq!(
			msg,
			String::from(
				"commit,0000000000000000000000000000000000000000\n"
			)
		);
	}

	#[test]
	fn test_pre_push_sh() {
		let (_td, repo) = repo_init();

		let hook = b"#!/bin/sh
exit 0
	";

		create_hook(&repo, HOOK_PRE_PUSH, hook).unwrap();

		let branch = head_branch(&repo);
		let updates = [branch_update(
			&repo,
			Some("origin"),
			&branch,
			None,
			false,
		)];

		let res = hooks_pre_push(
			&repo,
			None,
			Some("origin"),
			"https://example.com/repo.git",
			&updates,
		)
		.unwrap();

		assert!(res.is_successful());
	}

	#[test]
	fn test_pre_push_fail_sh() {
		let (_td, repo) = repo_init();

		let hook = b"#!/bin/sh
echo 'failed'
exit 3
	";
		create_hook(&repo, HOOK_PRE_PUSH, hook).unwrap();

		let branch = head_branch(&repo);
		let updates = [branch_update(
			&repo,
			Some("origin"),
			&branch,
			None,
			false,
		)];

		let res = hooks_pre_push(
			&repo,
			None,
			Some("origin"),
			"https://example.com/repo.git",
			&updates,
		)
		.unwrap();
		let HookResult::Run(response) = res else {
			unreachable!()
		};
		assert_eq!(response.code, 3);
		assert_eq!(&response.stdout, "failed\n");
	}

	#[test]
	fn test_pre_push_no_remote_name() {
		let (_td, repo) = repo_init();

		let hook = b"#!/bin/sh
# Verify that when remote is None, URL is passed for both arguments
echo \"arg1=$1 arg2=$2\"
exit 0
	";

		create_hook(&repo, HOOK_PRE_PUSH, hook).unwrap();

		let branch = head_branch(&repo);
		let updates =
			[branch_update(&repo, None, &branch, None, false)];

		let res = hooks_pre_push(
			&repo,
			None,
			None,
			"https://example.com/repo.git",
			&updates,
		)
		.unwrap();

		let HookResult::Run(response) = res else {
			panic!("Expected Run result, got: {res:?}");
		};

		assert!(response.is_successful());
		// When remote is None, URL should be passed for both arguments
		assert_eq!(
			response.stdout,
			"arg1=https://example.com/repo.git arg2=https://example.com/repo.git\n"
		);
	}

	#[test]
	fn test_pre_push_with_arguments() {
		let (_td, repo) = repo_init();

		let hook = b"#!/bin/sh
echo \"remote_name=$1\"
echo \"remote_url=$2\"
exit 0
	";

		create_hook(&repo, HOOK_PRE_PUSH, hook).unwrap();

		let branch = head_branch(&repo);
		let updates = [branch_update(
			&repo,
			Some("origin"),
			&branch,
			None,
			false,
		)];

		let res = hooks_pre_push(
			&repo,
			None,
			Some("origin"),
			"https://example.com/repo.git",
			&updates,
		)
		.unwrap();

		let HookResult::Run(response) = res else {
			unreachable!("Expected Run result, got: {res:?}")
		};

		assert!(response.is_successful());
		assert_eq!(
			response.stdout,
			"remote_name=origin\nremote_url=https://example.com/repo.git\n"
		);
	}

	#[test]
	fn test_pre_push_multiple_updates() {
		let (_td, repo) = repo_init();

		let hook = b"#!/bin/sh
cat
exit 0
	";

		create_hook(&repo, HOOK_PRE_PUSH, hook).unwrap();

		let branch = head_branch(&repo);
		let branch_update = branch_update(
			&repo,
			Some("origin"),
			&branch,
			None,
			false,
		);

		// create a tag to add a second refspec
		let head_commit =
			repo.head().unwrap().peel_to_commit().unwrap();
		repo.tag_lightweight("v1", head_commit.as_object(), false)
			.unwrap();
		let tag_ref = repo.find_reference("refs/tags/v1").unwrap();
		let tag_oid = tag_ref.target().unwrap();
		let tag_update = PrePushRef::new(
			"refs/tags/v1",
			Some(tag_oid),
			"refs/tags/v1",
			None,
		);

		let updates = [branch_update, tag_update];
		let expected_stdin = PrePushRef::to_stdin(&updates);

		let res = hooks_pre_push(
			&repo,
			None,
			Some("origin"),
			"https://example.com/repo.git",
			&updates,
		)
		.unwrap();

		let HookResult::Run(response) = res else {
			unreachable!("Expected Run result, got: {res:?}")
		};

		assert!(
			response.is_successful(),
			"Hook should succeed: stdout {} stderr {}",
			response.stdout,
			response.stderr
		);
		assert_eq!(
			response.stdout, expected_stdin,
			"stdin should include all refspec lines"
		);
	}

	#[test]
	fn test_pre_push_delete_ref_uses_zero_oid() {
		let (_td, repo) = repo_init();

		let hook = b"#!/bin/sh
cat
exit 0
	";

		create_hook(&repo, HOOK_PRE_PUSH, hook).unwrap();

		let branch = head_branch(&repo);
		let updates = [branch_update(
			&repo,
			Some("origin"),
			&branch,
			None,
			true,
		)];
		let expected_stdin = PrePushRef::to_stdin(&updates);

		let res = hooks_pre_push(
			&repo,
			None,
			Some("origin"),
			"https://example.com/repo.git",
			&updates,
		)
		.unwrap();

		let HookResult::Run(response) = res else {
			unreachable!("Expected Run result, got: {res:?}")
		};

		assert!(response.is_successful());
		assert_eq!(response.stdout, expected_stdin);
	}

	#[test]
	fn test_pre_push_stdin() {
		let (_td, repo) = repo_init();

		let hook = b"#!/bin/sh
cat
exit 0
		";

		create_hook(&repo, HOOK_PRE_PUSH, hook).unwrap();

		let branch = head_branch(&repo);
		let updates = [branch_update(
			&repo,
			Some("origin"),
			&branch,
			None,
			false,
		)];
		let expected_stdin = PrePushRef::to_stdin(&updates);

		let res = hooks_pre_push(
			&repo,
			None,
			Some("origin"),
			"https://github.com/user/repo.git",
			&updates,
		)
		.unwrap();

		let HookResult::Run(response) = res else {
			unreachable!("Expected Run result, got: {res:?}")
		};

		assert!(response.is_successful());
		assert_eq!(response.stdout, expected_stdin);
	}

	#[test]
	fn test_pre_push_uses_push_target_remote_not_upstream() {
		let (_td, repo) = repo_init();

		// repo_init() already creates an initial commit on master
		let head = repo.head().unwrap();
		let local_commit = head.target().unwrap();

		// Set up scenario:
		// - Local master is at local_commit (latest)
		// - origin/master exists at local_commit (fully synced - upstream)
		// - backup/master exists at old_commit (behind/different)
		// - Branch tracks origin/master as upstream
		// - We push to "backup" remote
		// - Expected: remote SHA should be old_commit (not origin/master)

		// Create origin/master tracking branch (at same commit as local)
		repo.reference(
			"refs/remotes/origin/master",
			local_commit,
			true,
			"create origin/master",
		)
		.unwrap();

		// Create backup/master at a different commit
		let sig = repo.signature().unwrap();
		let tree_id = {
			let mut index = repo.index().unwrap();
			index.write_tree().unwrap()
		};
		let tree = repo.find_tree(tree_id).unwrap();
		let old_commit = repo
			.commit(None, &sig, &sig, "old backup commit", &tree, &[])
			.unwrap();

		repo.reference(
			"refs/remotes/backup/master",
			old_commit,
			true,
			"create backup/master at old commit",
		)
		.unwrap();

		// Configure upstream to origin
		{
			let mut config = repo.config().unwrap();
			config.set_str("branch.master.remote", "origin").unwrap();
			config
				.set_str("branch.master.merge", "refs/heads/master")
				.unwrap();
		}

		let hook = b"#!/bin/sh
cat
exit 0
";

		create_hook(&repo, HOOK_PRE_PUSH, hook).unwrap();

		let branch = head_branch(&repo);
		let updates = [branch_update(
			&repo,
			Some("backup"),
			&branch,
			None,
			false,
		)];
		let expected_stdin = PrePushRef::to_stdin(&updates);

		let res = hooks_pre_push(
			&repo,
			None,
			Some("backup"),
			"https://github.com/user/backup-repo.git",
			&updates,
		)
		.unwrap();

		let HookResult::Run(response) = res else {
			panic!("Expected Run result, got: {res:?}")
		};

		assert!(response.is_successful());
		assert_eq!(response.stdout, expected_stdin);
	}

	#[test]
	#[cfg(unix)]
	fn t17c_create_hook_mode_0700_and_error_result() {
		use std::os::unix::fs::PermissionsExt;

		let (_td, repo) = repo_init();
		let hook = b"#!/bin/sh\nexit 0\n";

		let path = create_hook(&repo, HOOK_PRE_COMMIT, hook).unwrap();
		let mode =
			std::fs::metadata(&path).unwrap().permissions().mode();
		assert_eq!(mode & 0o777, 0o700);

		let existing_path =
			repo.path().join("hooks").join(HOOK_POST_COMMIT);
		File::create(&existing_path)
			.unwrap()
			.write_all(b"old")
			.unwrap();
		std::fs::set_permissions(
			&existing_path,
			std::fs::Permissions::from_mode(0o644),
		)
		.unwrap();
		assert_eq!(
			std::fs::metadata(&existing_path)
				.unwrap()
				.permissions()
				.mode() & 0o777,
			0o644
		);

		let overwritten =
			create_hook(&repo, HOOK_POST_COMMIT, hook).unwrap();
		assert_eq!(overwritten, existing_path);
		let mode = std::fs::metadata(&overwritten)
			.unwrap()
			.permissions()
			.mode();
		assert_eq!(mode & 0o777, 0o700);

		let missing_dir = repo.path().join("nonexistent-hooks-dir");
		repo.config()
			.unwrap()
			.set_str("core.hooksPath", missing_dir.to_str().unwrap())
			.unwrap();
		let res = create_hook(&repo, HOOK_PRE_COMMIT, hook);
		assert!(res.is_err());
	}

	#[test]
	#[cfg(unix)]
	fn t18b_commit_msg_refuses_symlink_sets_0600_and_cleans_up() {
		use std::os::unix::fs::symlink;

		// (a) Pre-existing symlink is refused without modifying target or symlink
		let (td, repo) = repo_init();
		let hook =
			b"#!/bin/sh\necho 'overwritten' > \"$1\"\nexit 0\n";
		create_hook(&repo, HOOK_COMMIT_MSG, hook).unwrap();
		create_hook(&repo, HOOK_PREPARE_COMMIT_MSG, hook).unwrap();

		let outside_file = td.path().join("outside-target.txt");
		std::fs::write(&outside_file, "untouched").unwrap();
		let temp_file = repo.path().join(HOOK_COMMIT_MSG_TEMP_FILE);
		symlink(&outside_file, &temp_file).unwrap();

		let mut msg = String::from("initial");
		let res = hooks_commit_msg(&repo, None, &mut msg);
		assert!(res.is_err());
		assert_eq!(msg, "initial");
		assert_eq!(
			std::fs::read_to_string(&outside_file).unwrap(),
			"untouched"
		);
		assert!(std::fs::symlink_metadata(&temp_file)
			.unwrap()
			.file_type()
			.is_symlink());

		let res = hooks_prepare_commit_msg(
			&repo,
			None,
			PrepareCommitMsgSource::Message,
			&mut msg,
		);
		assert!(res.is_err());
		assert_eq!(msg, "initial");
		assert_eq!(
			std::fs::read_to_string(&outside_file).unwrap(),
			"untouched"
		);
		assert!(std::fs::symlink_metadata(&temp_file)
			.unwrap()
			.file_type()
			.is_symlink());

		std::fs::remove_file(&temp_file).unwrap();

		// (b) Mode is 0o600 and COMMIT_EDITMSG is cleaned up on success and error
		let mode_hook = b"#!/usr/bin/env python3
import os, stat, sys
mode = stat.S_IMODE(os.lstat(sys.argv[1]).st_mode)
print(f'{mode:04o}')
sys.exit(0)
";
		create_hook(&repo, HOOK_COMMIT_MSG, mode_hook).unwrap();

		let mut msg = String::from("check mode");
		let res = hooks_commit_msg(&repo, None, &mut msg).unwrap();
		let HookResult::Run(response) = res else {
			unreachable!("expected hook run");
		};
		assert!(response.is_successful());
		assert_eq!(response.stdout.trim(), "0600");
		assert!(std::fs::symlink_metadata(&temp_file).is_err());

		let fail_hook = b"#!/bin/sh\nexit 1\n";
		create_hook(&repo, HOOK_COMMIT_MSG, fail_hook).unwrap();
		let res = hooks_commit_msg(&repo, None, &mut msg).unwrap();
		assert!(!res.is_successful());
		assert!(std::fs::symlink_metadata(&temp_file).is_err());

		let err_hook = b"#!/bin/sh\nkill -9 $$\n";
		create_hook(&repo, HOOK_COMMIT_MSG, err_hook).unwrap();
		let res = hooks_commit_msg(&repo, None, &mut msg);
		assert!(res.is_err());
		assert!(std::fs::symlink_metadata(&temp_file).is_err());
	}

	#[test]
	#[cfg(unix)]
	fn t18b_commit_msg_bounded_read_and_non_utf8_prepare() {
		// (a) Hook writing > 1 MiB returns Err, keeps msg unchanged, cleans up
		let (_td, repo) = repo_init();
		let big_hook = b"#!/usr/bin/env python3
import sys
with open(sys.argv[1], 'wb') as f:
    f.write(b'a' * (1024 * 1024 + 1))
";
		create_hook(&repo, HOOK_COMMIT_MSG, big_hook).unwrap();

		let mut msg = String::from("original");
		let res = hooks_commit_msg(&repo, None, &mut msg);
		assert!(res.is_err());
		assert_eq!(msg, "original");
		assert!(std::fs::symlink_metadata(
			repo.path().join(HOOK_COMMIT_MSG_TEMP_FILE)
		)
		.is_err());

		// (b) Hook replacing $1 with a symlink returns Err and keeps msg unchanged
		let outside = repo.path().join("outside_target");
		std::fs::write(&outside, "secret").unwrap();
		let symlink_hook = b"#!/usr/bin/env python3
import os, sys
target = os.path.join(os.path.dirname(sys.argv[1]), 'outside_target')
os.unlink(sys.argv[1])
os.symlink(target, sys.argv[1])
";
		create_hook(&repo, HOOK_COMMIT_MSG, symlink_hook).unwrap();

		let mut msg = String::from("keep-me");
		let res = hooks_commit_msg(&repo, None, &mut msg);
		assert!(res.is_err());
		assert_eq!(msg, "keep-me");
		assert!(std::fs::symlink_metadata(
			repo.path().join(HOOK_COMMIT_MSG_TEMP_FILE)
		)
		.is_err());
		assert_eq!(
			std::fs::read_to_string(&outside).unwrap(),
			"secret"
		);

		// (c) On Linux, prepare-commit-msg works in a repo path with invalid UTF-8 bytes
		#[cfg(target_os = "linux")]
		{
			use std::os::unix::ffi::OsStrExt;

			let td = TempDir::new().unwrap();
			let non_utf8_dir = td
				.path()
				.join(OsStr::from_bytes(b"repo-\xff-nonutf8"));
			std::fs::create_dir(&non_utf8_dir).unwrap();
			let repo = Repository::init(&non_utf8_dir).unwrap();

			let hook = b"#!/bin/sh\nprintf 'prepared:%s\\n' \"$2\" > \"$1\"\nexit 0\n";
			create_hook(&repo, HOOK_PREPARE_COMMIT_MSG, hook)
				.unwrap();

			let mut msg = String::from("draft");
			let res = hooks_prepare_commit_msg(
				&repo,
				None,
				PrepareCommitMsgSource::Message,
				&mut msg,
			)
			.unwrap();
			assert!(res.is_successful());
			assert_eq!(msg, "prepared:message\n");
			assert!(std::fs::symlink_metadata(
				repo.path().join(HOOK_COMMIT_MSG_TEMP_FILE)
			)
			.is_err());
		}
	}

	#[test]
	fn t18c_pre_push_rejects_injected_ref_names() {
		let (_td, repo) = repo_init();
		let sentinel = repo.workdir().unwrap().join("sentinel");
		let hook = b"#!/bin/sh\necho ran > sentinel\nexit 0\n";
		create_hook(&repo, HOOK_PRE_PUSH, hook).unwrap();

		let oid = repo.head().unwrap().target().unwrap();

		let bad_cases = [
			PrePushRef::new(
				"refs/heads/main",
				Some(oid),
				"refs/heads/main\nrefs/heads/evil",
				None,
			),
			PrePushRef::new(
				"refs/heads/a b",
				Some(oid),
				"refs/heads/main",
				None,
			),
			PrePushRef::new(
				"refs/heads/main",
				Some(oid),
				"refs/heads/main\r",
				None,
			),
			PrePushRef::new(
				"refs/heads/main\0",
				Some(oid),
				"refs/heads/main",
				None,
			),
			PrePushRef::new(
				"refs/heads/a..b",
				Some(oid),
				"refs/heads/main",
				None,
			),
		];

		for bad in bad_cases {
			let res = hooks_pre_push(
				&repo,
				None,
				Some("origin"),
				"https://example.com/repo.git",
				&[bad],
			);
			assert!(
				matches!(res, Err(HooksError::InvalidRefName(_))),
				"expected InvalidRefName, got: {res:?}"
			);
			assert!(
				!sentinel.exists(),
				"pre-push hook must not execute for invalid ref names"
			);
		}

		assert!(PrePushRef::new(
			"(delete)",
			None,
			"refs/heads/old",
			None
		)
		.validate()
		.is_ok());

		assert!(matches!(
			PrePushRef::new(
				"(delete)",
				Some(oid),
				"refs/heads/old",
				None
			)
			.validate(),
			Err(HooksError::InvalidRefName(_))
		));
	}
}
