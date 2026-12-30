//! SNG-17 and SNG-18: what each format gives, and files that are broken. All songs are made up for this repo.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::expect_used
)]

use cmverse_core::Song;
use cmverse_import::{ending, read, Format, Found};

fn one(name: &str, bytes: &[u8]) -> Found {
    let mut all = read(name, bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(all.len(), 1, "{name}: one song");
    all.remove(0)
}

fn file(name: &str) -> Found {
    let path = format!("{}/tests/songs/{name}", env!("CARGO_MANIFEST_DIR"));
    one(name, &std::fs::read(path).unwrap())
}

fn labels(song: &Song) -> Vec<String> {
    let label = |p: &cmverse_core::Part| p.label.to_string();
    song.parts.iter().map(label).collect()
}

fn part<'a>(song: &'a Song, label: &str) -> &'a str {
    let found = song.parts.iter().find(|p| p.label.to_string() == label);
    &found.unwrap_or_else(|| panic!("no {label}")).text
}

fn order(song: &Song) -> &str {
    song.arrangements.get("Standard").map_or("", String::as_str)
}

/// The same, of what is to be looked at.
fn look(found: &Found, what: &str) -> bool {
    let what = what.to_lowercase();
    found.look.iter().any(|s| s.to_lowercase().contains(&what))
}

fn says(found: &Found, what: &str) -> bool {
    let what = what.to_lowercase();
    found
        .says
        .iter()
        .chain(&found.look)
        .any(|s| s.to_lowercase().contains(&what))
}

#[test]
fn sng_17_plain_text_with_headings_and_a_ccli_footer() {
    let f = file("Lamps Along the Harbour.txt");
    assert_eq!(f.format, Format::Text);
    let s = &f.song;
    assert_eq!(s.id, "");
    assert_eq!(s.title, "Lamps Along the Harbour");
    assert_eq!(s.ccli, "9900001");
    assert_eq!(s.authors, ["Testa Writer", "Probe Composer"]);
    assert!(
        s.copyright.contains("2020 Example Songs"),
        "{}",
        s.copyright
    );
    // The chorus that is written out twice is there once.
    assert_eq!(labels(s), ["V1", "C", "V2"]);
    assert_eq!(order(s), "V1 C V2 C");
    assert_eq!(part(s, "C"), "Come home, come home\nthe light is on");
    // The church's own licence and the terms are nobody's words.
    let all = format!("{}{}{:?}", s.text(), s.notes, s.copyright);
    assert!(
        !all.contains("123456") && !all.contains("Terms of Use"),
        "{all}"
    );
    // The title is not sung, and the row says so.
    assert!(says(&f, "title"), "{:?}", f.says);
}

#[test]
fn sng_17_plain_text_one_author_and_public_domain() {
    let text = "Quiet Field\n\nVerse 1\nQuiet the field\n\nTesta Writer\nCCLI Song # 9900009\nPublic Domain\n";
    let s = one("", text.as_bytes()).song;
    assert_eq!(s.authors, ["Testa Writer"]);
    assert_eq!(s.copyright, "Public Domain");
    assert_eq!(labels(&s), ["V1"]);
}

#[test]
fn sng_17_plain_text_without_headings_is_a_verse_per_block() {
    let s = one(
        "My Song.txt",
        b"First line of one\nsecond line\n\nFirst line of two\nsecond line of two\n",
    )
    .song;
    assert_eq!(s.title, "My Song");
    assert_eq!(labels(&s), ["V1", "V2"]);
    assert_eq!(part(&s, "V1"), "First line of one\nsecond line");
}

#[test]
fn sng_17_plain_text_bare_and_dutch_headings() {
    let text = "Stil Veld\n\nCouplet 1\nStil is het veld\n\nRefrein\nWacht op de dag\n\nen zing\n\n(Couplet 2)\nStil is de nacht\n";
    let s = one("", text.as_bytes()).song;
    assert_eq!(s.title, "Stil Veld");
    assert_eq!(labels(&s), ["V1", "C", "V2"]);
    // With headings a blank line is a slide break.
    assert_eq!(part(&s, "C"), "Wacht op de dag\n\nen zing");
}

#[test]
fn sng_17_a_name_of_a_part_that_is_unknown_becomes_other() {
    let f = one("a.txt", b"[Verse 1]\nOne line\n\n[Interlude]\nLa la la\n");
    assert_eq!(labels(&f.song), ["V1", "O"]);
    assert!(look(&f, "Interlude") && !look(&f, "title"), "{:?}", f.look);
}

#[test]
fn sng_17_two_parts_of_one_name_with_other_words_get_the_next_number() {
    let f = one(
        "a.txt",
        b"[Chorus]\nSing one\n\n[Verse 1]\nWords\n\n[Chorus]\nSing two\n",
    );
    assert_eq!(labels(&f.song), ["C", "V1", "C2"]);
    assert_eq!(part(&f.song, "C2"), "Sing two");
    assert!(look(&f, "C2"), "{:?}", f.look);
}

#[test]
fn sng_17_chords_above_the_words_go_into_them() {
    let s = one(
        "a.txt",
        b"[Verse 1]\nG       C\nBread for the road\nAm\nA day\n",
    )
    .song;
    assert_eq!(part(&s, "V1"), "[G]Bread fo[C]r the road\n[Am]A day");
}

#[test]
fn sng_17_chordpro() {
    let f = file("Bread for the Road.cho");
    assert_eq!(f.format, Format::ChordPro);
    let s = &f.song;
    assert_eq!(s.title, "Bread for the Road");
    // An artist is only an author when nobody else is named.
    assert_eq!(s.authors, ["Testa Writer", "Probe Poet"]);
    assert_eq!(s.copyright, "2021 Example Songs");
    assert_eq!(
        (s.ccli.as_str(), s.key.as_deref(), s.tempo),
        ("9900002", Some("G"), Some(92))
    );
    assert_eq!(labels(s), ["V1", "C", "V2"]);
    assert_eq!(order(s), "V1 C V2 C");
    assert_eq!(part(s, "C"), "[C]Go with the [G]morning");
    assert!(s.notes.contains("a song for leaving"), "{}", s.notes);
    assert!(
        s.notes.to_lowercase().contains("capo") && s.notes.contains('2'),
        "{}",
        s.notes
    );
    // Passed by without a word, and named without its text.
    let row = f.says.join("\n");
    assert!(
        !s.notes.contains("typist") && !row.contains("typist"),
        "{row}"
    );
    assert!(says(&f, "tab"), "{row}");
    assert!(!s.text().contains("--0--"));
}

#[test]
fn sng_17_chordpro_short_directives_artist_and_two_songs() {
    let text = "{t: One}\n{artist: The Examples}\n{soc}\nSing\n{eoc}\n{new_song}\n{t: Two}\n{comment: Verse 1}\nWords here\n";
    let all = read("two.cho", text.as_bytes()).unwrap();
    let titles: Vec<&str> = all.iter().map(|f| f.song.title.as_str()).collect();
    assert_eq!(titles, ["One", "Two"]);
    assert_eq!(all[0].song.authors, ["The Examples"]);
    assert_eq!(labels(&all[0].song), ["C"]);
    assert_eq!(labels(&all[1].song), ["V1"]);
}

#[test]
fn sng_17_openlyrics() {
    let f = file("stone-bridge.xml");
    assert_eq!(f.format, Format::OpenLyrics);
    let s = &f.song;
    assert_eq!(s.title, "Stone Bridge");
    assert_eq!(s.other_titles, ["Stenen brug"]);
    assert_eq!(s.authors, ["Testa Writer", "Probe Composer"]);
    assert_eq!(
        (s.ccli.as_str(), s.key.as_deref(), s.tempo),
        ("9900003", Some("D"), Some(76))
    );
    assert!(s.tags.contains("Journey"));
    assert!(s.notes.contains("Slowly at first"));
    assert_eq!(labels(s), ["V1", "C", "V2"]);
    assert_eq!(order(s), "V1 C V2 C");
    assert_eq!(part(s, "V1"), "Stone upon stone\nover the water");
    assert_eq!(part(s, "C"), "[D]Carry me [A]over");
    assert_eq!(s.language, "English");
    assert_eq!(
        s.parts[0].translations["Dutch"],
        "Steen op steen\nover het water"
    );
    assert!(!s.parts[2].translations.contains_key("Dutch"));
}

/// The body of an OpenLyrics song around `lyrics`, with an order.
fn openlyrics(order: &str, lyrics: &str) -> Found {
    let xml = format!(
        "<song xmlns=\"http://openlyrics.info/namespace/2009/song\" version=\"0.8\"><properties><titles><title>T</title></titles>\
         <verseOrder>{order}</verseOrder></properties><lyrics>{lyrics}</lyrics></song>"
    );
    one("t.xml", xml.as_bytes())
}

#[test]
fn sng_17_openlyrics_verse_halves_breaks_repeats_and_chords_of_0_8() {
    let halves = "<verse name=\"v1a\"><lines>One</lines></verse><verse name=\"v1b\"><lines>Two</lines></verse>";
    let f = openlyrics("v1a v1b", halves);
    assert_eq!(labels(&f.song), ["V1"]);
    assert_eq!(part(&f.song, "V1"), "One\n\nTwo");
    // Named apart in the order, so two parts.
    let f = openlyrics(
        "v1a c v1b c",
        &format!("{halves}<verse name=\"c\"><lines>Sing</lines></verse>"),
    );
    assert_eq!(labels(&f.song).len(), 3);
    assert_eq!(order(&f.song).split_whitespace().count(), 4);
    let f = openlyrics(
        "",
        "<verse name=\"v1\"><lines break=\"optional\">One</lines><lines>Two</lines></verse>",
    );
    assert_eq!(part(&f.song, "V1"), "One\n/\nTwo");
    let f = openlyrics(
        "",
        "<verse name=\"v1\"><lines repeat=\"2\">Again</lines></verse>",
    );
    assert_eq!(part(&f.song, "V1").matches("Again").count(), 2);
    let f = openlyrics(
        "",
        "<verse name=\"v1\"><lines repeat=\"4000000000\">Again</lines></verse>",
    );
    assert_eq!(part(&f.song, "V1").matches("Again").count(), 10);
    let f = openlyrics(
        "",
        "<verse name=\"v1\"><lines><chord name=\"F#m7\"/>Go &amp; see</lines></verse>",
    );
    assert_eq!(part(&f.song, "V1"), "[F#m7]Go & see");
}

#[test]
fn sng_17_opensong_numbered_lines_chords_and_order() {
    let f = file("Winter Orchard");
    assert_eq!(f.format, Format::OpenSong);
    let s = &f.song;
    assert_eq!(s.title, "Winter Orchard");
    assert_eq!(s.other_titles, ["Bare Branches"]);
    assert_eq!(labels(s), ["V1", "V2", "C"]);
    assert_eq!(order(s), "V1 C V2 C");
    // The chord line stands above both, by its column in the words.
    assert_eq!(
        part(s, "V1"),
        "[E]Bare are t[A]he branches\n[B]white is t[E]he ground"
    );
    assert_eq!(
        part(s, "V2"),
        "[E]Green are [A]the branches\n[B]warm is th[E]e ground"
    );
    assert_eq!(part(s, "C"), "Wait for the\n\nspring to come");
    assert!(s.notes.contains("play softly"), "{}", s.notes);
}

#[test]
fn sng_17_the_content_says_what_a_file_is() {
    let path = format!(
        "{}/tests/songs/stone-bridge.xml",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(path).unwrap();
    assert_eq!(one("wrong.txt", &bytes).format, Format::OpenLyrics);
    assert_eq!(
        one("wrong.xml", b"{title: A}\nWords\n").format,
        Format::ChordPro
    );
    // Text with chords in brackets, but no directive, is text.
    assert_eq!(one("a.txt", b"[Verse 1]\n[G]Words\n").format, Format::Text);
}

#[test]
fn sng_17_letters() {
    let f = file("Cafe at the Corner.txt");
    assert_eq!(f.song.title, "Café at the Corner");
    assert_eq!(part(&f.song, "V1"), "The café at the corner is open");
    assert!(look(&f, "accents"), "{:?}", f.look);
    let text = "Café\n\n[Verse 1]\nHet café is open\n";
    let marked = [b"\xef\xbb\xbf", text.as_bytes()].concat();
    let little: Vec<u8> = [0xfeff]
        .into_iter()
        .chain(text.encode_utf16())
        .flat_map(u16::to_le_bytes)
        .collect();
    let big: Vec<u8> = [0xfeff]
        .into_iter()
        .chain(text.encode_utf16())
        .flat_map(u16::to_be_bytes)
        .collect();
    for bytes in [text.as_bytes(), &marked, &little, &big] {
        let f = one("x.txt", bytes);
        assert_eq!(f.song.title, "Café");
        assert!(!says(&f, "accents"), "{:?}", f.says);
    }
    let xml = b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><song><title>Caf\xe9</title><lyrics>[V1]\n Open</lyrics></song>";
    assert_eq!(one("x", xml).song.title, "Café");
}

#[test]
fn sng_18_what_is_not_read_says_why() {
    for (name, bytes) in [
        ("empty.txt", b"".as_slice()),
        ("blank.txt", b" \n\n"),
        ("Someday.pro", b"\x0a\x05hello\x12\x03abc"),
        ("other.xml", b"<html><body>Hello</body></html>"),
        (
            "cut.xml",
            b"<?xml version=\"1.0\"?><song><title>Broken</title><lyrics>[V1]\n cut of",
        ),
        ("binary", b"\x00\x01\x02\x03\x00\x00\x00\xff"),
    ] {
        let why = read(name, bytes).expect_err(name);
        assert!(
            why.len() > 10 && !why.contains("not built yet"),
            "{name}: {why}"
        );
    }
    for bytes in [b"\x0a\x05hello".as_slice(), b"not yet"] {
        let why = read("Someday.pro", bytes).unwrap_err();
        assert!(why.contains("ProPresenter"), "{why}");
    }
    // ChordPro uses the ending too.
    assert_eq!(
        one("a.pro", b"{title: A}\nWords\n").format,
        Format::ChordPro
    );
}

#[test]
fn sng_18_limits_refuse_a_song_whole() {
    let long = format!("[Verse 1]\n{}", "word\n".repeat(2001));
    assert!(read("long.txt", long.as_bytes()).is_err());
    let fine = format!("[Verse 1]\n{}", "word\n".repeat(1900));
    assert!(read("fine.txt", fine.as_bytes()).is_ok());
    assert!(read("big.txt", &vec![b'a'; 5 * 1024 * 1024 + 1]).is_err());
}

#[test]
fn sng_18_xml_fills_in_no_names_of_its_own_and_nests_only_so_deep() {
    let lol = "<?xml version=\"1.0\"?><!DOCTYPE song [<!ENTITY a \"ha\"><!ENTITY b \"&a;&a;&a;&a;\">\
        <!ENTITY f SYSTEM \"file:///etc/hosts\">]><song><title>T</title><lyrics>[V1]\n &b;&f;</lyrics></song>";
    if let Ok(all) = read("lol.xml", lol.as_bytes()) {
        assert!(!all[0].song.text().contains("haha") && !all[0].song.text().contains("localhost"));
    }
    // Ten thousands deep, on the small stack of a thread.
    let deep = format!(
        "<song><lyrics>{}{}</lyrics></song>",
        "<a>".repeat(100_000),
        "</a>".repeat(100_000)
    );
    let thread = std::thread::spawn(move || read("deep.xml", deep.as_bytes()).is_err());
    let _ = thread.join().unwrap();
}

/// Cut anywhere, with bytes changed anywhere: an answer, never a panic, and a song that is given can be written as text.
#[test]
fn sng_18_no_damage_crashes_a_reader() {
    let dir = format!("{}/tests/songs", env!("CARGO_MANIFEST_DIR"));
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let mut dice = move |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        usize::try_from(seed % (n.max(1) as u64)).unwrap()
    };
    let mut tried = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            continue;
        }
        let name = path.file_name().unwrap().to_str().unwrap().to_string();
        let whole = std::fs::read(&path).unwrap();
        for at in 0..whole.len() {
            let _ = read(&name, &whole[..at])
                .map(|all| all.iter().map(|f| f.song.text().len()).sum::<usize>());
        }
        for _ in 0..3000 {
            let mut bytes = whole.clone();
            for _ in 0..=dice(6) {
                let (at, from) = (dice(bytes.len()), dice(bytes.len()));
                match dice(4) {
                    0 => bytes[at] = u8::try_from(dice(256)).unwrap(),
                    1 => drop(bytes.drain(at.min(from)..at.max(from))),
                    2 => bytes.insert(at, b"[]{}<>|;/. \n&"[dice(13)]),
                    _ => bytes.extend_from_within(at.min(from)..at.max(from)),
                }
                if bytes.is_empty() {
                    break;
                }
            }
            if let Ok(all) = read(&name, &bytes) {
                tried += all
                    .iter()
                    .map(|f| f.song.text().len().min(1))
                    .sum::<usize>();
            }
        }
    }
    assert!(tried > 1000, "most are still songs: {tried}");
}

#[test]
fn sng_17_more_of_plain_text() {
    let text = "Long Road\n\nV1:\nOn the road\n\n[Bridge]\nG  C\n\nHold on\n\nCCLI Song No. 9900010\nTesta Writer | Probe Poet\nSung in spring\n";
    let f = one("", text.as_bytes());
    let s = &f.song;
    assert_eq!(
        (s.title.as_str(), s.ccli.as_str()),
        ("Long Road", "9900010")
    );
    assert_eq!(labels(s), ["V1", "B"]);
    assert_eq!(part(s, "B"), "[G] [C]\n\nHold on");
    assert_eq!(s.authors, ["Testa Writer", "Probe Poet"]);
    assert!(s.notes.contains("Sung in spring"), "{}", s.notes);
    assert!(read("", &vec![b'a'; 500 * 1024 + 1]).is_err());
}

#[test]
fn sng_17_more_of_chordpro() {
    let text = "{meta: title Long Road}\n{tag: Travel}\n{key: G}\n{key: A}\n{define: G 1 2 3}\n{x_other: 1}\n{textsize: 12}\n\
        {start_of_verse}\nOn the \\\nroad\n{end_of_verse}\n{start_of_grid}\n| G . |\n{end_of_grid}\n{start_of_interlude}\nLa la\n{end_of_interlude}\n";
    let f = one("a.cho", text.as_bytes());
    let s = &f.song;
    assert_eq!(
        (s.title.as_str(), s.key.as_deref()),
        ("Long Road", Some("G"))
    );
    assert!(s.tags.contains("Travel"));
    assert_eq!(labels(s), ["V1", "O"]);
    assert_eq!(part(s, "V1"), "On the road");
    assert!(
        says(&f, "grid") && says(&f, "interlude") && says(&f, "colours"),
        "{:?}",
        f.says
    );
    assert!(!f.says.join(" ").contains("x_other") && !s.text().contains("| G"));
}

#[test]
fn sng_17_more_of_openlyrics() {
    let xml = "<song xmlns=\"http://openlyrics.info/namespace/2009/song\" version=\"0.9\"><properties><titles><title>T</title></titles>\
        <songbooks><songbook name=\"Blue Book\" entry=\"12\"/></songbooks><keywords>dawn, sea</keywords></properties><lyrics>\
        <verse name=\"v1\" lang=\"he\"><lines part=\"men\"><chord root=\"C\" structure=\"m7\" bass=\"G\"/>One <tag name=\"red\">two</tag></lines></verse>\
        <verse name=\"v1\" lang=\"he\" translit=\"en\"><lines>Wan</lines></verse>\
        <verse name=\"v2\" lang=\"nl\"><lines>Alleen hier</lines></verse>\
        <instrument name=\"i\"><lines/></instrument></lyrics></song>";
    let f = one("t.xml", xml.as_bytes());
    let s = &f.song;
    assert_eq!(s.other_titles, ["Blue Book 12"]);
    assert!(s.tags.contains("dawn") && s.tags.contains("sea"));
    assert_eq!(part(s, "V1"), "[Cm7/G]One two");
    assert_eq!(s.parts[0].translations["Hebrew transliteration"], "Wan");
    // Words in another language without a verse of their own are not lost.
    assert!(s.kept["Dutch"].iter().any(|k| k.1 == "Alleen hier"));
    assert!(
        says(&f, "instrumental") && says(&f, "sings") && says(&f, "formatting"),
        "{:?}",
        f.says
    );
}

#[test]
fn sng_17_more_of_opensong() {
    let xml = "<song><title>T</title><hymn_number>77</hymn_number><theme>Dawn</theme><tempo>Slow</tempo><user1>For Mary</user1><style/>\
        <lyrics>[1]\n One__two|three\n[Solo]\n Alone</lyrics></song>";
    let f = one("t", xml.as_bytes());
    let s = &f.song;
    assert_eq!(
        (labels(s), part(s, "V1")),
        (vec!["V1".to_string(), "O".into()], "Onetwo\nthree")
    );
    assert_eq!(s.other_titles, ["77"]);
    assert!(s.tags.contains("Dawn") && s.tempo.is_none());
    assert!(
        s.notes.contains("Slow") && s.notes.contains("For Mary"),
        "{}",
        s.notes
    );
    assert!(says(&f, "style") && says(&f, "Solo"), "{:?}", f.says);
}

#[test]
fn sng_17_opensong_bar_lines_in_a_row_of_chords() {
    for (above, below) in [
        (".| G     | C", " Amazing morning"),
        (".| G     | C", "1Amazing morning"),
    ] {
        let xml = format!("<song><title>T</title><lyrics>[V1]\n{above}\n{below}</lyrics></song>");
        let f = one("t", xml.as_bytes());
        let text = part(&f.song, "V1");
        // The chords keep their columns, and no bracket is left among the words.
        assert_eq!(text, "Am[G]azing mo[C]rning", "{below}");
    }
}

#[test]
fn sng_17_chordpro_a_heading_comment_inside_its_section() {
    let text = "{t: T}\n{start_of_chorus}\n{comment: Chorus}\n[G]la la\n{end_of_chorus}\n{comment: Verse 1}\nabc\n{chorus}\n";
    let f = one("t.cho", text.as_bytes());
    assert_eq!(labels(&f.song), ["C", "V1"]);
    assert_eq!(f.song.arrangements["Standard"].to_string(), "C V1 C");
}

#[test]
fn sng_17_chordpro_a_comment_that_numbers_its_verse() {
    let text = "{t: T}\n{start_of_verse}\n{comment: Verse 2}\nabc\n{end_of_verse}\n";
    let f = one("t.cho", text.as_bytes());
    assert_eq!(labels(&f.song), ["V2"]);
    assert!(f.look.is_empty(), "{:?}", f.look);
}

#[test]
fn sng_17_a_copyright_line_with_a_bar_is_no_authors() {
    let text =
        "T\n\n[Verse 1]\nSome words here\n\nAda Smith\nCCLI Song # 123\n© 2004 A Music | B Music\n";
    let f = one("t.txt", text.as_bytes());
    assert_eq!(f.song.authors, ["Ada Smith"]);
    assert_eq!(f.song.copyright, "2004 A Music | B Music");
}

#[test]
fn sng_17_opensong_numbered_lines_under_their_own_tag_are_sung_once() {
    let xml = "<song><title>T</title><presentation>V1 C V1</presentation><lyrics>[V1]\n1Aaa bbb\n[C]\n Ccc</lyrics></song>";
    let f = one("t", xml.as_bytes());
    assert_eq!(f.song.arrangements["Standard"], "V1 C V1");
}

#[test]
fn sng_17_openlyrics_a_verse_and_its_other_half_keep_their_places_in_the_order() {
    let verse = |n: &str| format!("<verse name=\"{n}\"><lines>Words of {n}</lines></verse>");
    for names in [["v1", "c", "v1a"], ["v1a", "c", "v1"]] {
        let xml = format!(
            "<song xmlns=\"http://openlyrics.info/namespace/2009/song\" version=\"0.9\"><properties><titles><title>T</title></titles>\
             <verseOrder>v1 c v1a c</verseOrder></properties><lyrics>{}</lyrics></song>",
            names.map(verse).concat()
        );
        let f = one("t.xml", xml.as_bytes());
        let label = |words: &str| {
            let part = f.song.parts.iter().find(|p| p.text == words).unwrap();
            part.label.to_string()
        };
        let (one, half) = (label("Words of v1"), label("Words of v1a"));
        assert_eq!(
            f.song.arrangements["Standard"],
            format!("{one} C {half} C"),
            "{names:?}"
        );
    }
}

#[test]
fn sng_17_chordpro_what_comes_twice_is_kept_and_told() {
    let text = "{title: One}\n{title: Two}\n{copyright: 2020 Words House}\n{copyright: 2021 Music House}\n{copyright}\n\
        {ccli: 11}\n{ccli: 22}\n{tempo: 80}\n{tempo: 90}\n{tempo: 80}\nSome words\n";
    let f = one("t.cho", text.as_bytes());
    let s = &f.song;
    assert_eq!(
        (s.title.as_str(), s.copyright.as_str()),
        ("One", "2020 Words House")
    );
    assert_eq!((s.ccli.as_str(), s.tempo), ("11", Some(80)));
    assert_eq!(s.other_titles, ["Two"]);
    for kept in ["2021 Music House", "22", "90"] {
        assert!(s.notes.contains(kept), "{kept}: {}", s.notes);
    }
    assert!(
        !s.notes.contains("80"),
        "the same once more is nothing new: {}",
        s.notes
    );
    assert!(says(&f, "notes"), "{:?}", f.says);
}

#[test]
fn sng_17_opensong_words_beside_numbered_ones_are_in_the_order() {
    let xml = "<song><title>T</title><presentation>V1 C</presentation><lyrics>[V1]\n Aaa\n1Bbb\n[C]\n Ccc</lyrics></song>";
    let f = one("t", xml.as_bytes());
    let order = &f.song.arrangements["Standard"];
    let sung: Vec<&str> = order.split(' ').map(|l| part(&f.song, l)).collect();
    assert_eq!(sung, ["Aaa", "Bbb", "Ccc"], "{order}");
}

fn opensong(order: &str, lyrics: &str) -> Found {
    let xml = format!(
        "<song><title>T</title><presentation>{order}</presentation><lyrics>{lyrics}</lyrics></song>"
    );
    one("t", xml.as_bytes())
}

/// FIX-135: the tag as typed first, then the part it is read as.
#[test]
fn sng_17_opensong_the_order_finds_a_part_by_what_it_is_read_as() {
    let verses = "[V1]\n One\n[V2]\n Two\n";
    for (order_typed, lyrics, sung) in [
        ("V1 C1 V2 C1", format!("{verses}[C]\n Sing"), "V1 C V2 C"),
        ("V1 C V2 C", format!("{verses}[C1]\n Sing"), "V1 C V2 C"),
        ("V1 C", "[V]\n One\n[C]\n Sing".into(), "V1 C"),
        ("V C", "[V1]\n One\n[C]\n Sing".into(), "V1 C"),
        ("1 C 2", format!("{verses}[C]\n Sing"), "V1 C V2"),
        ("V2 V1", "[1]\n One\n[2]\n Two".into(), "V2 V1"),
        // Verses without a number are numbered as they come.
        ("V2 V1", "[V]\n One\n[V]\n Two".into(), "V2 V1"),
        // The part that is called V1, not the one without a number, which becomes V2.
        ("1 V", "[V]\n Two\n[V1]\n One".into(), "V1 V2"),
        // A tag without words is no part: the words of that name are meant.
        ("V C", "[V]\n[V1]\n One\n[C]\n Sing".into(), "V1 C"),
    ] {
        let f = opensong(order_typed, &lyrics);
        assert_eq!(order(&f.song), sung, "{order_typed} with {lyrics}");
        assert!(!look(&f, "does not have"), "{order_typed}: {:?}", f.look);
    }
}

/// FIX-135: as typed stays first.
#[test]
fn sng_17_opensong_the_order_takes_the_tag_as_typed_first() {
    let f = opensong("C1 C C1", "[C]\n Sing\n[C1]\n Shout");
    let sung: Vec<&str> = order(&f.song)
        .split(' ')
        .map(|l| part(&f.song, l))
        .collect();
    assert_eq!(sung, ["Shout", "Sing", "Shout"]);
    // `V` is every numbered verse under it, `V1` one of them.
    let f = opensong("V C V1", "[V]\n1One\n2Two\n[C]\n Sing");
    assert_eq!(order(&f.song), "V1 V2 C V1");
    // What neither finds is named.
    let f = opensong("V1 C2", "[V1]\n One\n[C]\n Sing");
    assert_eq!(order(&f.song), "V1");
    assert!(look(&f, "C2"), "{:?}", f.look);
}

/// FIX-139: a part with words that the order never sings is named.
#[test]
fn sng_17_opensong_a_part_the_order_leaves_out_is_named() {
    let f = opensong("V C V C", "[V]\n One\n[C]\n Sing\n[V]\n Two");
    assert_eq!(order(&f.song), "V1 C V1 C");
    assert!(look(&f, "order leaves out V2."), "{:?}", f.look);
    let f = opensong("V1", "[V1]\n One\n[C]\n Sing\n[B]\n Hold\n[T]\n");
    assert!(look(&f, "order leaves out C, B."), "{:?}", f.look);
    for (order, lyrics) in [
        ("V1 C", "[V1]\n One\n[C]\n Sing"),
        // The same words twice are one part; without an order every part is sung.
        ("V1 C", "[V1]\n One\n[C]\n Sing\n[C]\n Sing"),
        ("", "[V1]\n One\n[C]\n Sing"),
        ("X", "[V1]\n One\n[C]\n Sing"),
    ] {
        let f = opensong(order, lyrics);
        assert!(!look(&f, "leaves out"), "{order}: {:?}", f.look);
    }
}

/// FIX-146: a half without words is no part, and asks for none again.
#[test]
fn sng_17_openlyrics_a_half_without_words_is_no_part() {
    let verse = |name: &str, lang: &str, words: &str| {
        format!("<verse name=\"{name}\" lang=\"{lang}\"><lines>{words}</lines></verse>")
    };
    let one = verse("v1a", "en", "One");
    let c = verse("c", "en", "Sing");
    let empty = verse("v1b", "en", "");
    let een = verse("v1a", "nl", "Een");
    let leeg = verse("v1b", "nl", "");
    let last = verse("v1c", "en", "Three");
    for (typed, lyrics, sung) in [
        ("v1a v1b c", format!("{one}{empty}{c}"), "V1 C"),
        ("v1 c", format!("{one}{empty}{c}"), "V1 C"),
        ("v1a c v1b c", format!("{one}{empty}{c}"), "V1 C C"),
        ("v1a v1b c", format!("{one}{empty}{c}{een}"), "V1 C"),
        ("v1a v1b c", format!("{one}{empty}{c}{een}{leeg}"), "V1 C"),
        // The halves around it are still one part.
        ("v1a v1b v1c c", format!("{one}{empty}{last}{c}"), "V1 C"),
        // `v1` itself is without words, not its half.
        (
            "v1 v1a c",
            format!("{}{one}{c}", verse("v1", "en", "")),
            "V1 C",
        ),
    ] {
        let f = openlyrics(typed, &lyrics);
        assert_eq!(labels(&f.song), ["V1", "C"], "{typed}: {lyrics}");
        assert_eq!(order(&f.song), sung, "{typed}: {lyrics}");
        assert!(!look(&f, "does not have"), "{typed}: {:?}", f.look);
    }
    let f = openlyrics("", &format!("{one}{empty}{c}"));
    assert_eq!(order(&f.song), "", "as it is written");
    // A verse with no words at all is still named.
    let f = openlyrics("c", &format!("{empty}{c}"));
    assert!(look(&f, "no words"), "{:?}", f.look);
}

/// FIX-143: `v1` without words beside its halves is the whole verse, unless the order also names a half with words.
#[test]
fn sng_17_openlyrics_an_empty_verse_beside_its_halves_is_the_whole_verse() {
    let verse = |name: &str, lang: &str, words: &str| {
        format!("<verse name=\"{name}\" lang=\"{lang}\"><lines>{words}</lines></verse>")
    };
    let whole = verse("v1", "en", "");
    let one = verse("v1a", "en", "One");
    let two = verse("v1b", "en", "Two");
    let c = verse("c1", "en", "Sing");
    let joined = format!("{whole}{one}{two}{c}");
    // Halves with other languages stay apart, and `v1` is both of them.
    let apart = format!("{joined}{}", verse("v1b", "nl", "Twee"));
    // The first half has no words either: naming it says nothing about `v1`.
    let last = format!("{whole}{}{two}{c}", verse("v1a", "en", ""));
    for (typed, lyrics, sung) in [
        ("v1 c1 v1", &joined, "V1 C V1"),
        ("v1 c1 v1", &format!("{one}{two}{whole}{c}"), "V1 C V1"),
        ("v1 c1 v1", &apart, "V1 V2 C V1 V2"),
        ("v1 v1a c1", &last, "V1 C"),
        ("v1 v1a v1b c1", &joined, "V1 C"),
        ("v1 v1a c1 v1b", &joined, "V1 C V2"),
    ] {
        let f = openlyrics(typed, lyrics);
        assert_eq!(order(&f.song), sung, "{typed}: {lyrics}");
        assert!(!look(&f, "does not have"), "{typed}: {:?}", f.look);
        assert!(!look(&f, "no words"), "{typed}: {:?}", f.look);
    }
}

/// FIX-144: an order that finds no words is not followed, and leaves nothing out.
#[test]
fn sng_17_opensong_an_order_without_words_is_not_followed() {
    let lyrics = "[V1]\n One\n[C]\n[B]\n Hold";
    for typed in ["C", "C C", "C X"] {
        let f = opensong(typed, lyrics);
        assert_eq!(labels(&f.song), ["V1", "B"], "{typed}");
        assert_eq!(order(&f.song), "", "{typed}: as it is written");
        assert!(!look(&f, "leaves out"), "{typed}: {:?}", f.look);
        // The part without words is still named.
        assert!(look(&f, "C has no words"), "{typed}: {:?}", f.look);
    }
    // What comes twice is sung twice, as without an order.
    let f = opensong("C", "[V1]\n One\n[B]\n Hold\n[V1]\n One\n[C]\n");
    assert_eq!(order(&f.song), "V1 B V1");
    // One that finds words is followed, whatever else it names.
    let f = opensong("C V1", lyrics);
    assert_eq!(order(&f.song), "V1");
    assert!(look(&f, "order leaves out B."), "{:?}", f.look);
}

/// FIX-145: a title from the file's name loses only what a folder takes for an ending.
#[test]
fn sng_17_a_title_from_the_name_of_the_file_loses_only_its_ending() {
    let xml = b"<song><lyrics>[V1]\n One</lyrics></song>";
    for (name, title) in [
        ("Psalm 119.1", "Psalm 119.1"),
        ("Psalm 119.2", "Psalm 119.2"),
        ("No.3", "No.3"),
        ("Amen.", "Amen."),
        ("1. Amazing Lamp", "1. Amazing Lamp"),
        ("Psalms/Book 1.5/Psalm 119.1", "Psalm 119.1"),
        ("Psalms v.b/Amen", "Amen"),
        ("Harbour.txt", "Harbour"),
        ("Psalm 119.1.XML", "Psalm 119.1"),
        ("Amen..xml", "Amen."),
        ("St.Patrick", "St"),
    ] {
        assert_eq!(one(name, xml).song.title, title, "{name}");
    }
}

/// FIX-145: the one rule of what an ending is, for a folder and for a title.
#[test]
fn sng_18_what_an_ending_is() {
    for (name, is) in [
        ("Harbour.txt", Some("txt")),
        ("Psalm 119.1.xml", Some("xml")),
        ("St.Patrick", Some("Patrick")),
        ("Harbour", None),
        ("St. Patrick", None),
        ("Psalm 119.1", None),
        ("Amen.", None),
        (".txt", None),
        ("", None),
    ] {
        assert_eq!(ending(name), is, "{name}");
    }
}
