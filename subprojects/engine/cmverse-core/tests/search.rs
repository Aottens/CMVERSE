//! SNG-04: search takes what the operator remembers (title, other title, author, CCLI number or any words of the text),
//! in any order, ignoring capitals, accents and punctuation, with the last word unfinished. Order: title starts with
//! it, title holds it, first line, text. 10 000 songs within 50 ms. Every song here is made up.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use std::time::{Duration, Instant};

use cmverse_core::{Command, Library, Service, Show, Song};
use serde_json::{from_value, json, Value};

fn song(value: Value) -> Song {
    from_value(value).unwrap()
}

/// Six made-up songs, each found in another way.
fn few() -> Vec<Song> {
    vec![
        song(
            json!({"id": "morning", "title": "Morning Over Water", "other_titles": ["Over the Bay"],
            "authors": ["A. Maker"], "ccli": "7000001",
            "parts": [{"label": "V1", "text": "The [G]morning breaks [D]over water\nLight on the waves"},
                      {"label": "C", "text": "Sing, o sing"}]}),
        ),
        song(json!({"id": "good", "title": "Good Morning Song",
            "parts": [{"label": "V1", "text": "Wake and stand"}]})),
        song(json!({"id": "dawn", "title": "Dawn Chorus",
            "parts": [{"label": "V1", "text": "Morning comes again\nover the hills"}]})),
        song(
            json!({"id": "harbour", "title": "Harbour Light", "authors": ["B. Writer", "Zoë Ångström"],
            "ccli": "7000002",
            "parts": [{"label": "V1", "text": "A light on the harbour\nCalls the morning home"}]}),
        ),
        song(json!({"id": "apres", "title": "Après la pluie",
            "parts": [{"label": "V1", "text": "Le ciel s'éclaircit"}]})),
        song(json!({"id": "dont", "title": "Don't Let Go",
            "parts": [{"label": "V1", "text": "Hold, [Am]hold on"}]})),
    ]
}

fn show(songs: Vec<Song>) -> Show {
    let mut library = Library::default();
    for s in songs {
        library.songs.insert(s.id.clone(), s);
    }
    Show::new(library, Service::default()).unwrap()
}

fn ids(show: &Show, text: &str) -> Vec<String> {
    show.search(text)
        .into_iter()
        .map(|s| s.id.clone())
        .collect()
}

#[test]
fn sng_04_search_finds_a_song_by_title_other_title_author_ccli_number_and_text() {
    let show = show(few());
    assert_eq!(ids(&show, "harbour light"), ["harbour"], "title");
    assert_eq!(ids(&show, "bay"), ["morning"], "other title");
    assert_eq!(ids(&show, "writer"), ["harbour"], "author");
    assert_eq!(ids(&show, "maker"), ["morning"], "author");
    assert_eq!(ids(&show, "7000002"), ["harbour"], "CCLI number");
    assert_eq!(ids(&show, "waves"), ["morning"], "a word of the text");
    assert_eq!(ids(&show, "calls the"), ["harbour"], "words of the text");
}

#[test]
fn sng_04_search_ignores_capitals_accents_punctuation_and_word_order() {
    let show = show(few());
    assert_eq!(ids(&show, "HARBOUR"), ["harbour"]);
    assert_eq!(ids(&show, "apres"), ["apres"], "è as e");
    assert_eq!(ids(&show, "zoe angstrom"), ["harbour"], "ë and Å");
    // A word with an apostrophe is found as one word and as its pieces.
    assert_eq!(ids(&show, "ÉCLAIRCIT"), ["apres"]);
    assert_eq!(ids(&show, "s'eclaircit"), ["apres"]);
    assert_eq!(ids(&show, "seclaircit"), ["apres"]);
    assert_eq!(ids(&show, "dont"), ["dont"]);
    assert_eq!(ids(&show, "don t"), ["dont"]);
    assert_eq!(
        ids(&show, "don't, let!"),
        ["dont"],
        "punctuation in the search too"
    );
    assert_eq!(ids(&show, "sing o"), ["morning"], "a comma in the text");
    assert_eq!(ids(&show, "water morning"), ["morning"], "any order");
    assert_eq!(
        ids(&show, "light writer"),
        ["harbour"],
        "words from title and author together"
    );
}

#[test]
fn sng_04_the_last_word_may_be_unfinished_the_others_not() {
    let show = show(few());
    assert_eq!(ids(&show, "harb"), ["harbour"]);
    assert_eq!(ids(&show, "light harb"), ["harbour"]);
    assert_eq!(ids(&show, "700000"), ["harbour", "morning"], "by title");
    assert!(
        ids(&show, "harb light").is_empty(),
        "only the last word is unfinished"
    );
    assert!(ids(&show, "zzz").is_empty(), "no song matches");
}

#[test]
fn sng_04_the_text_is_searched_without_its_chord_marks() {
    let show = show(few());
    // `[G]morning` and `[D]over` are the words morning and over; the chords themselves are no words.
    assert_eq!(ids(&show, "breaks over"), ["morning"]);
    assert!(ids(&show, "am").is_empty(), "{:?}", ids(&show, "am"));
    assert_eq!(ids(&show, "hold on"), ["dont"]);
}

#[test]
fn sng_04_the_order_is_title_starts_title_holds_first_line_then_text() {
    let show = show(few());
    // Morning Over Water starts with it, Good Morning Song holds it, Dawn Chorus has it in its first line, Harbour
    // Light further on in its text.
    assert_eq!(
        ids(&show, "morning"),
        ["morning", "good", "dawn", "harbour"]
    );
    assert_eq!(
        ids(&show, "morn"),
        ["morning", "good", "dawn", "harbour"],
        "unfinished too"
    );
    // An other title counts as a title: Over the Bay starts with it, Dawn Chorus has it in its text only.
    assert_eq!(ids(&show, "over"), ["morning", "dawn"]);
}

#[test]
fn sng_04_songs_in_one_place_of_the_order_go_by_title() {
    let show = show(vec![
        song(json!({"id": "b", "title": "Light of the Bay"})),
        song(json!({"id": "a", "title": "Light of all"})),
        song(json!({"id": "c", "title": "light of the Bay"})),
    ]);
    // Capitals do not count, then the id decides: the same search gives the same order every time.
    assert_eq!(ids(&show, "light"), ["a", "b", "c"]);
    assert_eq!(ids(&show, "light"), ids(&show, "light"));
}

#[test]
fn sng_04_an_empty_search_gives_every_song_by_title() {
    let show = show(few());
    let all = ["apres", "dawn", "dont", "good", "harbour", "morning"];
    assert_eq!(ids(&show, ""), all);
    assert_eq!(ids(&show, "  ,  "), all, "punctuation alone is empty");
}

#[test]
fn sng_04_search_follows_the_library_as_it_is_edited() {
    let mut show = show(few());
    show.apply(
        0,
        Command::SetSong(song(json!({"id": "new", "title": "Quiet Harbour"}))),
    )
    .unwrap();
    assert_eq!(ids(&show, "harbour"), ["harbour", "new"]);
    show.apply(0, Command::RemoveSong("harbour".into()))
        .unwrap();
    assert_eq!(ids(&show, "harbour"), ["new"]);
    show.apply(
        0,
        Command::SetSong(song(json!({"id": "new", "title": "Still Water"}))),
    )
    .unwrap();
    assert!(ids(&show, "harbour").is_empty());
}

// --- 10 000 made-up songs -------------------------------------------------------------------------------------------

/// A made-up word from made-up syllables, the same for the same number.
fn word(n: u64) -> String {
    const SYLLABLES: [&str; 24] = [
        "ka", "lo", "mi", "ren", "sa", "tu", "vel", "no", "pi", "dra", "es", "gor", "ha", "jun",
        "ke", "lin", "mo", "ne", "or", "qua", "ri", "sol", "ta", "ur",
    ];
    let mut n = n;
    let mut w = String::new();
    for _ in 0..(2 + n % 2) {
        w.push_str(SYLLABLES[(n % 24) as usize]);
        n /= 24;
    }
    w
}

/// 10 000 songs of made-up words: a title of three, an other title for every third song, two authors, a CCLI
/// number, and four parts of four lines of six words.
fn library(count: u64) -> Show {
    let mut seed: u64 = 20261221;
    let mut next = move || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) % 4000
    };
    let mut songs = Vec::new();
    for i in 0..count {
        let mut words = |n: usize| (0..n).map(|_| word(next())).collect::<Vec<_>>().join(" ");
        let title = words(3);
        let other = if i % 3 == 0 { vec![words(2)] } else { vec![] };
        let authors = vec![words(2), words(2)];
        let parts: Vec<Value> = ["V1", "C", "V2", "B"]
            .iter()
            .map(|label| {
                let text = (0..4).map(|_| words(6)).collect::<Vec<_>>().join("\n");
                json!({"label": label, "text": text})
            })
            .collect();
        songs.push(song(
            json!({"id": format!("s{i:05}"), "title": title, "other_titles": other,
            "authors": authors, "ccli": format!("{}", 7_000_000 + i), "parts": parts}),
        ));
    }
    show(songs)
}

#[test]
fn sng_04_ten_thousand_songs_are_searched_within_50_ms() {
    let show = library(10_000);
    let one = show.search("").into_iter().nth(4321).unwrap().clone();
    let first_line = one.parts[0].text.lines().next().unwrap().to_string();
    let searches = [
        "k".to_string(), // the first letter of many words: thousands of songs
        "ka".to_string(),
        "lo mi".to_string(),
        one.title.clone(),       // a whole title
        first_line.clone(),      // a line of text
        one.ccli.clone(),        // a CCLI number
        "7000".to_string(),      // the start of every CCLI number
        "zzzz qqqq".to_string(), // nothing
        String::new(),           // every song
    ];
    let mut slowest = Duration::ZERO;
    for text in &searches {
        // The best of three, so that the machine's other work does not count.
        let time = (0..3)
            .map(|_| {
                let start = Instant::now();
                let found = show.search(text).len();
                (start.elapsed(), found)
            })
            .min()
            .unwrap();
        eprintln!("{text:?}: {} songs in {:?}", time.1, time.0);
        slowest = slowest.max(time.0);
    }
    assert!(
        slowest < Duration::from_millis(50),
        "SNG-04: the slowest search took {slowest:?}"
    );
    // What was looked for is found, and first.
    assert_eq!(show.search(&one.title)[0].id, one.id);
    assert!(show.search(&first_line).iter().any(|s| s.id == one.id));
    assert_eq!(show.search(&one.ccli)[0].id, one.id);
    assert_eq!(show.search("").len(), 10_000);
}
