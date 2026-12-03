use crate::error::Result;
use git2::Repository;
use scopetime::scope_time;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

use super::{repository::repo, RepoPath};

// see https://git-scm.com/docs/git-config#Documentation/git-config.txt-statusshowUntrackedFiles
/// represents the `status.showUntrackedFiles` git config state
#[derive(
	Hash, Copy, Clone, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub enum ShowUntrackedFilesConfig {
	///
	#[default]
	No,
	///
	Normal,
	///
	All,
}

impl ShowUntrackedFilesConfig {
	///
	pub const fn include_none(self) -> bool {
		matches!(self, Self::No)
	}

	///
	pub const fn include_untracked(self) -> bool {
		matches!(self, Self::Normal | Self::All)
	}

	///
	pub const fn recurse_untracked_dirs(self) -> bool {
		matches!(self, Self::All)
	}
}

pub fn untracked_files_config_repo(
	repo: &Repository,
) -> Result<ShowUntrackedFilesConfig> {
	let show_untracked_files =
		get_config_string_repo(repo, "status.showUntrackedFiles")?;

	if let Some(show_untracked_files) = show_untracked_files {
		if &show_untracked_files == "no" {
			return Ok(ShowUntrackedFilesConfig::No);
		} else if &show_untracked_files == "normal" {
			return Ok(ShowUntrackedFilesConfig::Normal);
		}
	}

	// This does not reflect how git works according to its docs that say: "If this variable is not
	// specified, it defaults to `normal`."
	//
	// https://git-scm.com/docs/git-config#Documentation/git-config.txt-statusshowUntrackedFiles
	//
	// Note that this might become less relevant over time as more code gets migrated to `gitoxide`
	// because `gitoxide` respects `status.showUntrackedFiles` by default.
	Ok(ShowUntrackedFilesConfig::All)
}

// see https://git-scm.com/docs/git-config#Documentation/git-config.txt-pushdefault
/// represents `push.default` git config
#[derive(PartialEq, Default, Eq)]
pub enum PushDefaultStrategyConfig {
	Nothing,
	Current,
	Upstream,
	#[default]
	Simple,
	Matching,
}

impl FromStr for PushDefaultStrategyConfig {
	type Err = crate::Error;
	fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
		match value {
			"nothing" => Ok(Self::Nothing),
			"current" => Ok(Self::Current),
			"upstream" | "tracking" => Ok(Self::Upstream),
			"simple" => Ok(Self::Simple),
			"matching" => Ok(Self::Matching),
			_ => Err(crate::Error::GitConfig(format!(
				"malformed value for push.default: {value}, must be one of nothing, matching, simple, upstream or current"
			))),
		}
	}
}

pub fn push_default_strategy_config_repo(
	repo: &Repository,
) -> Result<PushDefaultStrategyConfig> {
	(get_config_string_repo(repo, "push.default")?).map_or_else(
		|| Ok(PushDefaultStrategyConfig::default()),
		|entry_str| entry_str.parse(),
	)
}

///
pub fn untracked_files_config(
	repo_path: &RepoPath,
) -> Result<ShowUntrackedFilesConfig> {
	let repo = repo(repo_path)?;
	untracked_files_config_repo(&repo)
}

/// get string from config
pub fn get_config_string(
	repo_path: &RepoPath,
	key: &str,
) -> Result<Option<String>> {
	let repo = repo(repo_path)?;
	get_config_string_repo(&repo, key)
}

/// get string from global/XDG/system git config (excluding repo-local config)
pub fn get_global_config_string(key: &str) -> Result<Option<String>> {
	scope_time!("get_global_config_string");

	let cfg = git2::Config::open_default()?;
	get_config_string_from_config(&cfg, key)
}

const TRUSTED_CONFIG_LEVELS: [git2::ConfigLevel; 4] = [
	git2::ConfigLevel::Global,
	git2::ConfigLevel::XDG,
	git2::ConfigLevel::System,
	git2::ConfigLevel::ProgramData,
];

/// get string from trusted global/XDG/system git config evaluated for
/// `repo_path` (preserving `[includeIf "gitdir:..."]` while ignoring
/// repo-local, worktree, and app config)
pub fn get_trusted_config_string(
	repo_path: &RepoPath,
	key: &str,
) -> Result<Option<String>> {
	scope_time!("get_trusted_config_string");

	let repo = repo(repo_path)?;
	let cfg = repo.config()?;

	for level in TRUSTED_CONFIG_LEVELS {
		let level_cfg = match cfg.open_level(level) {
			Ok(level_cfg) => level_cfg,
			Err(err) if err.code() == git2::ErrorCode::NotFound => {
				continue;
			}
			Err(err) => return Err(err.into()),
		};

		match level_cfg.get_entry(key) {
			Ok(entry) => {
				return if entry.has_value() {
					Ok(entry
						.value()
						.ok()
						.map(std::string::ToString::to_string))
				} else {
					Ok(None)
				};
			}
			Err(err) if err.code() == git2::ErrorCode::NotFound => {}
			Err(err) => return Err(err.into()),
		};
	}

	Ok(None)
}

pub fn get_config_string_repo(
	repo: &Repository,
	key: &str,
) -> Result<Option<String>> {
	scope_time!("get_config_string_repo");

	let cfg = repo.config()?;
	get_config_string_from_config(&cfg, key)
}

fn get_config_string_from_config(
	cfg: &git2::Config,
	key: &str,
) -> Result<Option<String>> {
	// this code doesn't match what the doc says regarding what
	// gets returned when but it actually works
	let entry = match cfg.get_entry(key) {
		Ok(entry) => entry,
		Err(err) if err.code() == git2::ErrorCode::NotFound => {
			return Ok(None);
		}
		Err(err) => return Err(err.into()),
	};

	if entry.has_value() {
		Ok(entry.value().ok().map(std::string::ToString::to_string))
	} else {
		Ok(None)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::sync::tests::repo_init;

	#[test]
	fn test_get_config() {
		let bad_dir_cfg = get_config_string(
			&"oodly_noodly".into(),
			"this.doesnt.exist",
		);
		assert!(bad_dir_cfg.is_err());

		let (_td, repo) = repo_init().unwrap();
		let path = repo.path();
		let rpath = path.as_os_str().to_str().unwrap();
		let bad_cfg =
			get_config_string(&rpath.into(), "this.doesnt.exist");
		assert!(bad_cfg.is_ok());
		assert!(bad_cfg.unwrap().is_none());
		// repo init sets user.name
		let good_cfg = get_config_string(&rpath.into(), "user.name");
		assert!(good_cfg.is_ok());
		assert!(good_cfg.unwrap().is_some());
	}

	#[test]
	fn t17a_global_config_ignores_repo_local() {
		let (_td, repo) = repo_init().unwrap();
		repo.config()
			.unwrap()
			.set_str("gitui.t17a.localonly", "evil-editor")
			.unwrap();

		let rpath: RepoPath =
			repo.path().as_os_str().to_str().unwrap().into();

		assert_eq!(
			get_config_string(&rpath, "gitui.t17a.localonly")
				.unwrap(),
			Some("evil-editor".into())
		);
		assert_eq!(
			crate::sync::get_global_config_string(
				"gitui.t17a.localonly"
			)
			.unwrap(),
			None
		);
	}

	#[test]
	fn t17a_config_reader_reads_standalone_config_file() {
		let td = tempfile::TempDir::new().unwrap();
		let path = td.path().join("gitconfig");
		let mut cfg = git2::Config::open(&path).unwrap();
		cfg.set_str("core.editor", "vi").unwrap();

		assert_eq!(
			get_config_string_from_config(&cfg, "core.editor")
				.unwrap(),
			Some("vi".into())
		);
		assert_eq!(
			get_config_string_from_config(&cfg, "this.doesnt.exist")
				.unwrap(),
			None
		);
	}

	#[cfg(unix)]
	#[test]
	fn t18d_global_config_reads_some_in_isolated_home() {
		const CHILD: &str = "ASYNCGIT_T18D_GLOBAL_CONFIG_CHILD";
		if std::env::var_os(CHILD).is_none() {
			let td = tempfile::TempDir::new().unwrap();
			let home_dir = td.path().join("home");
			let xdg_dir = td.path().join("xdg");
			std::fs::create_dir_all(&home_dir).unwrap();
			std::fs::create_dir_all(&xdg_dir).unwrap();
			std::fs::write(
				home_dir.join(".gitconfig"),
				"[gitui \"t18d\"]\n\tglobalkey = trusted-editor\n",
			)
			.unwrap();

			let status = std::process::Command::new(
				std::env::current_exe().unwrap(),
			)
			.args([
				"--exact",
				"sync::config::tests::t18d_global_config_reads_some_in_isolated_home",
			])
			.env(CHILD, "1")
			.env("HOME", &home_dir)
			.env("XDG_CONFIG_HOME", &xdg_dir)
			.env("GIT_CONFIG_NOSYSTEM", "1")
			.env_remove("GIT_CONFIG_GLOBAL")
			.status()
			.unwrap();
			assert!(status.success(), "child test failed: {status}");
			return;
		}

		assert_eq!(
			get_global_config_string("gitui.t18d.globalkey").unwrap(),
			Some("trusted-editor".into())
		);
		assert_eq!(
			get_global_config_string("gitui.t18d.missingkey")
				.unwrap(),
			None
		);

		let (_td, repo) = repo_init().unwrap();
		repo.config()
			.unwrap()
			.set_str("gitui.t18d.localonly", "evil-local")
			.unwrap();
		assert_eq!(
			get_global_config_string("gitui.t18d.localonly").unwrap(),
			None
		);
	}

	#[cfg(unix)]
	#[test]
	fn t18d_trusted_config_honors_include_if_and_ignores_local() {
		const CHILD: &str = "ASYNCGIT_T18D_TRUSTED_CONFIG_CHILD";
		const REPO_A_ENV: &str = "ASYNCGIT_T18D_REPO_A";
		const REPO_B_ENV: &str = "ASYNCGIT_T18D_REPO_B";

		if std::env::var_os(CHILD).is_none() {
			let td = tempfile::TempDir::new().unwrap();
			let base = td.path().canonicalize().unwrap();
			let home_dir = base.join("home");
			let xdg_dir = base.join("xdg");
			let match_dir = base.join("matched");
			let other_dir = base.join("other");
			let matched_repo_dir = match_dir.join("repo_a");
			let outside_repo_dir = other_dir.join("repo_b");

			std::fs::create_dir_all(&home_dir).unwrap();
			std::fs::create_dir_all(&xdg_dir).unwrap();
			std::fs::create_dir_all(&matched_repo_dir).unwrap();
			std::fs::create_dir_all(&outside_repo_dir).unwrap();

			let inc_file = home_dir.join("matched.gitconfig");
			std::fs::write(
				&inc_file,
				"[gitui \"t18d\"]\n\teditor = include-if-editor\n",
			)
			.unwrap();

			let gitconfig = format!(
				"[gitui \"t18d\"]\n\teditor = base-global\n[includeIf \"gitdir:{}/\"]\n\tpath = {}\n",
				match_dir.display(),
				inc_file.display(),
			);
			std::fs::write(home_dir.join(".gitconfig"), gitconfig)
				.unwrap();

			let matched_repo =
				git2::Repository::init(&matched_repo_dir).unwrap();
			matched_repo
				.config()
				.unwrap()
				.set_str("gitui.t18d.editor", "evil-local")
				.unwrap();

			let outside_repo =
				git2::Repository::init(&outside_repo_dir).unwrap();
			let mut outside_cfg = outside_repo.config().unwrap();
			outside_cfg
				.set_str("gitui.t18d.editor", "evil-local")
				.unwrap();
			outside_cfg
				.set_str("gitui.t18d.localonly", "evil-only")
				.unwrap();

			let status = std::process::Command::new(
				std::env::current_exe().unwrap(),
			)
			.args([
				"--exact",
				"sync::config::tests::t18d_trusted_config_honors_include_if_and_ignores_local",
			])
			.env(CHILD, "1")
			.env(REPO_A_ENV, matched_repo.path())
			.env(REPO_B_ENV, outside_repo.path())
			.env("HOME", &home_dir)
			.env("XDG_CONFIG_HOME", &xdg_dir)
			.env("GIT_CONFIG_NOSYSTEM", "1")
			.env_remove("GIT_CONFIG_GLOBAL")
			.status()
			.unwrap();
			assert!(status.success(), "child test failed: {status}");
			return;
		}

		let matched_path: RepoPath =
			std::env::var(REPO_A_ENV).unwrap().as_str().into();
		let outside_path: RepoPath =
			std::env::var(REPO_B_ENV).unwrap().as_str().into();

		assert_eq!(
			get_trusted_config_string(
				&matched_path,
				"gitui.t18d.editor"
			)
			.unwrap(),
			Some("include-if-editor".into())
		);
		assert_eq!(
			get_config_string(&matched_path, "gitui.t18d.editor")
				.unwrap(),
			Some("evil-local".into())
		);

		assert_eq!(
			get_trusted_config_string(
				&outside_path,
				"gitui.t18d.editor"
			)
			.unwrap(),
			Some("base-global".into())
		);
		assert_eq!(
			get_trusted_config_string(
				&outside_path,
				"gitui.t18d.localonly"
			)
			.unwrap(),
			None
		);
	}
}
