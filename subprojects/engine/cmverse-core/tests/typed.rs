//! A song as the editor has it (SNG-05, SNG-01): every field, its parts as one text, each language as another. Read into a
//! song again it is the same song. Made-up words only.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{Command, CoreError, Library, Part, Service, Show, Song, Typed};
use serde_json::{from_value, json, to_value, Value};

fn whole() -> Value {
    json!({
        "id": "morning", "title": "Morning Over Water", "other_titles": ["Over Water", "Morning; again"],
        "authors": ["A. Maker", "B. Writer"], "copyright": "© 2026 A. Maker", "ccli": "7000001",
        "language": "English", "key": "F#m", "tempo": 72, "tags": ["morning", "quiet"],
        "notes": "Begin softly.\nNo drums.", "layout": "full",
        "parts": [
            {"label": "V1", "text": "[G]The morning comes\n\nover the water\n/\nand stays",
             "translations": {"Dutch": "De morgen komt"}},
            {"label": "C", "text": "Sing", "translations": {"Dutch": "Zing", "Frisian": "Sjong"}},
            {"label": "B", "text": ""}],
        "arrangements": {"Standard": "V1 C B", "Short": "V1 X9 C"}
    })
}

fn song() -> Song {
    from_value(whole()).unwrap()
}

#[test]
fn sng_05_a_typed_song_has_every_field_and_its_parts_as_text() {
    let typed = to_value(song().typed()).unwrap();
    let mut fields = whole();
    fields.as_object_mut().unwrap().remove("parts");
    for (name, value) in fields.as_object().unwrap() {
        assert_eq!(&typed[name], value, "{name}");
    }
    assert!(
        typed.get("parts").is_none(),
        "the parts are the text: {typed}"
    );
    assert_eq!(typed["text"], song().text());
    assert_eq!(
        typed["translations"],
        json!({"Dutch": song().translation_text("Dutch"), "Frisian": song().translation_text("Frisian")})
    );
}

#[test]
fn sng_05_a_typed_song_read_again_is_the_same_song() {
    let sent: Typed = from_value(to_value(song().typed()).unwrap()).unwrap();
    assert_eq!(sent.read(&Library::default()).0, song());
}

/// SNG-02: what is kept under a label that is gone stands in its language's text, also when the language has nothing else.
#[test]
fn sng_02_a_typed_song_has_what_is_kept_in_its_languages_and_read_again_is_the_same() {
    let mut song = song();
    song.set_text("[Verse 1]\nThe morning");
    let typed = to_value(song.typed()).unwrap();
    assert_eq!(
        typed["translations"],
        json!({"Dutch": "[Verse 1]\nDe morgen komt\n\n[Chorus]\nZing", "Frisian": "[Verse 1]\n\n[Chorus]\nSjong"})
    );
    let (again, named) = from_value::<Typed>(typed.clone())
        .unwrap()
        .read(&Library::default());
    assert_eq!(again, song);
    let c = CoreError::NoPart("C".parse().unwrap());
    assert_eq!(
        named,
        [("Dutch".to_string(), c.clone()), ("Frisian".to_string(), c)]
    );
    // The texts are the one place it comes from: a language taken out of them keeps nothing.
    let mut sent = to_value(&song).unwrap();
    sent["text"] = typed["text"].clone();
    let without = from_value::<Typed>(sent)
        .unwrap()
        .read(&Library::default())
        .0;
    assert!(to_value(without.typed())
        .unwrap()
        .get("translations")
        .is_none());
}

/// The review of #84: a part that is taken out leaves its translation behind, named, and never to the part that is left; not
/// when that one has none, nor in a song that was never saved, nor for a part that was never saved.
#[test]
fn sng_02_the_translation_of_a_part_taken_out_never_goes_to_another_with_its_label() {
    let chorus = |text: &str, dutch: &str| json!({"label": "C", "text": text, "translations": {"Dutch": dutch}});
    let one = json!({"label": "C", "text": "Sing"});
    let dutch = "[Chorus]\n\n[Chorus]\nZing weer";
    let c = CoreError::NoPart("C".parse().unwrap());
    for parts in [
        Some(json!([one, chorus("Sing again", "Zing weer")])),
        Some(json!([one])),
        None,
    ] {
        let mut library = Library::default();
        if let Some(parts) = &parts {
            let song = json!({"id": "s", "title": "Morning", "parts": parts});
            library.add_song(from_value(song).unwrap()).unwrap();
        }
        let read = |library: &Library, dutch: &str| {
            let sent = json!({"id": "s", "title": "Morning", "text": "[Chorus]\nSing", "translations": {"Dutch": dutch}});
            from_value::<Typed>(sent).unwrap().read(library)
        };
        let (song, named) = read(&library, dutch);
        assert!(song.parts[0].translations.is_empty(), "{parts:?}");
        assert_eq!(named, [("Dutch".to_string(), c.clone())], "{parts:?}");
        assert_eq!(song.translation_text("Dutch"), dutch);
        // Saved, and its words changed after that: still nobody's.
        library.songs.insert("s".into(), song);
        let (song, named) = read(&library, &dutch.replace("weer", "nog eens"));
        assert!(song.parts[0].translations.is_empty(), "{parts:?}");
        assert_eq!(named.len(), 1);
    }
}

/// The other way: a kept translation given the part's label is that part's, and stays it while the text is typed on after *Save*.
#[test]
fn sng_02_a_kept_translation_given_another_label_stays_that_parts_after_save() {
    let mut library = Library::default();
    let mut song = song();
    song.set_text("[Verse 1]\nThe morning\n\n[Bridge]\nSing");
    library.add_song(song).unwrap();
    for words in ["Zing", "Zing", "Zing nu"] {
        let sent = json!({"id": "morning", "title": "Morning", "text": "[Verse 1]\nThe morning\n\n[Bridge]\nSing",
            "translations": {"Dutch": format!("[Verse 1]\nDe morgen\n\n[Bridge]\n\n[Bridge]\n{words}")}});
        let (song, named) = from_value::<Typed>(sent).unwrap().read(&library);
        assert!(named.is_empty(), "{named:?}");
        assert_eq!(song.parts[1].translations["Dutch"], words);
        assert_eq!(song.kept.len(), 0, "Frisian was taken out");
        library.songs.insert("morning".into(), song);
    }
}

/// Saves the texts as the editor sends them, and gives the song and what is named.
fn save(library: &mut Library, text: &str, dutch: &str) -> (Song, Vec<CoreError>) {
    let sent =
        json!({"id": "s", "title": "Morning", "text": text, "translations": {"Dutch": dutch}});
    let (song, named) = from_value::<Typed>(sent).unwrap().read(library);
    library.songs.insert("s".into(), song.clone());
    (song, named.into_iter().map(|(_, e)| e).collect())
}

fn dutch(song: &Song) -> Vec<&str> {
    let of = |p| Option::map_or(p, "", String::as_str);
    let parts = song.parts.iter();
    parts.map(|p| of(p.translations.get("Dutch"))).collect()
}

/// The second review of #84. What is in the song, what its parts are renamed to, the Dutch with its labels changed, whose it is.
#[test]
fn sng_02_a_kept_translation_given_another_label_goes_to_the_part_that_misses_one() {
    let table = [
        // Another part still has the old label.
        (
            "C:\na\nC:\nb",
            "C:\nX\nC:\nY",
            "C:\na\nC2:\nb",
            "C:\nX\nC2:\nC2:\nY",
            ["X", "Y"],
            0,
        ),
        // Two renamed, in their order.
        (
            "C:\na\nC:\nb",
            "C:\nX\nC:\nY",
            "B:\na\nB:\nb",
            "B:\nB:\nB:\nX\nB:\nY",
            ["X", "Y"],
            0,
        ),
        // The part with the label already has its own.
        (
            "V1:\na\nB:\nb",
            "V1:\nX\nB:\nY",
            "B:\na\nB:\nb",
            "B:\nY\nB:\nB:\nX",
            ["Y", "X"],
            0,
        ),
        // Two miss one and there is one: nothing tells whose it is, so it is named and on no slide.
        (
            "V1:\na\nB:\nb",
            "V1:\nX",
            "B:\na\nB:\nb",
            "B:\nB:\nB:\nX",
            ["", ""],
            1,
        ),
        (
            "B:\nb\nV1:\na",
            "V1:\nX",
            "B:\nb\nB:\na",
            "B:\nB:\nB:\nX",
            ["", ""],
            1,
        ),
    ];
    for (text, first, renamed, given, whose, named) in table {
        let mut library = Library::default();
        save(&mut library, text, first);
        // The rename saved first, as the tab of the language still has the old labels.
        save(&mut library, renamed, first);
        // Saved twice the same: the editor keeps the text as it was typed.
        for _ in 0..2 {
            let (song, found) = save(&mut library, renamed, given);
            assert_eq!(dutch(&song), whose, "{given:?}");
            assert_eq!(found.len(), named, "{given:?}");
        }
    }
}

/// FIX-113: several edits come together without *Save* between them. Words typed for a part that was taken out are named and
/// nobody's; they never go to a part that is left. `most` is what the editor saw: how many parts a label had since *Save*.
#[test]
fn sng_02_words_for_a_part_taken_out_before_save_never_go_to_another_with_its_label() {
    let two = "C:\na\nC:\nb";
    let table = [
        // The first one's translation cleared, one typed under the second, the second taken out.
        (two, "C:\nX\nC:", "C:\na", "C:\n\nC:\nZ", json!({})),
        (two, "C:\nX\nC:\nY", "C:\na", "C:\n\nC:\nZ", json!({})),
        // The first one taken out: nothing tells whose the words are.
        (two, "C:\nX\nC:\nY", "C:\nb", "C:\n\nC:\nZ", json!({})),
        // An unrelated kept translation taken away, one typed under the second, the second taken out.
        (two, "C:\n\nC:\n\nB:\nW", "C:\na", "C:\n\nC:\nZ", json!({})),
        // The same with a second part that was never saved: only the editor knows that it was there.
        ("C:\na", "C:\nX", "C:\na", "C:\n\nC:\nZ", json!({"C": 2})),
        (
            "C:\na",
            "C:\n\nB:\nW",
            "C:\na",
            "C:\n\nC:\nZ",
            json!({"C": 2, "B": 1}),
        ),
        // Three, and two are left.
        (
            "C:\na\nC:\nb\nC:\nc",
            "C:\nX\nC:\nY\nC:",
            "C:\na\nC:\nb",
            "C:\nX\nC:\n\nC:\nZ",
            json!({}),
        ),
    ];
    for (text, first, left, typed, most) in table {
        let mut library = Library::default();
        save(&mut library, text, first);
        let read = |library: &Library| {
            let sent = json!({"id": "s", "title": "Morning", "text": left, "translations": {"Dutch": typed}, "most": most});
            from_value::<Typed>(sent).unwrap().read(library)
        };
        let (song, named) = read(&library);
        assert!(!dutch(&song).contains(&"Z"), "{first:?} {typed:?} {most}");
        let c: CoreError = CoreError::NoPart("C".parse().unwrap());
        assert_eq!(named, [("Dutch".to_string(), c)], "{first:?} {typed:?}");
        assert!(song.translation_text("Dutch").ends_with("[Chorus]\nZ"));
        // Saved, and the text sent again as it was typed: still nobody's.
        library.songs.insert("s".into(), song.clone());
        assert_eq!(
            save(&mut library, left, typed).0,
            song,
            "{first:?} {typed:?}"
        );
    }
}

/// `most` only holds words back: a label that lost no part takes a kept translation as before, and it is not saved nor sent back.
#[test]
fn sng_02_what_the_editor_saw_changes_nothing_else() {
    let mut library = Library::default();
    save(&mut library, "V1:\na\nB:\nb", "V1:\nX\nV2:\nY");
    for most in [
        json!({"V1": 1, "B": 1, "V2": 3}),
        json!({"B": 0, "nonsense": 9}),
    ] {
        let sent = json!({"id": "s", "title": "Morning", "text": "V1:\na\nB:\nb",
            "translations": {"Dutch": "V1:\nX\nB:\n\nB:\nY"}, "most": most});
        let (song, named) = from_value::<Typed>(sent).unwrap().read(&library);
        assert!(named.is_empty(), "{named:?}");
        assert_eq!(dutch(&song), ["X", "Y"]);
        assert!(to_value(song.typed()).unwrap().get("most").is_none());
        assert!(to_value(&song).unwrap().get("most").is_none());
    }
}

/// Whatever is typed: every word of a language is with one part or kept, once, and what is kept is named; the same text saved again
/// changes nothing; and opened and saved is no change.
#[test]
fn sng_02_no_word_of_a_language_is_lost_and_saving_twice_is_saving_once() {
    let mut seed = 7u32;
    let mut any = |n: usize| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) as usize % n
    };
    for _ in 0..20_000 {
        let mut library = Library::default();
        for _ in 0..3 {
            let mut text = String::new();
            for n in 0..any(4) {
                text += &format!("{}:\npart {n}\n", ["C", "B", "V2"][any(3)]);
            }
            let (mut typed, mut words) = (String::new(), Vec::new());
            for n in 0..any(5) {
                typed += &format!("{}:\n", ["C", "B", "V2"][any(3)]);
                if any(3) > 0 {
                    typed += &format!("woord {n}\n");
                    words.push(format!("woord {n}"));
                }
            }
            let before = library.songs.get("s").cloned();
            let (song, named) = save(&mut library, &text, &typed);
            // Under a label that lost a part no words move: the n-th part has the n-th text, or none (FIX-113).
            for (n, part) in song.parts.iter().enumerate() {
                let is = |l: &str| l == format!("{}:", part.label);
                let of = |parts: &[Part]| parts.iter().filter(|p| p.label == part.label).count();
                if before
                    .as_ref()
                    .is_some_and(|b| of(&song.parts) < of(&b.parts))
                {
                    let place = of(&song.parts[..n]);
                    let lines: Vec<&str> = typed.lines().collect();
                    let own = (0..lines.len()).filter(|i| is(lines[*i])).nth(place);
                    let words = own
                        .and_then(|i| lines.get(i + 1))
                        .filter(|w| w.starts_with("woord"));
                    let has = part.translations.get("Dutch").map(String::as_str);
                    assert_eq!(has, words.copied(), "{text:?} {typed:?}");
                }
            }
            let kept = song.kept.get("Dutch").into_iter().flatten();
            let mut there: Vec<String> = kept.map(|(_, words)| words.clone()).collect();
            assert!(there.is_empty() || !named.is_empty(), "{text:?} {typed:?}");
            there.extend(
                dutch(&song)
                    .iter()
                    .filter(|w| !w.is_empty())
                    .map(|w| w.to_string()),
            );
            there.sort();
            assert_eq!(there, words, "{text:?} {typed:?}");
            assert_eq!(
                save(&mut library, &text, &typed).0,
                song,
                "{text:?} {typed:?}"
            );
            let opened = song.translation_text("Dutch");
            assert_eq!(
                save(&mut library, &text, &opened).0,
                song,
                "{text:?} {typed:?}"
            );
        }
    }
}

#[test]
fn sng_05_only_a_title_an_id_and_a_text_make_a_typed_song() {
    let typed: Typed =
        from_value(json!({"id": "s", "title": "Short", "text": "V1:\nOne line\nC:\nSing"}))
            .unwrap();
    let song = typed.read(&Library::default()).0;
    let parts: Vec<(String, &str)> = song
        .parts
        .iter()
        .map(|p| (p.label.to_string(), p.text.as_str()))
        .collect();
    assert_eq!(
        parts,
        [("V1".to_string(), "One line"), ("C".to_string(), "Sing")]
    );
    assert!(from_value::<Typed>(json!({"id": "s", "title": "No text"})).is_err());
}

/// The text is the one place where the parts come from: parts sent beside it count for nothing.
#[test]
fn sng_05_parts_sent_beside_the_text_count_for_nothing() {
    let mut sent = to_value(song().typed()).unwrap();
    sent["parts"] = json!([{"label": "C", "text": "Old", "translations": {"Greek": "Old"}}]);
    let typed: Typed = from_value(sent).unwrap();
    assert_eq!(typed.read(&Library::default()).0, song());
}

fn show() -> Show {
    let mut library = Library::default();
    library.add_song(song()).unwrap();
    Show::new(library, Service::default()).unwrap()
}

#[test]
fn sng_01_a_saved_song_takes_the_place_of_the_one_with_its_id() {
    let mut show = show();
    let mut new = song();
    new.title = "Evening Over Water".into();
    new.set_text("[Verse 1]\nA zebra at the shore");
    show.save_song(new.clone()).unwrap();
    assert_eq!(show.library().songs["morning"], new);
    // The search follows (SNG-04).
    for text in ["evening", "zebra"] {
        assert_eq!(show.search(text).len(), 1, "{text}");
    }
    assert!(show.search("quiet drums sing").is_empty());
}

#[test]
fn sng_01_a_song_without_a_title_is_not_saved() {
    let mut show = show();
    for blank in ["", "  "] {
        let mut new = song();
        new.title = blank.into();
        assert_eq!(show.save_song(new), Err(CoreError::NoTitle));
    }
    assert_eq!(show.library().songs["morning"], song());
}

/// An editor that still has a song open that was removed meanwhile does not bring it back.
#[test]
fn sng_01_a_song_that_was_removed_is_not_saved_again() {
    let mut show = show();
    show.apply(0, Command::RemoveSong("morning".into()))
        .unwrap();
    assert_eq!(show.save_song(song()), Err(CoreError::SongGone));
    assert!(show.library().songs.is_empty());
}

#[test]
fn sng_03_every_typed_song_has_a_standard_arrangement() {
    let mut plain = song();
    plain.arrangements.clear();
    let typed = plain.typed();
    assert_eq!(
        to_value(&typed).unwrap()["arrangements"],
        json!({"Standard": ""}),
        "empty: the order of the text"
    );
    assert_eq!(
        typed.read(&Library::default()).0,
        plain,
        "opened and saved is no change"
    );
    let mut short = song();
    short.arrangements.remove("Standard");
    let typed = to_value(short.typed()).unwrap();
    assert_eq!(
        typed["arrangements"],
        json!({"Short": "V1 X9 C", "Standard": ""})
    );
}

/// SNG-15: an id the library never had is a new song's; only a title is needed.
#[test]
fn sng_15_a_new_song_is_in_the_library_after_save() {
    let mut show = show();
    let new: Typed =
        from_value(json!({"id": "new", "title": "Quiet Harbour", "text": ""})).unwrap();
    let new = new.read(&Library::default()).0;
    assert_eq!(show.check_song(&new), Ok(()));
    assert_eq!(show.library().songs.len(), 1, "not before Save");
    show.save_song(new.clone()).unwrap();
    assert_eq!(show.library().songs["new"], new);
    assert_eq!(show.search("harbour").len(), 1);
    let mut blank = new;
    blank.id = "blank".into();
    blank.title = " ".into();
    assert_eq!(show.save_song(blank), Err(CoreError::NoTitle));
}

/// The song that has the title already is named by its own title: capitals, accents and punctuation do not count, as in the
/// search (SNG-04), and one of its other titles counts too. Only for a new song: a song of the library is no news to itself.
#[test]
fn sng_15_a_title_the_library_has_already_is_named() {
    let show = show();
    let titled = |id: &str, title: &str| {
        let mut s = song();
        (s.id, s.title) = (id.into(), title.into());
        s
    };
    for title in ["Morning Over Water", " morning, over WATER!", "Over Water"] {
        let new = titled("new", title);
        assert_eq!(show.same_title(&new), Some("Morning Over Water"), "{title}");
        assert_eq!(show.check_song(&new), Ok(()), "it stops no save");
    }
    for title in ["Morning Over", "Morning Over Waters", "", "!"] {
        assert_eq!(show.same_title(&titled("new", title)), None, "{title}");
    }
    assert_eq!(show.same_title(&song()), None);
}
