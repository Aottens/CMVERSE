//! A song as the editor has it (SNG-05, SNG-01): every field, its parts as one text, each language as another. Read into a
//! song again it is the same song. Made-up words only.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_core::{Command, CoreError, Library, Service, Show, Song, Typed};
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
    assert_eq!(sent.song(), song());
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
    let (again, named) = from_value::<Typed>(typed.clone()).unwrap().read();
    assert_eq!(again, song);
    let c = CoreError::NoPart("C".parse().unwrap());
    assert_eq!(
        named,
        [("Dutch".to_string(), c.clone()), ("Frisian".to_string(), c)]
    );
    // The texts are the one place it comes from: a language taken out of them keeps nothing.
    let mut sent = to_value(&song).unwrap();
    sent["text"] = typed["text"].clone();
    let without = from_value::<Typed>(sent).unwrap().song();
    assert!(to_value(without.typed())
        .unwrap()
        .get("translations")
        .is_none());
}

#[test]
fn sng_05_only_a_title_an_id_and_a_text_make_a_typed_song() {
    let typed: Typed =
        from_value(json!({"id": "s", "title": "Short", "text": "V1:\nOne line\nC:\nSing"}))
            .unwrap();
    let song = typed.song();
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
    assert_eq!(typed.song(), song());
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
    assert_eq!(typed.song(), plain, "opened and saved is no change");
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
    let new = new.song();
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
