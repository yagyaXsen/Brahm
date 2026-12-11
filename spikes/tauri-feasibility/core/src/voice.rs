//! Small, whole-utterance grammar for commands scoped to one reminder.
#[derive(Debug, PartialEq, Eq)]
pub enum Intent {
    Snooze(u16),
    Reschedule(u16),
    Complete,
    Acknowledge,
    Start,
    Skip,
    Cancel,
    Clarify,
    Unknown,
}

pub fn parse(transcript: &str) -> Intent {
    use Intent::*;
    if transcript.len() > 256 {
        return Unknown;
    }
    if transcript.split('-').skip(1).any(|tail| {
        tail.trim_start()
            .chars()
            .next()
            .is_some_and(|ch| ch.is_numeric())
    }) {
        return Clarify;
    }
    let normalized = transcript
        .to_ascii_lowercase()
        .replace('’', "'")
        .replace('-', " ");
    let phrase = normalized.trim().trim_end_matches(['.', '!', '?', '।']);
    let words: Vec<_> = phrase.split_whitespace().collect();
    match words.as_slice() {
        ["done"] | ["finished"] | ["mark", "it", "done"] | ["i've", "done", "it"] => Complete,
        ["acknowledge"] | ["acknowledge", "it"] | ["got", "it"] => Acknowledge,
        ["start", "now"] | ["okay"] | ["let's", "go"] => Start,
        ["skip"] | ["not", "today"] => Skip,
        ["cancel"] | ["stop"] | ["never", "mind"] => Cancel,
        ["snooze"] | ["later"] => Snooze(10),
        ["रद्द", "करो"] => Cancel,
        ["हो", "गया"] => Complete,
        ["तीस" | "30" | "३०", "मिनट", "बाद", "याद", "दिलाओ"] => {
            Snooze(30)
        }
        ["remind", "me", "in" | "after", amount @ ..]
        | ["after", amount @ ..]
        | ["snooze", "for", amount @ ..] => duration(amount).map_or(Clarify, Snooze),
        ["reschedule", "for" | "in" | "after", amount @ ..]
        | ["move", "this", "by", amount @ ..] => duration(amount).map_or(Clarify, Reschedule),
        ["remind", "me", "at", ..]
        | ["move", "this", "to", ..]
        | ["reschedule", ..]
        | ["this", "evening"] => Clarify,
        _ => Unknown,
    }
}

fn duration(words: &[&str]) -> Option<u16> {
    let (unit, amount) = words.split_last()?;
    let factor = match *unit {
        "minute" | "minutes" => 1,
        "hour" | "hours" => 60,
        _ => return None,
    };
    let digit = |word: &str| {
        [
            "zero",
            "one",
            "two",
            "three",
            "four",
            "five",
            "six",
            "seven",
            "eight",
            "nine",
            "ten",
            "eleven",
            "twelve",
            "thirteen",
            "fourteen",
            "fifteen",
            "sixteen",
            "seventeen",
            "eighteen",
            "nineteen",
        ]
        .iter()
        .position(|&value| value == word)
        .map(|value| value as u16)
    };
    let tens = |word: &str| {
        [
            "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
        ]
        .iter()
        .position(|&value| value == word)
        .map(|value| 20 + value as u16 * 10)
    };
    let number = match amount {
        ["a" | "an"] => 1,
        [word] => word
            .parse::<u16>()
            .ok()
            .or_else(|| digit(word))
            .or_else(|| tens(word))?,
        [prefix, suffix] => tens(prefix)? + digit(suffix).filter(|n| (1..=9).contains(n))?,
        _ => return None,
    };
    number
        .checked_mul(factor)
        .filter(|minutes| (1..=1440).contains(minutes))
}

#[cfg(test)]
mod tests {
    use super::{parse, Intent::*};

    #[test]
    fn parses_only_bounded_whole_commands() {
        for (phrase, expected) in [
            ("Remind me after 30 minutes.", Snooze(30)),
            ("Remind me in thirty minutes", Snooze(30)),
            ("after an hour", Snooze(60)),
            ("तीस मिनट बाद याद दिलाओ।", Snooze(30)),
            ("remind me after -30 minutes", Clarify),
            ("snooze for twenty-five minutes", Snooze(25)),
            ("move this by 24 hours", Reschedule(1440)),
            ("done", Complete),
            ("got it", Acknowledge),
            ("start now", Start),
            ("skip", Skip),
            ("never mind", Cancel),
            ("remind me at five", Clarify),
            ("move this to 5", Clarify),
            ("snooze for 25 hours", Clarify),
            ("snooze for 0 minutes", Clarify),
            ("don't mark it done", Unknown),
            ("done or snooze", Unknown),
            ("remind me after thirty or forty minutes", Clarify),
        ] {
            assert_eq!(parse(phrase), expected, "{phrase}");
        }
    }
}
