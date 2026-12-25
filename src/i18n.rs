//! Interface languages. The code keeps its texts and statuses in English and
//! translates them only when they are shown, so logic never depends on the
//! chosen language. `i18n.txt` holds one text per line with a column per
//! language; `{0}` and `{1}` stand for values filled in at run time.

use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Settings code and own name, in the column order of `i18n.txt`.
pub const LANGUAGES: [(&str, &str); 10] = [
    ("en", "English"),
    ("tr", "Türkçe"),
    ("de", "Deutsch"),
    ("es", "Español"),
    ("fr", "Français"),
    ("pt", "Português"),
    ("it", "Italiano"),
    ("pl", "Polski"),
    ("nl", "Nederlands"),
    ("ru", "Русский"),
];

static CURRENT: AtomicUsize = AtomicUsize::new(0);

type Row = Vec<&'static str>;

struct Table {
    exact: HashMap<&'static str, Row>,
    /// Texts with values, most specific first.
    templates: Vec<Row>,
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let rows = include_str!("i18n.txt")
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(|line| line.split('|').collect::<Row>());
        let (mut templates, plain): (Vec<_>, Vec<_>) = rows.partition(|row| row[0].contains('{'));
        templates.sort_by_key(|row| std::cmp::Reverse(row[0].len()));
        Table {
            exact: plain.into_iter().map(|row| (row[0], row)).collect(),
            templates,
        }
    })
}

/// Use the language with this settings code, or the system's when empty.
pub fn set_language(code: &str) {
    let system;
    let code = if code.is_empty() {
        system = system_language();
        &system
    } else {
        code
    };
    let index = LANGUAGES.iter().position(|(known, _)| *known == code);
    CURRENT.store(index.unwrap_or(0), Ordering::Relaxed);
}

pub fn is_english() -> bool {
    CURRENT.load(Ordering::Relaxed) == 0
}

/// Two-letter code of the system's language.
#[cfg(windows)]
pub fn system_language() -> String {
    let mut name = [0u16; 85]; // LOCALE_NAME_MAX_LENGTH
    // SAFETY: the binding passes the buffer with its length.
    let length = unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut name) };
    let length = usize::try_from(length).unwrap_or(0).min(name.len());
    String::from_utf16_lossy(&name[..length])
        .chars()
        .take(2)
        .collect()
}

#[cfg(not(windows))]
pub fn system_language() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|key| std::env::var(key).ok().filter(|value| !value.is_empty()))
        .map(|value| value.chars().take(2).collect())
        .unwrap_or_default()
}

/// `text` in the chosen language, or unchanged when there is no translation.
pub fn tr(text: impl AsRef<str>) -> String {
    let text = text.as_ref();
    match CURRENT.load(Ordering::Relaxed) {
        0 => text.to_owned(),
        language => translate(text, language),
    }
}

fn translate(text: &str, language: usize) -> String {
    // Statuses and hints join independent parts.
    for separator in ["\n", " · "] {
        if text.contains(separator) {
            return text
                .split(separator)
                .map(|part| translate(part, language))
                .collect::<Vec<_>>()
                .join(separator);
        }
    }
    let table = table();
    if let Some(row) = table.exact.get(text) {
        return row[language].to_owned();
    }
    for row in &table.templates {
        if let Some(values) = capture(row[0], text) {
            let mut out = row[language].to_owned();
            for (i, value) in values.iter().enumerate() {
                out = out.replacen(&format!("{{{i}}}"), value, 1);
            }
            return out;
        }
    }
    text.to_owned()
}

/// The values `text` has in place of the template's `{0}`, `{1}`, ...
fn capture<'a>(template: &str, text: &'a str) -> Option<Vec<&'a str>> {
    let mut parts = template.split('{');
    let mut rest = text.strip_prefix(parts.next()?)?;
    let mut values = Vec::new();
    for part in parts {
        let literal = part.split_once('}')?.1;
        let end = if literal.is_empty() {
            rest.len()
        } else {
            rest.find(literal)?
        };
        if end == 0 {
            return None;
        }
        values.push(&rest[..end]);
        rest = &rest[end + literal.len()..];
    }
    rest.is_empty().then_some(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_has_every_language_and_the_same_values() {
        let mut seen = std::collections::HashSet::new();
        for line in include_str!("i18n.txt").lines() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let row: Vec<_> = line.split('|').collect();
            assert_eq!(row.len(), LANGUAGES.len(), "{line}");
            assert!(seen.insert(row[0]), "repeated: {}", row[0]);
            for text in &row {
                assert!(!text.trim().is_empty(), "{line}");
                for value in ["{0}", "{1}"] {
                    assert_eq!(
                        text.matches(value).count(),
                        row[0].matches(value).count(),
                        "{text}"
                    );
                }
            }
        }
    }

    #[test]
    fn texts_values_and_joined_parts_are_translated() {
        assert_eq!(translate("Start", 1), "Başlat");
        assert_eq!(translate("3 clips playing", 1), "3 klip çalıyor");
        assert_eq!(translate("Looping · 0:05", 1), "Döngüde · 0:05");
        assert_eq!(translate("my clip.wav", 1), "my clip.wav");
        assert_eq!(capture("{0} of {1}", "2 of 4"), Some(vec!["2", "4"]));
        assert_eq!(capture("Stop {0}", "Stop "), None);
    }
}
