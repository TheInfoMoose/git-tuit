use arborium::{advanced::Span as ArboriumSpan, GrammarStore};
use arborium_theme::{
	builtin, capture_to_slot, slot_to_highlight_index,
	Style as ArboriumStyle, Theme as ArboriumTheme,
};
use asyncgit::{
	asyncjob::{AsyncJob, RunParams},
	ProgressPercent,
};
use ratatui::{
	style::{Color, Modifier, Style},
	text::{Line, Span},
};
use scopetime::scope_time;
use std::{
	cmp::Reverse,
	ops::Range,
	path::{Path, PathBuf},
	sync::{Arc, LazyLock, Mutex},
	time::{Duration, Instant},
};

use crate::{AsyncAppNotification, SyntaxHighlightProgress};

pub const DEFAULT_SYNTAX_THEME: &str = "one-dark";

struct SyntaxLine {
	items: Vec<(Style, Range<usize>)>,
}

pub struct SyntaxText {
	text: String,
	lines: Vec<SyntaxLine>,
	path: PathBuf,
	generation: u64,
}

static GRAMMAR_STORE: LazyLock<Arc<GrammarStore>> =
	LazyLock::new(|| Arc::new(GrammarStore::new()));

static DEFAULT_THEME: LazyLock<ArboriumTheme> =
	LazyLock::new(builtin::one_dark);

static BUILTIN_THEMES: LazyLock<Vec<(&'static str, ArboriumTheme)>> =
	LazyLock::new(|| {
		vec![
			("alabaster", builtin::alabaster()),
			("ayu-dark", builtin::ayu_dark()),
			("ayu-light", builtin::ayu_light()),
			("catppuccin-frappe", builtin::catppuccin_frappe()),
			("catppuccin-latte", builtin::catppuccin_latte()),
			("catppuccin-macchiato", builtin::catppuccin_macchiato()),
			("catppuccin-mocha", builtin::catppuccin_mocha()),
			("cobalt2", builtin::cobalt2()),
			("dayfox", builtin::dayfox()),
			("desert256", builtin::desert256()),
			("dracula", builtin::dracula()),
			("ef-melissa-dark", builtin::ef_melissa_dark()),
			("evergarden-fall", builtin::evergarden_fall()),
			("github-dark", builtin::github_dark()),
			("github-light", builtin::github_light()),
			("gruvbox-dark", builtin::gruvbox_dark()),
			("gruvbox-light", builtin::gruvbox_light()),
			("kanagawa-dragon", builtin::kanagawa_dragon()),
			("light-owl", builtin::light_owl()),
			("lucius-light", builtin::lucius_light()),
			("melange-dark", builtin::melange_dark()),
			("melange-light", builtin::melange_light()),
			("monokai", builtin::monokai()),
			("nord", builtin::nord()),
			("one-dark", builtin::one_dark()),
			("rose-pine-moon", builtin::rose_pine_moon()),
			("rustdoc-ayu", builtin::rustdoc_ayu()),
			("rustdoc-dark", builtin::rustdoc_dark()),
			("rustdoc-light", builtin::rustdoc_light()),
			("solarized-dark", builtin::solarized_dark()),
			("solarized-light", builtin::solarized_light()),
			("tokyo-night", builtin::tokyo_night()),
			("zenburn", builtin::zenburn()),
		]
	});

fn normalize_theme_key(name: &str) -> String {
	name.trim()
		.chars()
		.map(|c| {
			if c == '_' || c == ' ' {
				'-'
			} else {
				c.to_ascii_lowercase()
			}
		})
		.collect()
}

fn resolve_theme(syntax: &str) -> &'static ArboriumTheme {
	let key = normalize_theme_key(syntax);
	if let Some((_, theme)) =
		BUILTIN_THEMES.iter().find(|(slug, t)| {
			*slug == key || normalize_theme_key(&t.name) == key
		}) {
		return theme;
	}

	log::warn!(
		"the syntax theme '{syntax}' cannot be found. Using default theme ('{DEFAULT_SYNTAX_THEME}') instead"
	);
	&DEFAULT_THEME
}

fn detect_language_for_path(path: &Path) -> Option<&'static str> {
	if let Some(file_name) = path.file_name().and_then(|n| n.to_str())
	{
		let lower = file_name.to_ascii_lowercase();
		match lower.as_str() {
			"dockerfile" => return Some("dockerfile"),
			"makefile" | "gnumakefile" => return Some("make"),
			"cargo.lock" => return Some("toml"),
			_ => {}
		}
	}

	path.to_str().and_then(arborium::detect_language)
}

fn line_byte_ranges(text: &str) -> Vec<Range<usize>> {
	if text.is_empty() {
		return Vec::new();
	}

	let bytes = text.as_bytes();
	let mut ranges = Vec::new();
	let mut start = 0;

	for (idx, &b) in bytes.iter().enumerate() {
		if b == b'\n' {
			let end = if idx > start
				&& bytes.get(idx - 1) == Some(&b'\r')
			{
				idx - 1
			} else {
				idx
			};
			ranges.push(start..end);
			start = idx + 1;
		}
	}

	if start < bytes.len() {
		ranges.push(start..bytes.len());
	}

	ranges
}

fn arborium_style_to_tui(style: &ArboriumStyle) -> Style {
	let mut res = Style::default();

	if let Some(fg) = style.fg {
		res = res.fg(Color::Rgb(fg.r, fg.g, fg.b));
	}
	if style.modifiers.bold {
		res = res.add_modifier(Modifier::BOLD);
	}
	if style.modifiers.italic {
		res = res.add_modifier(Modifier::ITALIC);
	}
	if style.modifiers.underline {
		res = res.add_modifier(Modifier::UNDERLINED);
	}
	if style.modifiers.strikethrough {
		res = res.add_modifier(Modifier::CROSSED_OUT);
	}

	res
}

struct ResolvedSpan {
	start: usize,
	end: usize,
	style: Style,
	pattern_index: u32,
}

fn resolve_spans(
	text: &str,
	raw_spans: Vec<ArboriumSpan>,
	theme: &ArboriumTheme,
) -> Vec<ResolvedSpan> {
	let len = text.len();
	let mut resolved: Vec<ResolvedSpan> = raw_spans
		.into_iter()
		.filter_map(|span| {
			let start = usize::try_from(span.start).ok()?;
			let end = usize::try_from(span.end).ok()?;
			if start >= end
				|| end > len || !text.is_char_boundary(start)
				|| !text.is_char_boundary(end)
			{
				return None;
			}
			let slot = capture_to_slot(&span.capture);
			let idx = slot_to_highlight_index(slot)?;
			let theme_style = theme.style(idx)?;
			if theme_style.is_empty() {
				return None;
			}
			Some(ResolvedSpan {
				start,
				end,
				style: arborium_style_to_tui(theme_style),
				pattern_index: span.pattern_index,
			})
		})
		.collect();

	resolved
		.sort_by_key(|s| (s.start, Reverse(s.end), s.pattern_index));

	resolved
}

fn build_syntax_line(
	line_range: Range<usize>,
	active: &[&ResolvedSpan],
) -> SyntaxLine {
	let line_start = line_range.start;
	let line_end = line_range.end;

	if line_start == line_end {
		return SyntaxLine { items: Vec::new() };
	}

	if active.is_empty() {
		return SyntaxLine {
			items: vec![(Style::default(), line_range)],
		};
	}

	let mut boundaries = Vec::with_capacity(active.len() * 2 + 2);
	boundaries.push(line_start);
	boundaries.push(line_end);

	for span in active {
		let s = span.start.max(line_start);
		let e = span.end.min(line_end);
		if s < e {
			boundaries.push(s);
			boundaries.push(e);
		}
	}

	boundaries.sort_unstable();
	boundaries.dedup();

	let mut items: Vec<(Style, Range<usize>)> =
		Vec::with_capacity(boundaries.len());

	for window in boundaries.windows(2) {
		let seg_start = window[0];
		let seg_end = window[1];
		if seg_start >= seg_end {
			continue;
		}

		let style = active
			.iter()
			.filter(|s| s.start <= seg_start && s.end >= seg_end)
			.max_by_key(|s| {
				(Reverse(s.end - s.start), s.pattern_index)
			})
			.map_or_else(Style::default, |s| s.style);

		if let Some((last_style, last_range)) = items.last_mut() {
			if *last_style == style && last_range.end == seg_start {
				last_range.end = seg_end;
				continue;
			}
		}

		items.push((style, seg_start..seg_end));
	}

	SyntaxLine { items }
}

pub struct AsyncProgressBuffer {
	current: usize,
	total: usize,
	last_send: Option<Instant>,
	min_interval: Duration,
}

impl AsyncProgressBuffer {
	pub const fn new(total: usize, min_interval: Duration) -> Self {
		Self {
			current: 0,
			total,
			last_send: None,
			min_interval,
		}
	}

	pub fn send_progress(&mut self) -> ProgressPercent {
		self.last_send = Some(Instant::now());
		ProgressPercent::new(self.current, self.total)
	}

	pub fn update(&mut self, current: usize) -> bool {
		self.current = current;
		self.last_send.is_none_or(|last_send| {
			last_send.elapsed() > self.min_interval
		})
	}
}

impl SyntaxText {
	pub fn new(
		text: String,
		file_path: &Path,
		params: &RunParams<AsyncAppNotification, ProgressPercent>,
		syntax: &str,
	) -> asyncgit::Result<Self> {
		scope_time!("syntax_highlighting");

		let theme = resolve_theme(syntax);
		let resolved_spans = if text.is_empty() {
			Vec::new()
		} else if let Some(lang) = detect_language_for_path(file_path)
		{
			scope_time!("syntax_highlighting.parse");
			let mut highlighter = arborium::Highlighter::with_store(
				Arc::clone(&GRAMMAR_STORE),
			);
			match highlighter.highlight_spans(lang, &text) {
				Ok(spans) => resolve_spans(&text, spans, theme),
				Err(arborium::Error::UnsupportedLanguage {
					..
				}) => Vec::new(),
				Err(e) => {
					log::warn!(
						"syntax highlighting failed for '{}': {e}",
						file_path.display()
					);
					Vec::new()
				}
			}
		} else {
			Vec::new()
		};

		let line_ranges = line_byte_ranges(&text);
		let total_count = line_ranges.len();
		let mut syntax_lines: Vec<SyntaxLine> =
			Vec::with_capacity(total_count);

		let mut buffer = AsyncProgressBuffer::new(
			total_count,
			Duration::from_millis(200),
		);
		params.set_progress(buffer.send_progress())?;
		params.send(AsyncAppNotification::SyntaxHighlighting(
			SyntaxHighlightProgress::Progress,
		))?;

		let mut span_cursor = 0;
		let mut active: Vec<&ResolvedSpan> = Vec::new();

		for (number, line_range) in
			line_ranges.into_iter().enumerate()
		{
			active.retain(|s| s.end > line_range.start);

			while let Some(span) = resolved_spans.get(span_cursor) {
				if span.start >= line_range.end {
					break;
				}
				if span.end > line_range.start {
					active.push(span);
				}
				span_cursor += 1;
			}

			syntax_lines.push(build_syntax_line(line_range, &active));

			if buffer.update(number) {
				params.set_progress(buffer.send_progress())?;
				params.send(
					AsyncAppNotification::SyntaxHighlighting(
						SyntaxHighlightProgress::Progress,
					),
				)?;
			}
		}

		Ok(Self {
			text,
			lines: syntax_lines,
			path: file_path.into(),
			generation: 0,
		})
	}

	///
	pub fn path(&self) -> &Path {
		&self.path
	}

	///
	pub const fn is_empty(&self) -> bool {
		self.lines.is_empty()
	}

	///
	pub const fn generation(&self) -> u64 {
		self.generation
	}
}

impl<'a> From<&'a SyntaxText> for ratatui::text::Text<'a> {
	fn from(v: &'a SyntaxText) -> Self {
		let mut result_lines: Vec<Line> =
			Vec::with_capacity(v.lines.len());

		for syntax_line in &v.lines {
			let mut line_span: Line =
				Vec::with_capacity(syntax_line.items.len()).into();

			for (style, range) in &syntax_line.items {
				if let Some(item_content) = v.text.get(range.clone())
				{
					line_span
						.spans
						.push(Span::styled(item_content, *style));
				}
			}

			result_lines.push(line_span);
		}

		result_lines.into()
	}
}

enum JobState {
	Request((String, String)),
	Response(SyntaxText),
}

#[derive(Clone, Default)]
pub struct AsyncSyntaxJob {
	state: Arc<Mutex<Option<JobState>>>,
	syntax: String,
	generation: u64,
}

impl AsyncSyntaxJob {
	pub fn new(
		content: String,
		path: String,
		syntax: String,
	) -> Self {
		Self::with_generation(content, path, syntax, 0)
	}

	pub fn with_generation(
		content: String,
		path: String,
		syntax: String,
		generation: u64,
	) -> Self {
		Self {
			state: Arc::new(Mutex::new(Some(JobState::Request((
				content, path,
			))))),
			syntax,
			generation,
		}
	}

	///
	pub fn result(&self) -> Option<SyntaxText> {
		if let Ok(mut state) = self.state.lock() {
			if let Some(state) = state.take() {
				return match state {
					JobState::Request(_) => None,
					JobState::Response(text) => Some(text),
				};
			}
		}

		None
	}
}

impl AsyncJob for AsyncSyntaxJob {
	type Notification = AsyncAppNotification;
	type Progress = ProgressPercent;

	fn run(
		&mut self,
		params: RunParams<Self::Notification, Self::Progress>,
	) -> asyncgit::Result<Self::Notification> {
		let mut state_mutex = self.state.lock()?;

		if let Some(state) = state_mutex.take() {
			*state_mutex = Some(match state {
				JobState::Request((content, path)) => {
					let mut syntax = SyntaxText::new(
						content,
						Path::new(&path),
						&params,
						&self.syntax,
					)?;
					syntax.generation = self.generation;
					JobState::Response(syntax)
				}
				JobState::Response(res) => JobState::Response(res),
			});
		}

		Ok(AsyncAppNotification::SyntaxHighlighting(
			SyntaxHighlightProgress::Done,
		))
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use asyncgit::asyncjob::AsyncSingleJob;
	use ratatui::text::Text;

	fn run_syntax_job(
		text: &str,
		path: &Path,
		syntax: &str,
	) -> SyntaxText {
		let (tx, rx) = crossbeam_channel::unbounded();
		let single_job: AsyncSingleJob<AsyncSyntaxJob> =
			AsyncSingleJob::new(tx);
		single_job.spawn(AsyncSyntaxJob::new(
			text.to_string(),
			path.to_string_lossy().into_owned(),
			syntax.to_string(),
		));

		let deadline = Instant::now() + Duration::from_secs(5);
		loop {
			assert!(
				Instant::now() < deadline,
				"timed out waiting for AsyncSyntaxJob"
			);
			if rx.recv_timeout(Duration::from_millis(50))
				== Ok(AsyncAppNotification::SyntaxHighlighting(
					SyntaxHighlightProgress::Done,
				)) {
				break;
			}
		}

		single_job
			.take_last()
			.and_then(|job| job.result())
			.expect("AsyncSyntaxJob should produce SyntaxText")
	}

	fn line_text(line: &Line<'_>) -> String {
		line.spans.iter().map(|s| s.content.as_ref()).collect()
	}

	#[test]
	fn t20a_syntax_text_highlights_known_language_and_falls_back_cleanly(
	) {
		let rust_src = "fn main() {\n    let x = \"héllo\";\n}\n";
		let syntax_text = run_syntax_job(
			rust_src,
			Path::new("main.rs"),
			DEFAULT_SYNTAX_THEME,
		);
		let rendered: Text<'_> = (&syntax_text).into();

		assert_eq!(rendered.lines.len(), 3);
		let expected_lines: Vec<&str> = rust_src.lines().collect();
		for (line, expected) in
			rendered.lines.iter().zip(expected_lines)
		{
			assert_eq!(line_text(line), expected);
		}
		assert!(
			rendered
				.lines
				.iter()
				.flat_map(|l| &l.spans)
				.any(|s| s.style.fg.is_some()),
			"expected at least one highlighted span with foreground color"
		);

		let unknown = run_syntax_job(
			"plain line 1\r\nplain line 2",
			Path::new("notes.unknownext"),
			DEFAULT_SYNTAX_THEME,
		);
		let unknown_text: Text<'_> = (&unknown).into();
		assert_eq!(unknown_text.lines.len(), 2);
		assert_eq!(line_text(&unknown_text.lines[0]), "plain line 1");
		assert_eq!(line_text(&unknown_text.lines[1]), "plain line 2");

		let empty = run_syntax_job(
			"",
			Path::new("empty.rs"),
			DEFAULT_SYNTAX_THEME,
		);
		assert!(empty.is_empty());
		let empty_text: Text<'_> = (&empty).into();
		assert_eq!(empty_text.lines.len(), 0);
	}

	#[test]
	fn t20a_unknown_syntax_theme_falls_back_to_default() {
		let rust_src = "fn main() {\n    let x = 42;\n}\n";
		let syntax_text = run_syntax_job(
			rust_src,
			Path::new("main.rs"),
			"nonexistent-legacy-theme.tmTheme",
		);
		let rendered: Text<'_> = (&syntax_text).into();

		assert_eq!(rendered.lines.len(), 3);
		for (line, expected) in
			rendered.lines.iter().zip(rust_src.lines())
		{
			assert_eq!(line_text(line), expected);
		}
		assert!(
			rendered
				.lines
				.iter()
				.flat_map(|l| &l.spans)
				.any(|s| s.style.fg.is_some()),
			"expected fallback to default theme to still highlight Rust code"
		);
	}
}
