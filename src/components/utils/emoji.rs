use std::{borrow::Cow, sync::LazyLock};

static EMOJI_REPLACER: LazyLock<gh_emoji::Replacer> =
	LazyLock::new(gh_emoji::Replacer::new);

// Replace markdown emojis with Unicode equivalent
// :hammer: --> 🔨
#[inline]
pub fn emojifi_string(s: String) -> String {
	if let Cow::Owned(altered_s) = EMOJI_REPLACER.replace_all(&s) {
		altered_s
	} else {
		s
	}
}

#[cfg(test)]
mod tests {
	use super::emojifi_string;

	#[test]
	fn t20a_emoji_replaces_markdown_shortcodes() {
		assert_eq!(emojifi_string(":hammer: fix".into()), "🔨 fix");
		assert_eq!(emojifi_string("plain text".into()), "plain text");
	}
}
