//! OpenLyrics to 0.9 (SNG-17).

use std::collections::{BTreeMap, HashMap, HashSet};

use roxmltree::Node;

use crate::draft::{Draft, Name, Section, LINE_LIMIT, TOO_LONG};
use crate::xml::{child, text_of};
use crate::{Format, Found};

/// The most times `repeat` is written out.
const REPEATS: usize = 10;

fn language(code: &str) -> String {
    const NAMES: [(&str, &str); 34] = [
        ("af", "Afrikaans"),
        ("am", "Amharic"),
        ("ar", "Arabic"),
        ("cs", "Czech"),
        ("da", "Danish"),
        ("de", "German"),
        ("el", "Greek"),
        ("en", "English"),
        ("es", "Spanish"),
        ("fa", "Persian"),
        ("fi", "Finnish"),
        ("fr", "French"),
        ("fy", "Frisian"),
        ("he", "Hebrew"),
        ("hi", "Hindi"),
        ("hu", "Hungarian"),
        ("id", "Indonesian"),
        ("it", "Italian"),
        ("ja", "Japanese"),
        ("ko", "Korean"),
        ("nb", "Norwegian"),
        ("nl", "Dutch"),
        ("no", "Norwegian"),
        ("pl", "Polish"),
        ("pt", "Portuguese"),
        ("ro", "Romanian"),
        ("ru", "Russian"),
        ("sk", "Slovak"),
        ("sv", "Swedish"),
        ("sw", "Swahili"),
        ("ti", "Tigrinya"),
        ("tr", "Turkish"),
        ("uk", "Ukrainian"),
        ("zh", "Chinese"),
    ];
    let first = code.split(['-', '_']).next().unwrap_or(code).to_lowercase();
    let found = NAMES.iter().find(|n| n.0 == first);
    found.map_or_else(|| code.to_string(), |n| n.1.to_string())
}

/// A verse's name as the file has it: what it is without its last letter (`v1a`: `v1`), and what it makes.
fn verse_name(name: &str) -> (&str, Name) {
    let mut chars = name.chars();
    let kind = chars.next().unwrap_or_default();
    let rest = chars.as_str();
    let digits = rest.trim_end_matches(|c: char| c.is_ascii_lowercase());
    let letter = rest.len() - digits.len();
    if !"vcpbeiot".contains(kind) || letter > 1 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return (name, Name::of(name));
    }
    let base = name.get(..name.len() - letter).unwrap_or(name);
    let named = if base == "v" {
        Name::Verse
    } else {
        let label = base.parse().map(Name::Label);
        label.unwrap_or_else(|_| Name::of(name))
    };
    (base, named)
}

/// A chord as ChordPro writes it, from both ways of writing it.
fn chord(node: Node) -> Option<String> {
    let mut name = match node.attribute("name") {
        Some(name) => name.to_string(),
        None => {
            let root = node.attribute("root")?;
            let mut name = format!("{root}{}", node.attribute("structure").unwrap_or(""));
            if let Some(bass) = node.attribute("bass") {
                name.push('/');
                name.push_str(bass);
            }
            name
        }
    };
    name.retain(|c| !matches!(c, '[' | ']' | '\n'));
    Some(name)
}

/// One `lines` element as text.
fn lines(node: Node, draft: &mut Draft) -> String {
    let mut out = String::new();
    // The end of the comment the walk is inside of.
    let mut comment = 0;
    for n in node.descendants().skip(1) {
        if n.range().start < comment {
            continue;
        }
        if n.is_text() {
            let text = n.text().unwrap_or_default();
            out.extend(text.chars().map(|c| if c == '\n' { ' ' } else { c }));
            continue;
        }
        match n.tag_name().name() {
            "br" => out.push('\n'),
            "line" => {
                out.push('\n');
                if n.attribute("part").is_some() {
                    draft.says.say("Who sings a line is left out.");
                }
            }
            "chord" => {
                if let Some(chord) = chord(n) {
                    out.push('[');
                    out.push_str(&chord);
                    out.push(']');
                }
            }
            "comment" => {
                comment = n.range().end;
                draft.note(text_of(n), "The comments are in the notes.");
            }
            "tag" => draft.says.say("The formatting is left out."),
            _ => {}
        }
    }
    let tidy: Vec<String> = out
        .split('\n')
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty())
        .collect();
    tidy.join("\n")
}

/// A verse's text, its repeats written out.
fn verse(node: Node, draft: &mut Draft, total: &mut usize) -> Result<String, String> {
    let mut out = String::new();
    let mut optional = false;
    for block in node.children().filter(|c| c.tag_name().name() == "lines") {
        if block.attribute("part").is_some() {
            draft.says.say("Who sings a line is left out.");
        }
        let text = lines(block, draft);
        let asked = block
            .attribute("repeat")
            .and_then(|r| r.parse::<usize>().ok());
        if asked.is_some_and(|r| r > REPEATS) {
            draft.says.look("A repeat is written out 10 times at most.");
        }
        for _ in 0..asked.unwrap_or(1).clamp(1, REPEATS) {
            if !out.is_empty() {
                out.push_str(if optional { "\n/\n" } else { "\n" });
                optional = false;
            }
            out.push_str(&text);
            *total += text.lines().count();
            if *total > 2 * LINE_LIMIT * REPEATS {
                return Err(TOO_LONG.into());
            }
        }
        optional = block.attribute("break") == Some("optional");
    }
    Ok(out)
}

fn properties(properties: Node, draft: &mut Draft) {
    for property in properties.children().filter(Node::is_element) {
        let value = text_of(property);
        let each = |name: &'static str| {
            property
                .children()
                .filter(move |c| c.tag_name().name() == name)
        };
        match property.tag_name().name() {
            "titles" => {
                for title in each("title").map(text_of) {
                    if draft.title.is_empty() {
                        draft.title = title;
                    } else {
                        draft.other_titles.push(title);
                    }
                }
            }
            "authors" => draft.authors.extend(each("author").map(text_of)),
            "songbooks" => {
                for book in each("songbook") {
                    let name = book.attribute("name").unwrap_or_default();
                    let entry = book.attribute("entry").unwrap_or_default();
                    draft.other_titles.push(format!("{name} {entry}"));
                }
            }
            "themes" => each("theme").for_each(|t| draft.tag(&text_of(t))),
            "keywords" => value.split([',', ';']).for_each(|k| draft.tag(k)),
            "comments" => {
                for comment in each("comment").map(text_of) {
                    draft.note(comment, "The comments are in the notes.");
                }
            }
            "copyright" => draft.copyright = value,
            "ccliNo" => draft.ccli = value,
            "key" => draft.key = (!value.is_empty()).then_some(value),
            "tempo" => match value.parse() {
                Ok(tempo) if property.attribute("type") != Some("text") => {
                    draft.tempo = Some(tempo);
                }
                _ => draft.note(format!("Tempo: {value}"), "The tempo is in the notes."),
            },
            "transposition" => draft.says.say("The transposition is left out."),
            "verseOrder" => {}
            other if !value.is_empty() => {
                draft.note(
                    format!("{other}: {value}"),
                    "Other details are in the notes.",
                );
            }
            _ => {}
        }
    }
}

/// A verse as it was read.
struct Verse {
    name: String,
    text: String,
    translations: BTreeMap<String, String>,
}

pub(crate) fn read(name: &str, song: Node) -> Result<Found, String> {
    let mut draft = Draft::default();
    let props = child(song, "properties");
    if let Some(props) = props {
        properties(props, &mut draft);
    }
    let order = props.and_then(|p| child(p, "verseOrder")).map(text_of);
    let order: Vec<String> = order
        .unwrap_or_default()
        .split_whitespace()
        .map(str::to_lowercase)
        .collect();
    if order.len() > LINE_LIMIT {
        return Err(TOO_LONG.into());
    }
    let lyrics = child(song, "lyrics");
    let elements = || lyrics.into_iter().flat_map(|l| l.children());
    if elements().any(|e| e.tag_name().name() == "instrument") {
        draft.says.say("The instrumental parts are left out.");
    }
    let verses = || elements().filter(|e| e.tag_name().name() == "verse");
    let own = verses()
        .find(|v| v.attribute("translit").is_none())
        .and_then(|v| v.attribute("lang"));
    draft.language = own.map(language).unwrap_or_default();

    // The verses in the song's own language first, then what the others give to them.
    let mut all: Vec<Verse> = Vec::new();
    let mut by_name: HashMap<String, Vec<usize>> = HashMap::new();
    let mut others: Vec<(String, String, String)> = Vec::new();
    let mut total = 0;
    for v in verses() {
        let name = v.attribute("name").unwrap_or("v").to_lowercase();
        let text = verse(v, &mut draft, &mut total)?;
        let lang = v.attribute("lang").filter(|l| Some(*l) != own);
        if v.attribute("translit").is_some() {
            let of = v
                .attribute("lang")
                .or(own)
                .map(language)
                .unwrap_or_default();
            others.push((
                name,
                format!("{of} transliteration").trim().to_string(),
                text,
            ));
        } else if let Some(lang) = lang {
            others.push((name, language(lang), text));
        } else {
            by_name.entry(name.clone()).or_default().push(all.len());
            all.push(Verse {
                name,
                text,
                translations: BTreeMap::new(),
            });
        }
        if all.len() + others.len() > LINE_LIMIT {
            return Err(TOO_LONG.into());
        }
    }
    let mut taken: HashMap<(String, String), usize> = HashMap::new();
    for (name, language, text) in others {
        let nth = taken.entry((name.clone(), language.clone())).or_default();
        let at = by_name.get(&name).and_then(|all| all.get(*nth));
        *nth += 1;
        if let Some(verse) = at.and_then(|at| all.get_mut(*at)) {
            verse.translations.insert(language, text);
        } else if let (_, Name::Label(label)) = verse_name(&name) {
            draft.kept.entry(language).or_default().push((label, text));
            draft
                .says
                .look("A translation without a part is kept: look at it in the editor.");
        } else {
            draft.note(text, "A translation without a part is in the notes.");
        }
    }
    sections(&mut draft, all, &order);
    draft.finish(Format::OpenLyrics, name)
}

/// Whether there is something to read: a blank text, or one of `/` lines only, has no words.
fn has_words(text: &str) -> bool {
    text.lines().any(|l| !matches!(l.trim(), "" | "/"))
}

/// Whether two verses have words in the same languages, the song's own among them.
fn same_languages(a: &Verse, b: &Verse) -> bool {
    fn translated(v: &Verse) -> impl Iterator<Item = &String> {
        let all = v.translations.iter();
        all.filter(|t| has_words(t.1)).map(|t| t.0)
    }
    has_words(&a.text) == has_words(&b.text) && translated(a).eq(translated(b))
}

/// Verses with one base name.
struct Group {
    base: String,
    /// Whether the base's name in the order means one verse of that very name: the file has one with words, or one
    /// without that was taken out while the order also names a verse of the group with words.
    exact: bool,
    verses: Vec<Verse>,
}

/// Takes out the halves without words in any language, where another verse of the group has words. Gives back the
/// names that meant only such a half, for the order to skip. An empty verse named like the base is the whole verse
/// instead, unless the order also names a verse of the group with words.
fn drop_empty_halves(groups: &mut [Group], order: &[String]) -> HashSet<String> {
    let ordered: HashSet<&str> = order.iter().map(String::as_str).collect();
    let wordy = |v: &Verse| has_words(&v.text) || v.translations.values().any(|t| has_words(t));
    let mut gone = HashSet::new();
    for group in groups {
        if group.verses.iter().any(wordy) {
            let (kept, empty): (Vec<Verse>, Vec<Verse>) = std::mem::take(&mut group.verses)
                .into_iter()
                .partition(wordy);
            let names: HashSet<&str> = kept.iter().map(|v| v.name.as_str()).collect();
            let halves_named = names.iter().any(|n| ordered.contains(n));
            for name in empty.into_iter().map(|v| v.name) {
                if names.contains(name.as_str()) {
                    continue;
                }
                if name == group.base && !halves_named {
                    group.exact = false;
                } else {
                    gone.insert(name);
                }
            }
            group.verses = kept;
        }
    }
    gone
}

/// The verses as sections and the order as they are sung. Halves (`v1a`, `v1b`) are one part unless the order names
/// them apart or they do not have words in the same languages: a joined part pairs each language with the song's own
/// from the top, so a missing translation would move the next one under other words.
fn sections(draft: &mut Draft, all: Vec<Verse>, order: &[String]) {
    let mut groups: Vec<Group> = Vec::new();
    let mut group_of: HashMap<String, usize> = HashMap::new();
    for verse in all {
        let base = verse_name(&verse.name).0.to_string();
        let at = *group_of.entry(base.clone()).or_insert(groups.len());
        let exact = verse.name == base;
        match groups.get_mut(at) {
            Some(group) => {
                group.exact |= exact;
                group.verses.push(verse);
            }
            None => groups.push(Group {
                base,
                exact,
                verses: vec![verse],
            }),
        }
    }
    let gone = drop_empty_halves(&mut groups, order);
    let order: Vec<&str> = order
        .iter()
        .map(String::as_str)
        .filter(|token| !gone.contains(*token))
        .collect();
    let mut named: HashMap<String, Vec<usize>> = HashMap::new();
    let mut in_order: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, token) in order.iter().enumerate() {
        in_order.entry(*token).or_default().push(i);
    }
    for Group {
        base,
        exact,
        verses,
    } in groups
    {
        let names: Vec<&str> = verses.iter().map(|v| v.name.as_str()).collect();
        // Together when every place where the order names one of them names them all in turn.
        let halves = verses.len() > 1 && names.iter().all(|n| *n != base);
        let mut pairs = verses.iter().zip(verses.iter().skip(1));
        let together = halves && pairs.all(|(a, b)| same_languages(a, b)) && {
            let count = in_order.get(names.first().copied().unwrap_or_default());
            let starts = count.map_or(&[][..], Vec::as_slice);
            let whole = starts.iter().all(|s| {
                let run = order.get(*s..s + names.len());
                run.is_some_and(|run| run.iter().eq(names.iter()))
            });
            whole
                && names
                    .iter()
                    .all(|n| in_order.get(n).map_or(0, Vec::len) == starts.len())
        };
        if together {
            let mut texts = Vec::new();
            let mut translations: BTreeMap<String, Vec<&str>> = BTreeMap::new();
            for v in &verses {
                texts.push(v.text.as_str());
                for (language, text) in &v.translations {
                    translations.entry(language.clone()).or_default().push(text);
                }
            }
            let mut section = Section::new(verse_name(&base).1, &texts.join("\n\n"));
            section.translations = translations
                .into_iter()
                .map(|(l, t)| (l, t.join("\n\n")))
                .collect();
            let at = draft.sections.len();
            if let Some(first) = names.first() {
                named.insert((*first).to_string(), vec![at]);
            }
            named.insert(base, vec![at]);
            draft.sections.push(section);
        } else {
            // A verse of that very name is what the order means by it, not its other halves too.
            for v in verses {
                let at = draft.sections.len();
                named.entry(v.name.clone()).or_insert_with(|| vec![at]);
                if !exact {
                    named.entry(base.clone()).or_default().push(at);
                }
                let mut section = Section::new(verse_name(&v.name).1, &v.text);
                section.translations = v.translations;
                draft.sections.push(section);
            }
        }
    }
    for token in order {
        // The second half of a pair that is one part says nothing more.
        match named.get(token) {
            Some(at) if draft.sung.len() <= LINE_LIMIT => draft.sung.extend(at),
            Some(_) => break,
            None if group_of.contains_key(verse_name(token).0) => {}
            None => draft.says.look(format!(
                "The order names “{token}”, which the song does not have."
            )),
        }
    }
    draft.ordered = !draft.sung.is_empty();
    if draft.sung.is_empty() {
        draft.sung = (0..draft.sections.len()).collect();
    }
}
