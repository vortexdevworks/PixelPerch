//! Common notification lines ("New reward available", "{} GeForce Reward"),
//! translated from the language files instead of by the model: they work on
//! any PC, and the names of games, apps and people stay as they are.

use crate::i18n;

/// The first that fits wins: whole lines, then names with much text around
/// them, then the loose ones.
const PATTERNS: [&str; 31] = [
    k!("New reward available"),
    k!("Reward available"),
    k!("New reward"),
    k!("Daily reward"),
    k!("Claim your reward"),
    k!("Achievement unlocked"),
    k!("Download complete"),
    k!("Download failed"),
    k!("Your download is ready"),
    k!("Installation complete"),
    k!("Update available"),
    k!("Update complete"),
    k!("New version available"),
    k!("Restart required"),
    k!("New message"),
    k!("Screenshot saved"),
    k!("Recording saved"),
    k!("Battery low"),
    k!("{} GeForce Reward"),
    k!("{} has finished downloading"),
    k!("{} is ready to play"),
    k!("{} is ready to install"),
    k!("{} sent you a message"),
    k!("{} sent you a friend request"),
    k!("{} invited you to play"),
    k!("{} is now playing {}"),
    k!("{} is now online"),
    k!("{} is now live"),
    k!("{} new messages"),
    k!("{} update available"),
    k!("{} Reward"),
];

/// Longest name taken out of a line.
const MOST_NAME: usize = 60;

/// Words that show a "{} Reward" or "{} update available" is a sentence, not a
/// name.
const NOT_A_NAME: [&str; 9] = ["a", "an", "the", "your", "new", "claim", "free", "no", "this"];

/// `line` in the current language, if it is one of the known ones.
pub fn translate(line: &str) -> Option<String> {
    let line = line.trim();
    let core = line.trim_end_matches(['.', '!']);
    let end = &line[core.len()..];
    let (key, names) = find(core)?;
    let text = i18n::tr(key);
    // No translation: leave it to the model.
    (text != key).then(|| i18n::fill(text, &names) + end)
}

/// The pattern `line` fits, and the names in its `{}`.
fn find(line: &str) -> Option<(&'static str, Vec<String>)> {
    PATTERNS.iter().find_map(|&p| capture(p, line).map(|names| (p, names)))
}

/// Matches without case; ASCII lowering keeps every byte where it was.
fn capture(pattern: &str, line: &str) -> Option<Vec<String>> {
    let lower = line.to_ascii_lowercase();
    let pattern_lower = pattern.to_ascii_lowercase();
    let mut parts = pattern_lower.split("{}");
    let first = parts.next()?;
    if !lower.starts_with(first) {
        return None;
    }
    let mut at = first.len();
    let mut names = Vec::new();
    let mut parts = parts.peekable();
    while let Some(part) = parts.next() {
        // The last piece ends the line; one before it is found leftmost.
        let found = if parts.peek().is_none() {
            lower.len().checked_sub(part.len()).filter(|&i| i >= at && lower.ends_with(part))?
        } else {
            at + lower.get(at..)?.find(part)?
        };
        let name = line[at..found].trim();
        if name.is_empty() || name.chars().count() > MOST_NAME {
            return None;
        }
        names.push(name.to_string());
        at = found + part.len();
    }
    (at == line.len() && fits(pattern, &names)).then_some(names)
}

fn fits(pattern: &str, names: &[String]) -> bool {
    match pattern {
        "{} new messages" => names[0].chars().all(|c| c.is_ascii_digit()),
        "{} Reward" | "{} update available" => {
            let mut words = names[0].split_whitespace();
            !words.clone().any(|w| NOT_A_NAME.contains(&w.to_ascii_lowercase().as_str())) && words.all(|w| !w.starts_with(char::is_lowercase))
        }
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(line: &str) -> Option<(&'static str, Vec<String>)> {
        find(line)
    }

    #[test]
    fn the_game_keeps_its_name() {
        assert_eq!(found("War Thunder GeForce Reward"), Some(("{} GeForce Reward", vec!["War Thunder".to_string()])));
        assert_eq!(found("New Reward Available"), Some(("New reward available", vec![])));
        assert_eq!(found("Anna is now playing War Thunder"), Some(("{} is now playing {}", vec!["Anna".to_string(), "War Thunder".to_string()])));
    }

    #[test]
    fn sentences_are_not_taken_for_names() {
        assert_eq!(found("Claim your free Reward"), None);
        assert_eq!(found("many new messages"), None);
        assert_eq!(found("Reward"), None);
        assert_eq!(found("Yeni mesaj"), None);
    }
}
