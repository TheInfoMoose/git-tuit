use crate::{
	accessors,
	app::Environment,
	components::{
		command_pump, event_pump, visibility_blocking,
		ChangesComponent, CommandBlocking, CommandInfo, Component,
		DiffComponent, DrawableComponent, EventState,
		FileTreeItemKind,
	},
	keys::{key_match, SharedKeyConfig},
	options::SharedOptions,
	queue::{Action, InternalEvent, NeedsUpdate, Queue, ResetItem},
	strings, try_or_popup,
	ui::{attention_block, style::SharedTheme},
};
use anyhow::Result;
use asyncgit::{
	cached,
	sync::{
		self, status::StatusType, RepoPath, RepoPathRef, RepoState,
	},
	sync::{BranchCompare, CommitId},
	AsyncDiff, AsyncGitNotification, AsyncStatus, DiffParams,
	DiffType, PushType, StatusItem, StatusParams,
};
use crossterm::event::Event;
use itertools::Itertools;
use ratatui::{
	layout::{Alignment, Constraint, Direction, Layout},
	widgets::Paragraph,
};

/// what part of the screen is focused
#[derive(PartialEq)]
enum Focus {
	WorkDir,
	Diff,
	Stage,
}

/// focus can toggle between workdir and stage
impl Focus {
	const fn toggled_focus(&self) -> Self {
		match self {
			Self::WorkDir => Self::Stage,
			Self::Stage => Self::WorkDir,
			Self::Diff => Self::Diff,
		}
	}
}

/// which target are we showing a diff against
#[derive(PartialEq, Copy, Clone)]
enum DiffTarget {
	Stage,
	WorkingDir,
}

struct RemoteStatus {
	has_remote_for_fetch: bool,
	has_remote_for_push: bool,
}

pub struct Status {
	repo: RepoPathRef,
	visible: bool,
	focus: Focus,
	diff_target: DiffTarget,
	index: ChangesComponent,
	index_wd: ChangesComponent,
	diff: DiffComponent,
	remotes: RemoteStatus,
	git_diff: AsyncDiff,
	git_state: RepoState,
	git_status_workdir: AsyncStatus,
	git_status_stage: AsyncStatus,
	git_branch_state: Option<BranchCompare>,
	git_branch_name: cached::BranchName,
	queue: Queue,
	git_action_executed: bool,
	options: SharedOptions,
	key_config: SharedKeyConfig,
	theme: SharedTheme,
}

impl DrawableComponent for Status {
	fn draw(
		&self,
		f: &mut ratatui::Frame,
		rect: ratatui::layout::Rect,
	) -> Result<()> {
		let repo_unclean = self.repo_state_unclean();
		let rects = if repo_unclean {
			Layout::default()
				.direction(Direction::Vertical)
				.constraints(
					[Constraint::Min(1), Constraint::Length(3)]
						.as_ref(),
				)
				.split(rect)
		} else {
			std::rc::Rc::new([rect])
		};

		let chunks = Layout::default()
			.direction(Direction::Horizontal)
			.constraints(
				if self.focus == Focus::Diff {
					[
						Constraint::Percentage(0),
						Constraint::Percentage(100),
					]
				} else {
					[
						Constraint::Percentage(50),
						Constraint::Percentage(50),
					]
				}
				.as_ref(),
			)
			.split(rects[0]);

		let left_chunks = Layout::default()
			.direction(Direction::Vertical)
			.constraints(
				if self.diff_target == DiffTarget::WorkingDir {
					[
						Constraint::Percentage(60),
						Constraint::Percentage(40),
					]
				} else {
					[
						Constraint::Percentage(40),
						Constraint::Percentage(60),
					]
				}
				.as_ref(),
			)
			.split(chunks[0]);

		self.index_wd.draw(f, left_chunks[0])?;
		self.index.draw(f, left_chunks[1])?;
		self.diff.draw(f, chunks[1])?;
		self.draw_branch_state(f, &left_chunks);

		if repo_unclean {
			self.draw_repo_state(f, rects[1]);
		}

		Ok(())
	}
}

impl Status {
	accessors!(self, [index, index_wd, diff]);

	///
	pub fn new(env: &Environment) -> Self {
		let repo_clone = env.repo.borrow().clone();
		Self {
			queue: env.queue.clone(),
			visible: true,
			remotes: RemoteStatus {
				has_remote_for_fetch: false,
				has_remote_for_push: false,
			},
			git_state: RepoState::Clean,
			focus: Focus::WorkDir,
			diff_target: DiffTarget::WorkingDir,
			index_wd: ChangesComponent::new(
				env,
				&strings::title_status(&env.key_config),
				true,
				true,
			),
			index: ChangesComponent::new(
				env,
				&strings::title_index(&env.key_config),
				false,
				false,
			),
			diff: DiffComponent::new(env, false),
			git_diff: AsyncDiff::new(
				repo_clone.clone(),
				&env.sender_git,
			),
			git_status_workdir: AsyncStatus::new(
				repo_clone.clone(),
				env.sender_git.clone(),
			),
			git_status_stage: AsyncStatus::new(
				repo_clone,
				env.sender_git.clone(),
			),
			git_action_executed: false,
			git_branch_state: None,
			git_branch_name: cached::BranchName::new(
				env.repo.clone(),
			),
			key_config: env.key_config.clone(),
			options: env.options.clone(),
			theme: env.theme.clone(),
			repo: env.repo.clone(),
		}
	}

	fn draw_branch_state(
		&self,
		f: &mut ratatui::Frame,
		chunks: &[ratatui::layout::Rect],
	) {
		if let Some(branch_name) = self.git_branch_name.last() {
			let ahead_behind = self
				.git_branch_state
				.as_ref()
				.map_or_else(String::new, |state| {
					format!(
						"\u{2191}{} \u{2193}{} ",
						state.ahead, state.behind,
					)
				});

			let w = Paragraph::new(format!(
				"{ahead_behind}{{{branch_name}}}"
			))
			.alignment(Alignment::Right);

			let mut rect = if self.index_wd.focused() {
				let mut rect = chunks[0];
				rect.y += rect.height.saturating_sub(1);
				rect
			} else {
				chunks[1]
			};

			rect.x += 1;
			rect.width = rect.width.saturating_sub(2);
			rect.height = rect
				.height
				.saturating_sub(rect.height.saturating_sub(1));

			f.render_widget(w, rect);
		}
	}

	fn repo_state_text(repo: &RepoPath, state: &RepoState) -> String {
		match state {
			RepoState::Merge => {
				let ids =
					sync::mergehead_ids(repo).unwrap_or_default();

				format!(
					"Commits: {}",
					ids.iter()
						.map(sync::CommitId::get_short_string)
						.join(",")
				)
			}
			RepoState::Rebase => sync::rebase_progress(repo)
				.map_or_else(
					|_| String::new(),
					|p| {
						format!(
							"Step: {}/{} Current Commit: {}",
							p.current + 1,
							p.steps,
							p.current_commit
								.as_ref()
								.map(CommitId::get_short_string)
								.unwrap_or_default(),
						)
					},
				),
			RepoState::Revert => {
				format!(
					"Revert {}",
					sync::revert_head(repo)
						.ok()
						.as_ref()
						.map(CommitId::get_short_string)
						.unwrap_or_default(),
				)
			}
			_ => format!("{state:?}"),
		}
	}

	fn draw_repo_state(
		&self,
		f: &mut ratatui::Frame,
		r: ratatui::layout::Rect,
	) {
		if self.git_state != RepoState::Clean {
			let txt = Self::repo_state_text(
				&self.repo.borrow(),
				&self.git_state,
			);

			let w = Paragraph::new(txt)
				.block(attention_block(
					&format!("Pending {:?}", self.git_state),
					&self.theme,
				))
				.style(self.theme.text_danger())
				.alignment(Alignment::Left);

			f.render_widget(w, r);
		}
	}

	fn repo_state_unclean(&self) -> bool {
		self.git_state != RepoState::Clean
	}

	fn can_focus_diff(&self) -> bool {
		let file_selected = match self.focus {
			Focus::WorkDir => self.index_wd.is_file_selected(),
			Focus::Stage => self.index.is_file_selected(),
			Focus::Diff => false,
		};

		if !file_selected {
			return false;
		}

		if self.git_diff.is_pending() {
			return true;
		}

		let diff_matches_selection = self
			.selected_path()
			.is_some_and(|sel| self.diff.current() == sel);

		!(diff_matches_selection && self.diff.is_loaded_empty())
	}

	fn is_focus_on_diff(&self) -> bool {
		self.focus == Focus::Diff
	}

	fn switch_focus(&mut self, f: Focus) -> Result<bool> {
		if self.focus != f {
			self.focus = f;

			match self.focus {
				Focus::WorkDir => {
					self.set_diff_target(DiffTarget::WorkingDir);
					self.diff.focus(false);
				}
				Focus::Stage => {
					self.set_diff_target(DiffTarget::Stage);
					self.diff.focus(false);
				}
				Focus::Diff => {
					self.index.focus(false);
					self.index_wd.focus(false);

					self.diff.focus(true);
				}
			}

			self.update_diff()?;

			return Ok(true);
		}

		Ok(false)
	}

	fn set_diff_target(&mut self, target: DiffTarget) {
		self.diff_target = target;
		let is_stage = self.diff_target == DiffTarget::Stage;

		self.index_wd.focus_select(!is_stage);
		self.index.focus_select(is_stage);
	}

	pub fn selected_path(&self) -> Option<(String, bool)> {
		let (idx, is_stage) = match self.diff_target {
			DiffTarget::Stage => (&self.index, true),
			DiffTarget::WorkingDir => (&self.index_wd, false),
		};

		if let Some(item) = idx.selection() {
			if let FileTreeItemKind::File(i) = item.kind {
				return Some((i.path, is_stage));
			}
		}
		None
	}

	///
	pub fn update(&mut self) -> Result<()> {
		let _ = self.git_branch_name.lookup().ok();

		if self.is_visible() {
			let config =
				self.options.borrow().status_show_untracked();

			self.git_diff.refresh()?;
			self.git_status_workdir.fetch(&StatusParams::new(
				StatusType::WorkingDir,
				config,
			))?;
			self.git_status_stage.fetch(&StatusParams::new(
				StatusType::Stage,
				config,
			))?;

			self.git_state = sync::repo_state(&self.repo.borrow())
				.unwrap_or(RepoState::Clean);

			self.check_remotes();
			self.branch_compare();
		}

		Ok(())
	}

	///
	pub fn anything_pending(&self) -> bool {
		self.git_diff.is_pending()
			|| self.git_status_stage.is_pending()
			|| self.git_status_workdir.is_pending()
	}

	fn check_remotes(&mut self) {
		self.remotes.has_remote_for_fetch =
			sync::get_default_remote_for_fetch(
				&self.repo.borrow().clone(),
			)
			.is_ok();
		self.remotes.has_remote_for_push =
			sync::get_default_remote_for_push(
				&self.repo.borrow().clone(),
			)
			.is_ok();
	}

	///
	pub fn update_git(
		&mut self,
		ev: AsyncGitNotification,
	) -> Result<()> {
		if !self.is_visible() {
			return Ok(());
		}

		match ev {
			AsyncGitNotification::Diff => self.update_diff()?,
			AsyncGitNotification::Status => self.update_status()?,
			AsyncGitNotification::Branches => self.check_remotes(),
			AsyncGitNotification::Push
			| AsyncGitNotification::Pull
			| AsyncGitNotification::CommitFiles => {
				self.branch_compare();
			}
			_ => (),
		}

		Ok(())
	}

	pub fn get_files_changes(&self) -> Result<Vec<StatusItem>> {
		Ok(self.git_status_stage.last()?.items)
	}

	fn update_status(&mut self) -> Result<()> {
		let stage_status = self.git_status_stage.last()?;
		self.index.set_items(&stage_status.items)?;

		let workdir_status = self.git_status_workdir.last()?;
		self.index_wd.set_items(&workdir_status.items)?;

		self.update_diff()?;

		if self.git_action_executed {
			self.git_action_executed = false;

			if self.focus == Focus::WorkDir
				&& workdir_status.items.is_empty()
				&& !stage_status.items.is_empty()
			{
				self.switch_focus(Focus::Stage)?;
			} else if self.focus == Focus::Stage
				&& stage_status.items.is_empty()
			{
				self.switch_focus(Focus::WorkDir)?;
			}
		}

		Ok(())
	}

	///
	pub fn update_diff(&mut self) -> Result<()> {
		if let Some((path, is_stage)) = self.selected_path() {
			let diff_type = if is_stage {
				DiffType::Stage
			} else {
				DiffType::WorkDir
			};

			let diff_params = DiffParams {
				path: path.clone(),
				diff_type,
				options: self.options.borrow().diff_options(),
			};

			if self.diff.current() == (path.clone(), is_stage) {
				// we are already showing a diff of the right file
				// maybe the diff changed (outside file change)
				if let Some((params, last)) = self.git_diff.last()? {
					if params == diff_params {
						// all params match, so we might need to update
						self.diff.update(path, is_stage, last);
					} else {
						// params changed, we need to request the right diff
						self.request_diff(
							diff_params,
							path,
							is_stage,
						)?;
					}
				}
			} else {
				// we dont show the right diff right now, so we need to request
				self.request_diff(diff_params, path, is_stage)?;
			}
		} else {
			self.diff.clear(false);
		}

		if self.focus == Focus::Diff && self.diff.is_empty() {
			let target_focus = match self.diff_target {
				DiffTarget::Stage => Focus::Stage,
				DiffTarget::WorkingDir => Focus::WorkDir,
			};
			self.switch_focus(target_focus)?;
		}

		Ok(())
	}

	fn request_diff(
		&mut self,
		diff_params: DiffParams,
		path: String,
		is_stage: bool,
	) -> Result<(), anyhow::Error> {
		if let Some(diff) = self.git_diff.request(diff_params)? {
			self.diff.update(path, is_stage, diff);
		} else {
			self.diff.clear(true);
		}

		Ok(())
	}

	/// called after confirmation
	pub fn reset(&self, item: &ResetItem) -> bool {
		if let Err(e) = sync::reset_workdir(
			&self.repo.borrow(),
			item.path.as_str(),
		) {
			self.queue.push(InternalEvent::ShowErrorMsg(format!(
				"reset failed:\n{e}"
			)));

			false
		} else {
			true
		}
	}

	pub fn last_file_moved(&mut self) -> Result<()> {
		if !self.is_focus_on_diff() && self.is_visible() {
			self.switch_focus(self.focus.toggled_focus())?;
		}
		Ok(())
	}

	fn push(&self, force: bool) {
		let allowed = if force {
			self.can_force_push()
		} else {
			self.can_push()
		};
		if allowed {
			if let Some(branch) = self.git_branch_name.last() {
				if force {
					match crate::popups::PushPopup::resolve_branch_remote(
						&self.repo.borrow(),
						&branch,
					) {
						Ok(remote) => {
							self.queue.push(
								InternalEvent::ConfirmAction(
									Action::ForcePush(
										branch, remote, force,
									),
								),
							);
						}
						Err(err) => {
							self.queue.push(
								InternalEvent::ShowErrorMsg(format!(
									"push failed:\n{err}"
								)),
							);
						}
					}
				} else {
					self.queue.push(InternalEvent::Push(
						branch,
						PushType::Branch,
						force,
						false,
					));
				}
			}
		}
	}

	fn fetch(&self) {
		if self.can_fetch() {
			self.queue.push(InternalEvent::FetchRemotes);
		}
	}

	fn pull(&self) {
		if let Some(branch) = self.git_branch_name.last() {
			self.queue.push(InternalEvent::Pull(branch));
		}
	}

	fn undo_last_commit(&self) {
		match sync::undo_last_commit_target(&self.repo.borrow()) {
			Ok((id, subject)) => {
				self.queue.push(InternalEvent::ConfirmAction(
					Action::UndoCommit { id, subject },
				));
			}
			Err(e) => {
				self.queue.push(InternalEvent::ShowErrorMsg(
					format!("cannot undo commit:\n{e}"),
				));
			}
		}
	}

	fn can_undo_commit(&self) -> bool {
		!self.is_focus_on_diff()
			&& !self.repo_state_unclean()
			&& sync::repo_state(&self.repo.borrow())
				.is_ok_and(|s| s == RepoState::Clean)
	}

	fn branch_compare(&mut self) {
		self.git_branch_state =
			self.git_branch_name.last().and_then(|branch| {
				sync::branch_compare_upstream(
					&self.repo.borrow(),
					branch.as_str(),
				)
				.ok()
			});
	}

	fn has_pushable_branch(&self) -> bool {
		let has_branch = self
			.git_branch_name
			.last()
			.is_some_and(|branch| branch != "HEAD");

		has_branch && self.remotes.has_remote_for_push
	}

	fn can_push(&self) -> bool {
		let is_ahead = self
			.git_branch_state
			.as_ref()
			.is_none_or(|state| state.ahead > 0);

		is_ahead && self.has_pushable_branch()
	}

	fn can_force_push(&self) -> bool {
		let differs_from_upstream = self
			.git_branch_state
			.as_ref()
			.is_none_or(|state| state.ahead > 0 || state.behind > 0);

		differs_from_upstream && self.has_pushable_branch()
	}

	const fn can_fetch(&self) -> bool {
		self.remotes.has_remote_for_fetch
	}

	const fn can_pull(&self) -> bool {
		self.remotes.has_remote_for_fetch
			&& self.git_branch_state.is_some()
	}

	fn can_abort_merge(&self) -> bool {
		self.git_state == RepoState::Merge
	}

	fn pending_rebase(&self) -> bool {
		self.git_state == RepoState::Rebase
	}

	fn pending_revert(&self) -> bool {
		self.git_state == RepoState::Revert
	}

	pub fn revert_pending_state(&self) {
		try_or_popup!(
			self,
			"revert pending state",
			sync::abort_pending_state(&self.repo.borrow())
		);
	}

	pub fn abort_rebase(&self) {
		try_or_popup!(
			self,
			"abort rebase",
			sync::abort_pending_rebase(&self.repo.borrow())
		);
	}

	fn continue_rebase(&self) {
		try_or_popup!(
			self,
			"continue rebase",
			sync::continue_pending_rebase(&self.repo.borrow())
		);
	}

	fn commands_nav(
		&self,
		out: &mut Vec<CommandInfo>,
		force_all: bool,
	) {
		let focus_on_diff = self.is_focus_on_diff();
		out.push(
			CommandInfo::new(
				strings::commands::close_popup(&self.key_config),
				true,
				(self.visible && focus_on_diff) || force_all,
			)
			.order(strings::order::NAV),
		);
		out.push(
			CommandInfo::new(
				strings::commands::diff_focus_right(&self.key_config),
				self.can_focus_diff(),
				(self.visible && !focus_on_diff) || force_all,
			)
			.order(strings::order::NAV),
		);
		out.push(
			CommandInfo::new(
				strings::commands::select_staging(&self.key_config),
				!focus_on_diff,
				(self.visible
					&& !focus_on_diff
					&& self.focus == Focus::WorkDir)
					|| force_all,
			)
			.order(strings::order::NAV),
		);
		out.push(
			CommandInfo::new(
				strings::commands::select_unstaged(&self.key_config),
				!focus_on_diff,
				(self.visible
					&& !focus_on_diff
					&& self.focus == Focus::Stage)
					|| force_all,
			)
			.order(strings::order::NAV),
		);
	}

	fn can_commit(&self) -> bool {
		self.index.focused()
			&& !self.index.is_empty()
			&& !self.pending_rebase()
	}
}

impl Component for Status {
	fn commands(
		&self,
		out: &mut Vec<CommandInfo>,
		force_all: bool,
	) -> CommandBlocking {
		let focus_on_diff = self.is_focus_on_diff();

		if self.visible || force_all {
			command_pump(
				out,
				force_all,
				self.components().as_slice(),
			);

			out.push(
				CommandInfo::new(
					strings::commands::commit_open(&self.key_config),
					true,
					self.can_commit() || force_all,
				)
				.order(-1),
			);

			out.push(CommandInfo::new(
				strings::commands::open_branch_select_popup(
					&self.key_config,
				),
				true,
				!focus_on_diff,
			));

			out.push(CommandInfo::new(
				strings::commands::status_push(&self.key_config),
				self.can_push(),
				!focus_on_diff,
			));
			out.push(CommandInfo::new(
				strings::commands::status_force_push(
					&self.key_config,
				),
				true,
				self.can_force_push() && !focus_on_diff,
			));

			out.push(CommandInfo::new(
				strings::commands::status_fetch(&self.key_config),
				self.can_fetch(),
				!focus_on_diff,
			));
			out.push(CommandInfo::new(
				strings::commands::status_pull(&self.key_config),
				self.can_pull(),
				!focus_on_diff,
			));

			let can_undo = self.can_undo_commit();
			out.push(CommandInfo::new(
				strings::commands::undo_commit(&self.key_config),
				can_undo,
				can_undo || force_all,
			));

			out.push(CommandInfo::new(
				strings::commands::abort_merge(&self.key_config),
				true,
				self.can_abort_merge() || force_all,
			));

			out.push(CommandInfo::new(
				strings::commands::continue_rebase(&self.key_config),
				true,
				self.pending_rebase() || force_all,
			));

			out.push(CommandInfo::new(
				strings::commands::abort_rebase(&self.key_config),
				true,
				self.pending_rebase() || force_all,
			));

			out.push(CommandInfo::new(
				strings::commands::abort_revert(&self.key_config),
				true,
				self.pending_revert() || force_all,
			));

			out.push(CommandInfo::new(
				strings::commands::view_submodules(&self.key_config),
				true,
				true,
			));
		}

		self.commands_nav(out, force_all);

		visibility_blocking(self)
	}

	#[allow(clippy::too_many_lines, clippy::cognitive_complexity)]
	fn event(
		&mut self,
		ev: &crossterm::event::Event,
	) -> Result<EventState> {
		if self.visible {
			if event_pump(ev, self.components_mut().as_mut_slice())?
				.is_consumed()
			{
				self.git_action_executed = true;
				return Ok(EventState::Consumed);
			}

			if let Event::Key(k) = ev {
				return if key_match(
					k,
					self.key_config.keys.open_commit,
				) && self.can_commit()
				{
					self.queue.push(InternalEvent::OpenCommit);
					Ok(EventState::Consumed)
				} else if key_match(
					k,
					self.key_config.keys.toggle_workarea,
				) && !self.is_focus_on_diff()
				{
					self.switch_focus(self.focus.toggled_focus())
						.map(Into::into)
				} else if key_match(
					k,
					self.key_config.keys.move_right,
				) && self.can_focus_diff()
				{
					self.switch_focus(Focus::Diff).map(Into::into)
				} else if key_match(
					k,
					self.key_config.keys.exit_popup,
				) {
					self.switch_focus(match self.diff_target {
						DiffTarget::Stage => Focus::Stage,
						DiffTarget::WorkingDir => Focus::WorkDir,
					})
					.map(Into::into)
				} else if key_match(k, self.key_config.keys.move_down)
					&& self.focus == Focus::WorkDir
					&& !self.index.is_empty()
				{
					self.switch_focus(Focus::Stage).map(Into::into)
				} else if key_match(k, self.key_config.keys.move_up)
					&& self.focus == Focus::Stage
					&& !self.index_wd.is_empty()
				{
					self.switch_focus(Focus::WorkDir).map(Into::into)
				} else if key_match(
					k,
					self.key_config.keys.select_branch,
				) && !self.is_focus_on_diff()
				{
					self.queue.push(InternalEvent::SelectBranch);
					Ok(EventState::Consumed)
				} else if key_match(
					k,
					self.key_config.keys.force_push,
				) && !self.is_focus_on_diff()
					&& self.can_force_push()
				{
					self.push(true);
					Ok(EventState::Consumed)
				} else if key_match(k, self.key_config.keys.push)
					&& !self.is_focus_on_diff()
				{
					self.push(false);
					Ok(EventState::Consumed)
				} else if key_match(k, self.key_config.keys.fetch)
					&& !self.is_focus_on_diff()
					&& self.can_fetch()
				{
					self.fetch();
					Ok(EventState::Consumed)
				} else if key_match(k, self.key_config.keys.pull)
					&& !self.is_focus_on_diff()
					&& self.can_pull()
				{
					self.pull();
					Ok(EventState::Consumed)
				} else if key_match(
					k,
					self.key_config.keys.undo_commit,
				) && self.can_undo_commit()
				{
					self.undo_last_commit();
					Ok(EventState::Consumed)
				} else if key_match(
					k,
					self.key_config.keys.abort_merge,
				) {
					if self.can_abort_merge() {
						self.queue.push(
							InternalEvent::ConfirmAction(
								Action::AbortMerge,
							),
						);
					} else if self.pending_rebase() {
						self.queue.push(
							InternalEvent::ConfirmAction(
								Action::AbortRebase,
							),
						);
					} else if self.pending_revert() {
						self.queue.push(
							InternalEvent::ConfirmAction(
								Action::AbortRevert,
							),
						);
					}

					Ok(EventState::Consumed)
				} else if key_match(
					k,
					self.key_config.keys.rebase_branch,
				) && self.pending_rebase()
				{
					self.continue_rebase();
					self.queue.push(InternalEvent::Update(
						NeedsUpdate::ALL,
					));
					Ok(EventState::Consumed)
				} else if key_match(
					k,
					self.key_config.keys.view_submodules,
				) {
					self.queue.push(InternalEvent::ViewSubmodules);
					Ok(EventState::Consumed)
				} else {
					Ok(EventState::NotConsumed)
				};
			}
		}

		Ok(EventState::NotConsumed)
	}

	fn is_visible(&self) -> bool {
		self.visible
	}

	fn hide(&mut self) {
		self.visible = false;

		self.index.hide();
		self.index_wd.hide();
	}

	fn show(&mut self) -> Result<()> {
		self.visible = true;
		self.index.show()?;
		self.index_wd.show()?;

		self.update()?;

		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use asyncgit::StatusItemType;
	use crossbeam_channel::{unbounded, Receiver};
	use crossterm::event::{Event, KeyEvent};
	use std::{cell::RefCell, time::Duration};

	fn env_for_repo(
		path: &std::path::Path,
	) -> (Environment, Receiver<AsyncGitNotification>) {
		let mut env = Environment::test_env();
		let (tx, rx) = unbounded();
		env.sender_git = tx;
		env.repo = RefCell::new(RepoPath::Path(path.to_path_buf()));
		(env, rx)
	}

	fn drain_pending(
		status: &Status,
		rx: &Receiver<AsyncGitNotification>,
	) {
		while status.anything_pending() {
			if rx.recv_timeout(Duration::from_secs(2)).is_err() {
				break;
			}
		}

		assert!(
			!status.anything_pending(),
			"timed out waiting for pending async git work"
		);
	}

	#[test]
	fn t7j_focus_leaves_only_loaded_empty_diff() {
		let (td, _repo) = git2_testing::repo_init();
		let (env, rx) = env_for_repo(td.path());
		let mut status = Status::new(&env);

		let item = |path: &str| StatusItem {
			path: String::from(path),
			status: StatusItemType::Modified,
		};

		// Stage: switch to Focus::Stage while empty so entering Focus::Diff
		// issues the first AsyncDiff::request for a fresh item.
		status.switch_focus(Focus::Stage).unwrap();
		status
			.index
			.set_items(&[item("staged_loaded.txt")])
			.unwrap();
		status.switch_focus(Focus::Diff).unwrap();
		assert!(status.is_focus_on_diff());

		// Loaded empty diff leaves Focus::Diff and returns to Focus::Stage.
		drain_pending(&status, &rx);
		status.update_diff().unwrap();
		assert!(!status.is_focus_on_diff());
		assert!(status.focus == Focus::Stage);
		assert!(status.index.focused());

		// Stage: cleared file list while pending returns to Focus::Stage.
		status
			.index
			.set_items(&[item("staged_cleared.txt")])
			.unwrap();
		status.switch_focus(Focus::Diff).unwrap();
		assert!(status.is_focus_on_diff());
		status.index.set_items(&[]).unwrap();
		status.update_diff().unwrap();
		assert!(!status.is_focus_on_diff());
		assert!(status.focus == Focus::Stage);
		assert!(status.index.focused());
		drain_pending(&status, &rx);

		// WorkDir: switch to Focus::WorkDir while empty so entering Focus::Diff
		// issues the first AsyncDiff::request for a fresh item.
		status.switch_focus(Focus::WorkDir).unwrap();
		status
			.index_wd
			.set_items(&[item("workdir_loaded.txt")])
			.unwrap();
		status.switch_focus(Focus::Diff).unwrap();
		assert!(status.is_focus_on_diff());

		// Loaded empty diff leaves Focus::Diff and returns to Focus::WorkDir.
		drain_pending(&status, &rx);
		status.update_diff().unwrap();
		assert!(!status.is_focus_on_diff());
		assert!(status.focus == Focus::WorkDir);
		assert!(status.index_wd.focused());

		// WorkDir: cleared file list while pending returns to Focus::WorkDir.
		status
			.index_wd
			.set_items(&[item("workdir_cleared.txt")])
			.unwrap();
		status.switch_focus(Focus::Diff).unwrap();
		assert!(status.is_focus_on_diff());
		status.index_wd.set_items(&[]).unwrap();
		status.update_diff().unwrap();
		assert!(!status.is_focus_on_diff());
		assert!(status.focus == Focus::WorkDir);
		assert!(status.index_wd.focused());

		drain_pending(&status, &rx);
		assert!(!status.anything_pending());
	}

	#[test]
	fn t7j_fetch_without_upstream() {
		let (td, repo) = git2_testing::repo_init();
		repo.remote("origin", "https://example.com/repo.git")
			.unwrap();

		let (env, rx) = env_for_repo(td.path());
		let mut status = Status::new(&env);
		status.show().unwrap();
		drain_pending(&status, &rx);

		assert!(status.can_fetch());

		let mut cmds = Vec::new();
		status.commands(&mut cmds, false);
		let fetch_cmd = cmds
			.iter()
			.find(|c| {
				c.text
					== strings::commands::status_fetch(
						&env.key_config,
					)
			})
			.unwrap();
		let pull_cmd = cmds
			.iter()
			.find(|c| {
				c.text
					== strings::commands::status_pull(&env.key_config)
			})
			.unwrap();
		assert!(fetch_cmd.enabled);
		assert!(!pull_cmd.enabled);

		let fetch_key = env.key_config.keys.fetch;
		let fetch_ev = Event::Key(KeyEvent::new(
			fetch_key.code,
			fetch_key.modifiers,
		));
		assert!(status.event(&fetch_ev).unwrap().is_consumed());
		assert!(matches!(
			env.queue.pop(),
			Some(InternalEvent::FetchRemotes)
		));

		let pull_key = env.key_config.keys.pull;
		let pull_ev = Event::Key(KeyEvent::new(
			pull_key.code,
			pull_key.modifiers,
		));
		assert!(!status.event(&pull_ev).unwrap().is_consumed());
		assert!(env.queue.pop().is_none());
	}

	#[test]
	fn t7j_no_push_when_detached() {
		let (td, repo) = git2_testing::repo_init();
		repo.remote("origin", "https://example.com/repo.git")
			.unwrap();
		let head_id = repo.head().unwrap().target().unwrap();
		repo.set_head_detached(head_id).unwrap();

		let (env, rx) = env_for_repo(td.path());
		let mut status = Status::new(&env);
		status.show().unwrap();
		drain_pending(&status, &rx);

		assert!(!status.can_push());

		let mut cmds = Vec::new();
		status.commands(&mut cmds, false);
		let push_cmd = cmds
			.iter()
			.find(|c| {
				c.text
					== strings::commands::status_push(&env.key_config)
			})
			.unwrap();
		assert!(!push_cmd.enabled);

		let push_key = env.key_config.keys.push;
		let push_ev = Event::Key(KeyEvent::new(
			push_key.code,
			push_key.modifiers,
		));
		status.event(&push_ev).unwrap();
		assert!(env.queue.pop().is_none());
	}

	#[test]
	fn t7n_zero_line_diff_returns_focus() {
		let (td, _repo) = git2_testing::repo_init();
		let empty_path = td.path().join("empty.txt");
		std::fs::write(&empty_path, b"").unwrap();

		let (env, rx) = env_for_repo(td.path());
		let mut status = Status::new(&env);
		status.show().unwrap();
		drain_pending(&status, &rx);
		status.update_status().unwrap();

		// Focus diff on the empty untracked file (WorkDir).
		status.switch_focus(Focus::Diff).unwrap();
		drain_pending(&status, &rx);
		status.update_diff().unwrap();

		assert!(!status.is_focus_on_diff());
		assert!(status.focus == Focus::WorkDir);
		assert!(status.index_wd.focused());

		// Stage the empty file and verify focus returns to Stage.
		sync::stage_add_file(
			&env.repo.borrow(),
			std::path::Path::new("empty.txt"),
		)
		.unwrap();
		status.update().unwrap();
		drain_pending(&status, &rx);
		status.update_status().unwrap();
		status.switch_focus(Focus::Stage).unwrap();
		status.switch_focus(Focus::Diff).unwrap();
		drain_pending(&status, &rx);
		status.update_diff().unwrap();

		assert!(!status.is_focus_on_diff());
		assert!(status.focus == Focus::Stage);
		assert!(status.index.focused());
	}

	fn init_branch_with_upstream(
		ahead: usize,
		behind: usize,
	) -> (tempfile::TempDir, tempfile::TempDir) {
		let (bare_td, _bare_repo) = git2_testing::repo_init_bare();
		let (td, repo) = git2_testing::repo_init();
		let branch_name =
			repo.head().unwrap().shorthand().unwrap().to_string();
		let base_oid = repo.head().unwrap().target().unwrap();
		repo.remote("origin", bare_td.path().to_str().unwrap())
			.unwrap();

		let remote_ref = format!("refs/remotes/origin/{branch_name}");
		let sig = repo.signature().unwrap();
		let mut remote_oid = base_oid;
		for i in 0..behind {
			let parent = repo.find_commit(remote_oid).unwrap();
			let tree = parent.tree().unwrap();
			remote_oid = repo
				.commit(
					None,
					&sig,
					&sig,
					&format!("remote {i}"),
					&tree,
					&[&parent],
				)
				.unwrap();
		}
		repo.reference(&remote_ref, remote_oid, true, "test")
			.unwrap();
		{
			let mut cfg = repo.config().unwrap();
			cfg.set_str(
				&format!("branch.{branch_name}.remote"),
				"origin",
			)
			.unwrap();
			cfg.set_str(
				&format!("branch.{branch_name}.merge"),
				&format!("refs/heads/{branch_name}"),
			)
			.unwrap();
		}

		let mut local_oid = base_oid;
		for i in 0..ahead {
			let parent = repo.find_commit(local_oid).unwrap();
			let tree = parent.tree().unwrap();
			local_oid = repo
				.commit(
					Some("HEAD"),
					&sig,
					&sig,
					&format!("local {i}"),
					&tree,
					&[&parent],
				)
				.unwrap();
		}

		(bare_td, td)
	}

	#[test]
	fn t8f_force_push_when_behind() {
		let (_bare_td, td) = init_branch_with_upstream(0, 1);
		let (env, rx) = env_for_repo(td.path());
		let mut status = Status::new(&env);
		status.show().unwrap();
		drain_pending(&status, &rx);

		let mut cmds = Vec::new();
		status.commands(&mut cmds, false);
		let fp_cmd = cmds
			.iter()
			.find(|c| {
				c.text
					== strings::commands::status_force_push(
						&env.key_config,
					)
			})
			.unwrap();
		assert!(
			fp_cmd.enabled && fp_cmd.show_in_quickbar(),
			"force-push hint must be offered when behind upstream"
		);

		let key = env.key_config.keys.force_push;
		let ev = Event::Key(KeyEvent::new(key.code, key.modifiers));
		assert!(status.event(&ev).unwrap().is_consumed());
		assert!(
			matches!(
				env.queue.pop(),
				Some(InternalEvent::ConfirmAction(
					Action::ForcePush(..)
				))
			),
			"force-push key when behind must open confirmation"
		);
	}

	#[test]
	fn t8f_force_push_when_ahead() {
		for (ahead, behind, label) in
			[(1, 0, "ahead"), (1, 1, "diverged")]
		{
			let (_bare_td, td) =
				init_branch_with_upstream(ahead, behind);
			let (env, rx) = env_for_repo(td.path());
			let mut status = Status::new(&env);
			status.show().unwrap();
			drain_pending(&status, &rx);

			let mut cmds = Vec::new();
			status.commands(&mut cmds, false);
			let fp_cmd = cmds
				.iter()
				.find(|c| {
					c.text
						== strings::commands::status_force_push(
							&env.key_config,
						)
				})
				.unwrap();
			assert!(
				fp_cmd.enabled && fp_cmd.show_in_quickbar(),
				"force-push hint must be offered when {label}"
			);

			let key = env.key_config.keys.force_push;
			let ev =
				Event::Key(KeyEvent::new(key.code, key.modifiers));
			assert!(status.event(&ev).unwrap().is_consumed());
			assert!(
				matches!(
					env.queue.pop(),
					Some(InternalEvent::ConfirmAction(
						Action::ForcePush(..)
					))
				),
				"force-push key when {label} must open confirmation"
			);
		}
	}

	#[test]
	fn t8f_no_force_push_when_equal() {
		let (_bare_td, td) = init_branch_with_upstream(0, 0);
		let (env, rx) = env_for_repo(td.path());
		let mut status = Status::new(&env);
		status.show().unwrap();
		drain_pending(&status, &rx);

		let mut cmds = Vec::new();
		status.commands(&mut cmds, false);
		let fp_cmd = cmds
			.iter()
			.find(|c| {
				c.text
					== strings::commands::status_force_push(
						&env.key_config,
					)
			})
			.unwrap();
		assert!(
			!fp_cmd.show_in_quickbar(),
			"force-push hint must not be offered when equal to upstream"
		);

		let key = env.key_config.keys.force_push;
		let ev = Event::Key(KeyEvent::new(key.code, key.modifiers));
		assert!(!status.event(&ev).unwrap().is_consumed());
		assert!(env.queue.pop().is_none());
	}

	#[test]
	fn t8f_no_normal_push_when_behind() {
		let (_bare_td, td) = init_branch_with_upstream(0, 1);
		let (env, rx) = env_for_repo(td.path());
		let mut status = Status::new(&env);
		status.show().unwrap();
		drain_pending(&status, &rx);

		let mut cmds = Vec::new();
		status.commands(&mut cmds, false);
		let push_cmd = cmds
			.iter()
			.find(|c| {
				c.text
					== strings::commands::status_push(&env.key_config)
			})
			.unwrap();
		assert!(
			!push_cmd.enabled,
			"normal push must not be offered when only behind upstream"
		);

		let key = env.key_config.keys.push;
		let ev = Event::Key(KeyEvent::new(key.code, key.modifiers));
		status.event(&ev).unwrap();
		assert!(
			env.queue.pop().is_none(),
			"normal push key must do nothing when only behind upstream"
		);
	}

	#[test]
	fn t8l_zero_line_diff_not_focusable() {
		let (td, _repo) = git2_testing::repo_init();
		std::fs::write(td.path().join("empty.txt"), b"").unwrap();

		let (env, rx) = env_for_repo(td.path());
		let mut status = Status::new(&env);
		status.show().unwrap();
		drain_pending(&status, &rx);
		status.update_status().unwrap();
		drain_pending(&status, &rx);
		status.update_diff().unwrap();

		let mut cmds = Vec::new();
		status.commands(&mut cmds, false);
		let diff_cmd = cmds
			.iter()
			.find(|c| {
				c.text
					== strings::commands::diff_focus_right(
						&env.key_config,
					)
			})
			.unwrap();
		assert!(
			!diff_cmd.enabled,
			"focus-diff hint must be disabled for loaded zero-line diff"
		);

		let right = env.key_config.keys.move_right;
		let ev =
			Event::Key(KeyEvent::new(right.code, right.modifiers));
		assert!(
			!status.event(&ev).unwrap().is_consumed(),
			"focus-diff key must not focus loaded zero-line diff"
		);
		assert!(!status.is_focus_on_diff());
	}

	#[test]
	fn t8l_loading_diff_focusable() {
		let (td, repo) = git2_testing::repo_init();
		let file_path = td.path().join("ws.txt");
		std::fs::write(&file_path, "hello\n").unwrap();
		{
			let mut idx = repo.index().unwrap();
			idx.add_path(std::path::Path::new("ws.txt")).unwrap();
			idx.write().unwrap();
			let tree =
				repo.find_tree(idx.write_tree().unwrap()).unwrap();
			let sig = repo.signature().unwrap();
			let head = repo.head().unwrap().peel_to_commit().unwrap();
			repo.commit(
				Some("HEAD"),
				&sig,
				&sig,
				"add ws.txt",
				&tree,
				&[&head],
			)
			.unwrap();
		}
		// Whitespace-only edit: 0 lines when ignoring whitespace,
		// non-empty when not ignoring whitespace.
		std::fs::write(&file_path, "hello  \n").unwrap();

		let (env, rx) = env_for_repo(td.path());
		env.options.borrow_mut().diff_toggle_whitespace();
		assert!(
			env.options.borrow().diff_options().ignore_whitespace
		);

		let mut status = Status::new(&env);
		status.show().unwrap();
		drain_pending(&status, &rx);
		status.update_status().unwrap();

		// Immediately after update_status, diff is loading (pending).
		let mut cmds = Vec::new();
		status.commands(&mut cmds, false);
		let diff_cmd = cmds
			.iter()
			.find(|c| {
				c.text
					== strings::commands::diff_focus_right(
						&env.key_config,
					)
			})
			.unwrap();
		assert!(
			diff_cmd.enabled,
			"focus-diff hint must be enabled while diff is loading"
		);

		// Wait for zero-line diff to finish loading, then trigger a
		// reload by toggling ignore_whitespace off.
		drain_pending(&status, &rx);
		status.update_diff().unwrap();
		assert!(!status.can_focus_diff());

		env.options.borrow_mut().diff_toggle_whitespace();
		status.update_diff().unwrap();

		cmds.clear();
		status.commands(&mut cmds, false);
		let diff_cmd = cmds
			.iter()
			.find(|c| {
				c.text
					== strings::commands::diff_focus_right(
						&env.key_config,
					)
			})
			.unwrap();
		assert!(
			diff_cmd.enabled,
			"focus-diff hint must be enabled while reloading after option change"
		);

		let right = env.key_config.keys.move_right;
		let ev =
			Event::Key(KeyEvent::new(right.code, right.modifiers));
		assert!(status.event(&ev).unwrap().is_consumed());
		assert!(status.is_focus_on_diff());

		drain_pending(&status, &rx);
	}

	#[test]
	fn t8l_loaded_diff_focusable() {
		let (td, _repo) = git2_testing::repo_init();
		std::fs::write(td.path().join("file.txt"), "hello\n")
			.unwrap();

		let (env, rx) = env_for_repo(td.path());
		let mut status = Status::new(&env);
		status.show().unwrap();
		drain_pending(&status, &rx);
		status.update_status().unwrap();
		drain_pending(&status, &rx);
		status.update_diff().unwrap();

		let mut cmds = Vec::new();
		status.commands(&mut cmds, false);
		let diff_cmd = cmds
			.iter()
			.find(|c| {
				c.text
					== strings::commands::diff_focus_right(
						&env.key_config,
					)
			})
			.unwrap();
		assert!(
			diff_cmd.enabled,
			"focus-diff hint must be enabled for loaded non-empty diff"
		);

		let right = env.key_config.keys.move_right;
		let ev =
			Event::Key(KeyEvent::new(right.code, right.modifiers));
		assert!(status.event(&ev).unwrap().is_consumed());
		assert!(status.is_focus_on_diff());
	}
}
