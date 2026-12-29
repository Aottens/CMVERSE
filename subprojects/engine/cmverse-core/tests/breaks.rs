//! SNG-06: a part is broken into slides at the user's own marks and by what fits the leading screen's layout. The core
//! decides, the measuring comes in as a function: here a plain one (a letter half as wide as its size, a line 1.2 high);
//! the screens' own text layout is measured in `cmverse-daemon/tests/breaks.rs`. The words are made up.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cloned_ref_to_slice_refs
)]

use cmverse_core::{Command, Layer, Layout, Library, LiveSlide, Look, Service, Show, Song};
use serde_json::{from_value, json, Value};

/// Lines as long as those of real songs, 32 to 43 letters: each fits one row of 43 letters.
const LINES: [&str; 8] = [
    "The morning comes over the quiet water",
    "and every window slowly turns to gold",
    "the harbour wakes, the gulls begin to call",
    "and nobody remembers it was cold",
    "We carry what the night has left behind us",
    "down to the place where all the rivers meet",
    "and set it on the tide before it finds us",
    "and walk back home with sand upon our feet",
];

fn lines(n: usize) -> Vec<String> {
    (0..n)
        .map(|i| format!("{}{}", LINES[i % 8], i / 8))
        .collect()
}

fn verse(range: std::ops::Range<usize>) -> String {
    LINES[range].join("\n")
}

/// Whether every text of the layer fits its box at `size`, second language under the first.
fn fits(layer: &Layer, size: f32) -> bool {
    layer.boxes.iter().all(|b| {
        let row = (b.w / (size * 0.5)).floor().max(1.0);
        let second = b.second.as_ref().map_or("", |s| s.text.as_str());
        let rows: f32 = b
            .text
            .split('\n')
            .chain(second.split('\n').filter(|l| !l.is_empty()))
            .map(|l| (l.chars().count() as f32 / row).ceil().max(1.0))
            .sum();
        rows * size * 1.2 <= b.h + 0.01
    })
}

/// A slide box five lines high at its size of 80, a row 43 letters.
fn room(style: Value) -> Value {
    let mut all = json!({"size": 80});
    all.as_object_mut()
        .unwrap()
        .extend(style.as_object().unwrap().clone());
    json!({"id": "full", "name": "Full", "width": 1920, "height": 1080, "boxes": [
        {"x": 96, "y": 54, "w": 1728, "h": 480, "content": "slide", "style": all}]})
}

fn song(parts: Value, standard: &str) -> Song {
    from_value(json!({"id": "a", "title": "Harbour", "parts": parts, "arrangements": {"Standard": standard}}))
        .unwrap()
}

/// A service with the song between two items, broken by `fits`.
fn show_with(layouts: &[Value], look: Value, song: Song) -> Show {
    let mut library = Library::default();
    for l in layouts {
        let l: Layout = from_value(l.clone()).unwrap();
        library.layouts.insert(l.id.clone(), l);
    }
    let look: Look = from_value(look).unwrap();
    library.looks.insert(look.id.clone(), look);
    library.songs.insert(song.id.clone(), song);
    let service: Service = from_value(
        json!({"id": "sunday", "name": "Sunday", "look": "look", "items": [
        {"id": "hello", "kind": "slides", "title": "Hello", "slides": ["hello"]},
        {"id": "a", "kind": "song", "song": "a"},
        {"id": "bye", "kind": "slides", "title": "Bye", "slides": ["bye"]}]}),
    )
    .unwrap();
    let mut show = Show::new(library, service).unwrap();
    show.break_songs(&mut fits);
    show
}

fn look() -> Value {
    json!({"id": "look", "name": "Look", "leading": "room", "screens": {"room": "full"}})
}

fn slides(show: &Show) -> Vec<String> {
    let item = &show.service().items[1];
    show.slides(item)
        .iter()
        .map(|s| s.text.to_string())
        .collect()
}

/// The slides of a song of one verse in a layout with this type.
fn broken_in(style: Value, text: &str) -> Vec<String> {
    let song = song(json!([{"label": "V1", "text": text}]), "V1");
    slides(&show_with(&[room(style)], look(), song))
}

fn broken(text: &str) -> Vec<String> {
    broken_in(json!({}), text)
}

fn live(show: &Show) -> String {
    show.scene("room").unwrap().slide.unwrap().boxes[0]
        .text
        .clone()
}

fn run(show: &mut Show, now: &mut u64, command: Command) -> String {
    *now += 1000;
    show.apply(*now, command).unwrap();
    live(show)
}

fn part(label: &str) -> Command {
    Command::ToPart(label.parse().unwrap())
}

#[test]
fn sng_06_a_part_that_fits_is_one_slide_as_it_was_typed() {
    for n in 1..=5 {
        assert_eq!(broken(&verse(0..n)), [verse(0..n)], "{n} lines");
    }
    // A part without text is still a slide, as before.
    assert_eq!(broken(""), [""]);
}

#[test]
fn sng_06_a_blank_line_always_breaks() {
    let text = format!("{}\n\n{}", verse(0..2), verse(2..4));
    assert_eq!(broken(&text), [verse(0..2), verse(2..4)]);
    // More blank lines, spaces in them, and blank lines at the ends make no empty slide.
    let text = format!("\n{}\n \n\n{}\n\n", verse(0..1), verse(1..4));
    assert_eq!(broken(&text), [verse(0..1), verse(1..4)]);
    // Also where nothing is measured, and in a part that is broken by what fits as well.
    let text = format!("{}\n\n{}", verse(0..2), verse(0..8));
    assert_eq!(broken(&text), [verse(0..2), verse(0..4), verse(4..8)]);
}

#[test]
fn sng_06_a_slash_breaks_only_when_needed_and_is_never_shown() {
    let text = format!("{}\n/\n{}", verse(0..2), verse(2..4));
    assert_eq!(broken(&text), [verse(0..4)], "four lines fit");
    let text = format!("{}\n / \n{}", verse(0..3), verse(3..8));
    assert_eq!(broken(&text), [verse(0..3), verse(3..8)], "eight do not");
    // Of several only the ones that are needed.
    let text = format!("{}\n/\n{}\n/\n{}", verse(0..2), verse(2..4), verse(4..6));
    assert_eq!(broken(&text), [verse(0..4), verse(4..6)]);
    // What does not fit between two marks is shared out by itself.
    let text = format!("{}\n/\n{}", verse(0..2), verse(0..6));
    assert_eq!(broken(&text), [verse(0..2), verse(0..3), verse(3..6)]);
    // Nothing but marks is an empty slide.
    assert_eq!(broken("/\n\n/"), [""]);
}

#[test]
fn sng_06_a_slash_inside_a_line_is_text() {
    for text in ["now / and then", "[G/B]now and/or then", "[/B]never"] {
        assert_eq!(broken(text), [text]);
    }
}

#[test]
fn sng_06_the_lines_are_shared_out_and_no_line_stands_alone() {
    let counts = |n: usize| -> Vec<usize> {
        let all = broken(&lines(n).join("\n"));
        assert_eq!(all.join("\n"), lines(n).join("\n"), "{n}: every line, once");
        all.iter().map(|s| s.lines().count()).collect()
    };
    assert_eq!(counts(6), [3, 3]);
    assert_eq!(counts(7), [4, 3]);
    assert_eq!(counts(8), [4, 4]);
    assert_eq!(counts(11), [4, 4, 3]);
    for n in 2..=30 {
        let counts = counts(n);
        assert!(
            counts.iter().all(|c| (2..=5).contains(c)),
            "{n}: {counts:?}"
        );
        assert_eq!(
            counts.len(),
            n.div_ceil(5),
            "{n}: no more slides than needed"
        );
    }
}

#[test]
fn sng_06_a_line_is_not_left_alone_because_its_neighbours_are_long() {
    // Eight rows at the smallest size, five on a slide: the first two lines take two rows each.
    let long = format!("{} {}", LINES[0], LINES[1]);
    let text = [&long, &long, LINES[2], LINES[3], LINES[4], LINES[5]].join("\n");
    let all = broken_in(json!({"smallest": 80}), &text);
    assert_eq!(all.len(), 2, "{all:?}");
    assert!(all.iter().all(|s| s.lines().count() > 1), "{all:?}");
}

#[test]
fn sng_06_the_text_is_never_smaller_than_the_smallest_size_of_the_layout() {
    // Four typed lines are within the five of the layout, but each takes two rows, and eight fit only at a size of 50.
    let long: Vec<String> = (0..4)
        .map(|i| format!("{} {}", LINES[i], LINES[i + 4]))
        .collect();
    let text = long.join("\n");
    assert_eq!(broken(&text), [text.clone()], "no limit: it gets smaller");
    assert_eq!(broken_in(json!({"smallest": 45}), &text), [text.clone()]);
    let two = [long[..2].join("\n"), long[2..].join("\n")];
    assert_eq!(broken_in(json!({"smallest": 70}), &text), two);
    // A size under the smallest is as it was asked for.
    let small = json!({"size": 40, "smallest": 200});
    assert_eq!(broken_in(small, &text), [text]);
}

#[test]
fn sng_06_one_line_that_is_too_long_breaks_between_its_words() {
    // Eight typed lines pasted as one, 330 letters: eight rows of 43.
    let line = LINES.join(" ");
    assert_eq!(broken(&line), [line.clone()], "no limit: it gets smaller");
    let all = broken_in(json!({"smallest": 80}), &line);
    assert!(all.len() > 1, "{all:?}");
    assert_eq!(all.join(" "), line, "every word, once");
    let counts: Vec<usize> = all.iter().map(|s| s.split(' ').count()).collect();
    assert!(counts.iter().max().unwrap() - counts.iter().min().unwrap() <= 1);
    // A chord mark with a space in it stays whole.
    let marked = line.replace("the ", "[* two times]the ");
    let all = broken_in(json!({"smallest": 80}), &marked);
    assert!(all.len() > 1);
    for s in &all {
        assert_eq!(s.matches('[').count(), s.matches(']').count(), "{s}");
    }
    // A word cannot break: it gets smaller, as on every screen (LAY-03).
    let word = "a".repeat(400);
    assert_eq!(broken_in(json!({"smallest": 80}), &word), [word]);
}

#[test]
fn sng_06_a_box_that_fills_itself_breaks_only_by_its_smallest_size() {
    let text = verse(0..8);
    assert_eq!(broken_in(json!({"fill_box": true}), &text), [text.clone()]);
    let all = broken_in(json!({"fill_box": true, "smallest": 80}), &text);
    assert_eq!(all, [verse(0..4), verse(4..8)]);
}

#[test]
fn sng_06_a_line_of_chords_stays_with_the_line_under_it() {
    let pairs = |r: std::ops::Range<usize>| -> String {
        let all: Vec<String> = r.map(|i| format!("[G]   [C]\n{}", LINES[i])).collect();
        all.join("\n")
    };
    // The room shows no chords, so only the sung lines count.
    assert_eq!(broken(&pairs(0..5)), [pairs(0..5)]);
    assert_eq!(broken(&pairs(0..6)), [pairs(0..3), pairs(3..6)]);
    // A last line of chords stays with the line before it.
    let end = format!("{}\n[G] [D]", verse(0..6));
    assert_eq!(
        broken(&end),
        [verse(0..3), format!("{}\n[G] [D]", verse(3..6))]
    );
}

/// Both languages under each other, each of its slides as `first|second`.
fn in_two(text: &str, dutch: &str) -> Vec<String> {
    let mut full = room(json!({}));
    full["boxes"][0]["languages"] = json!("under_each_other");
    let part = json!([{"label": "V1", "text": text, "translations": {"Dutch": dutch}}]);
    let mut show = show_with(&[full], look(), song(part, "V1"));
    let (mut now, mut all) = (0, Vec::new());
    for _ in 0..slides(&show).len() + 1 {
        run(&mut show, &mut now, Command::Go);
        let b = show.scene("room").unwrap().slide.unwrap().boxes.remove(0);
        all.push(format!(
            "{}|{}",
            b.text,
            b.second.map_or(String::new(), |s| s.text)
        ));
    }
    all.split_off(1)
}

#[test]
fn sng_06_a_translation_goes_with_its_lines_and_counts_for_what_fits() {
    // Two rows of each language fit in five, three do not.
    assert_eq!(
        in_two("a\nb\nc\nd", "1\n2\n3\n4"),
        ["a\nb|1\n2", "c\nd|3\n4"]
    );
    // Too few lines: the rest has none. Too many: they go with the last line.
    assert_eq!(in_two("a\nb\n\nc\nd", "1\n2\n3"), ["a\nb|1\n2", "c\nd|3"]);
    assert_eq!(in_two("a\n\nb", "1\n2\n3"), ["a|1", "b|2\n3"]);
    // As many blocks in both: block by block.
    assert_eq!(in_two("a\nb\n\nc", "1\n\n2\n3"), ["a\nb|1", "c|2\n3"]);
    // A line of chords takes no line of the translation (LAY-06).
    assert_eq!(in_two("[G]\na\n\n[C]\nb", "1\n2"), ["a|1", "b|2"]);
}

#[test]
fn sng_06_the_leading_screen_sets_the_breaks_for_every_screen() {
    let mut low = room(json!({}));
    low["id"] = json!("low");
    low["boxes"][0]["h"] = json!(200);
    let layouts = [
        room(json!({})),
        low,
        json!({"id": "bare", "name": "Bare", "width": 1920, "height": 1080, "boxes": []}),
    ];
    let count = |screens: Value, leading: Value| {
        let look = json!({"id": "look", "name": "Look", "leading": leading, "screens": screens});
        let song = song(json!([{"label": "V1", "text": verse(0..8)}]), "V1");
        slides(&show_with(&layouts, look, song)).len()
    };
    let both = json!({"room": "full", "stream": "low"});
    assert_eq!(count(both.clone(), json!("room")), 2);
    assert_eq!(count(both.clone(), json!("stream")), 4);
    assert_eq!(count(both, Value::Null), 2, "the first by name");
    // The layout of the look for a song, not that for the other kinds.
    let kinds = json!({"room": {"layout": "full", "kinds": {"song": "low"}}});
    assert_eq!(count(kinds, json!("room")), 4);
    // A screen that shows a zone of another one: that one's layout.
    let zone = json!({"room": {"zone": {"screen": "wide", "zone": "Centre"}}, "wide": "low"});
    assert_eq!(count(zone, json!("room")), 4);
    // A leading screen without the song's text, or without its layout: the user's marks only.
    assert_eq!(count(json!({"room": "bare"}), json!("room")), 1);
    assert_eq!(count(json!({"room": "gone"}), json!("room")), 1);
    assert_eq!(
        count(
            json!({"room": {"layout": "full", "layers": ["background"]}}),
            json!("room")
        ),
        1
    );
}

/// `V1` in two slides, `C` in one, `B` (left out of the arrangement) in two.
fn three_parts() -> Song {
    song(
        json!([{"label": "V1", "text": "v one\n\nv two"}, {"label": "C", "text": "c one\n\nc two\n\nc three"},
               {"label": "B", "text": "b one\n\nb two"}]),
        "V1 C V1 C",
    )
}

#[test]
fn sng_06_go_and_back_walk_over_the_slides_of_a_part() {
    let mut show = show_with(&[room(json!({}))], look(), three_parts());
    let mut now = 0;
    let order = [
        "hello", "v one", "v two", "c one", "c two", "c three", "v one", "v two", "c one", "c two",
        "c three", "bye",
    ];
    for text in order {
        assert_eq!(run(&mut show, &mut now, Command::Go), text);
    }
    for text in order.iter().rev().skip(1) {
        assert_eq!(run(&mut show, &mut now, Command::Back), *text);
    }
    let labels: Vec<String> = show.slides(&show.service().items[1])[..5]
        .iter()
        .map(|s| s.label.unwrap().to_string())
        .collect();
    assert_eq!(labels, ["V1", "V1", "C", "C", "C"]);
}

#[test]
fn liv_02_a_part_key_goes_to_the_first_slide_of_the_live_part_else_the_next_else_the_last() {
    let mut show = show_with(&[room(json!({}))], look(), three_parts());
    let mut now = 0;
    let to = |index| Command::ToSlide {
        item: "a".into(),
        index,
    };
    let index = |show: &Show| show.live().slide.as_ref().unwrap().index;
    // On the second slide of the first chorus: the chorus again from its first.
    run(&mut show, &mut now, to(3));
    assert_eq!(run(&mut show, &mut now, part("C")), "c one");
    assert_eq!(index(&show), 2);
    // From there the next verse, not the one before.
    run(&mut show, &mut now, part("V1"));
    assert_eq!(index(&show), 5);
    // After the last verse: the last one before, from its first slide.
    run(&mut show, &mut now, to(8));
    run(&mut show, &mut now, part("V1"));
    assert_eq!(index(&show), 5);
}

/// FIX-70: the live slide is gone, by an edit or a new break, and the key of its part goes to that part where the service
/// is, not to a later time it is sung.
#[test]
fn liv_02_the_key_of_the_live_part_stays_with_it_when_its_slide_is_gone() {
    let to = |index| Command::ToSlide {
        item: "a".into(),
        index,
    };
    let sung = |chorus: &str, high_as: u32, order: &str, index: usize| {
        let parts = json!([{"label": "V1", "text": "v one"}, {"label": "C", "text": chorus},
            {"label": "V2", "text": "v two"}, {"label": "B", "text": "bridge"}]);
        let mut show = show_with(&[high(high_as)], look(), song(parts, order));
        run(&mut show, &mut 0, to(index));
        show
    };
    let goes_to = |show: &Show, label: &str| {
        let mut show = show.clone();
        run(&mut show, &mut 9000, part(label));
        let slide = show.live().slide.clone().unwrap();
        (slide.index, slide.piece)
    };
    // The third of four slides of the first chorus is on, and becomes half a slide.
    let mut show = sung(&verse(0..8), 2, "V1 C V2 C", 3);
    make_high(&mut show, 4);
    assert_eq!(place(&show), (2, true));
    assert_eq!(goes_to(&show, "C"), (1, 0));
    assert_eq!(goes_to(&show, "V2"), (3, 0), "another part: the next one");
    // The same with the chorus twice after each other: the second is the live one.
    let mut show = sung(&verse(0..8), 2, "V1 C C V2 C", 5);
    make_high(&mut show, 4);
    assert_eq!(place(&show), (3, true));
    assert_eq!(goes_to(&show, "C"), (3, 0));
    // The last slide of the first chorus is on and goes out: Go brings the verse, the chorus is still there.
    let mut show = sung("c one\n\nc two", 5, "V1 C V2 C", 2);
    let mut edited = show.library().songs["a"].clone();
    edited.parts[1].text = "c one".into();
    show.apply(0, Command::SetSong(edited)).unwrap();
    show.break_songs(&mut fits);
    assert_eq!(place(&show), (2, true));
    assert_eq!(goes_to(&show, "C"), (1, 0));
    // The chorus twice after each other, and one of its slides goes out: each time stays with its own.
    for (chorus, index, edited_to, at, of) in [
        ("c one\n\nc two", 2, "c one", 2, 1),
        ("c one\n\nc two", 4, "c one", 3, 2),
        ("c one\n\nc two", 1, "c two", 1, 1),
        ("c one\n\nc two", 3, "c two", 2, 2),
        ("c one\n\nc two\n\nc three", 2, "c one\n\nc three", 2, 1),
    ] {
        let mut show = sung(chorus, 5, "V1 C C V2", index);
        let mut edited = show.library().songs["a"].clone();
        edited.parts[1].text = edited_to.into();
        show.apply(0, Command::SetSong(edited)).unwrap();
        show.break_songs(&mut fits);
        assert_eq!(place(&show), (at, true), "{index} in {chorus:?}");
        assert_eq!(goes_to(&show, "C"), (of, 0), "{index} in {chorus:?}");
    }
    // The live part went out of the arrangement: the next one, as from any other part.
    for (before, index, after, key, at) in [
        ("V1 C V2 C", 1, "V1 V2 C", "C", 2),
        ("V1 B V2 V1", 1, "V1 V2 V1", "V1", 2),
        ("V1 B V2", 1, "V1 V2", "V1", 0),
    ] {
        let mut show = sung("c one", 5, before, index);
        let mut edited = show.library().songs["a"].clone();
        edited.arrangements.insert("Standard".into(), after.into());
        show.apply(0, Command::SetSong(edited)).unwrap();
        show.break_songs(&mut fits);
        assert_eq!(place(&show), (1, true));
        assert_eq!(goes_to(&show, key), (at, 0), "{key} in {after}");
    }
}

#[test]
fn liv_02_a_part_beside_the_arrangement_is_shown_slide_by_slide() {
    let mut show = show_with(&[room(json!({}))], look(), three_parts());
    let mut now = 0;
    let item = show.service().items[1].clone();
    let aside: Vec<&str> = show.aside(&item).iter().map(|s| s.text).collect();
    assert_eq!(aside, ["b one", "b two"]);
    run(
        &mut show,
        &mut now,
        Command::ToSlide {
            item: "a".into(),
            index: 2,
        },
    );
    assert_eq!(run(&mut show, &mut now, part("B")), "b one");
    let next = show.next().unwrap();
    assert_eq!((next.index, next.aside.is_some(), next.piece), (2, true, 1));
    assert_eq!(run(&mut show, &mut now, Command::Go), "b two");
    assert_eq!(run(&mut show, &mut now, Command::Back), "b one");
    assert_eq!(run(&mut show, &mut now, Command::Go), "b two");
    assert_eq!(
        run(&mut show, &mut now, Command::Go),
        "c two",
        "where it was"
    );
    // Back from the first slide of a part from aside: what was on before it.
    run(&mut show, &mut now, part("B"));
    assert_eq!(run(&mut show, &mut now, Command::Back), "c two");
}

#[test]
fn lay_06_the_stage_shows_the_next_slide_of_a_part_and_each_label_of_the_arrangement_once() {
    let mut full = room(json!({}));
    let extra = json!([{"x": 0, "y": 600, "w": 900, "h": 100, "content": "next_slide"},
        {"x": 0, "y": 700, "w": 900, "h": 100, "content": "arrangement"},
        {"x": 0, "y": 800, "w": 900, "h": 100, "content": "part"}]);
    let boxes = full["boxes"].as_array_mut().unwrap();
    boxes.extend(extra.as_array().unwrap().clone());
    let mut show = show_with(&[full], look(), three_parts());
    let mut now = 0;
    let stage = |show: &Show| {
        let b = show.scene("room").unwrap().slide.unwrap().boxes;
        let mark = b[2].mark.clone().unwrap();
        (
            b[1].text.clone(),
            b[2].text.clone(),
            (mark.start, mark.end),
            b[3].text.clone(),
        )
    };
    let line = "V1 C V1 C".to_string();
    run(
        &mut show,
        &mut now,
        Command::ToSlide {
            item: "a".into(),
            index: 3,
        },
    );
    assert_eq!(
        stage(&show),
        ("c three".into(), line.clone(), (3, 4), "C".into())
    );
    run(
        &mut show,
        &mut now,
        Command::ToSlide {
            item: "a".into(),
            index: 6,
        },
    );
    assert_eq!(
        stage(&show),
        ("c one".into(), line.clone(), (5, 7), "V1".into())
    );
    run(&mut show, &mut now, part("B"));
    assert_eq!(stage(&show), ("b two".into(), line, (5, 7), "B".into()));
}

#[test]
fn sng_06_only_the_songs_of_the_service_are_measured_and_only_once() {
    let mut library = show_with(&[room(json!({}))], look(), three_parts())
        .library()
        .clone();
    library.breaks.clear();
    for n in 0..10_000 {
        let id = format!("s{n}");
        let song = Song {
            id: id.clone(),
            ..song(json!([{"label": "V1", "text": verse(0..8)}]), "V1")
        };
        library.songs.insert(id, song);
    }
    let service: Service = from_value(json!({"id": "sunday", "name": "Sunday", "look": "look", "items": [
        {"id": "a", "kind": "song", "song": "s1"}, {"id": "b", "kind": "song", "song": "s2"}, {"id": "c", "kind": "song", "song": "s1"}]}))
    .unwrap();
    let mut show = Show::new(library, service).unwrap();
    let measured = |show: &mut Show| {
        let mut n = 0;
        show.break_songs(&mut |layer: &Layer, size| {
            n += 1;
            fits(layer, size)
        });
        n
    };
    let two = measured(&mut show);
    assert!(two > 0 && two < 200, "{two} for two songs");
    assert_eq!(measured(&mut show), 0, "nothing changed");
    show.apply(0, Command::Go).unwrap();
    assert_eq!(measured(&mut show), 0, "a Go measures nothing");
    // An edit measures the one song, a song outside the service none, another layout all.
    let edited = |id: &str| {
        Command::SetSong(Song {
            id: id.into(),
            ..song(json!([{"label": "V1", "text": verse(0..7)}]), "V1")
        })
    };
    show.apply(0, edited("s1")).unwrap();
    assert!((1..two).contains(&measured(&mut show)));
    assert_eq!(slides_of(&show, 0), [verse(0..4), verse(4..7)]);
    show.apply(0, edited("s9")).unwrap();
    assert_eq!(measured(&mut show), 0);
    let mut low = room(json!({}));
    low["boxes"][0]["h"] = json!(200);
    show.save_layout(from_value(low).unwrap()).unwrap();
    assert!(measured(&mut show) > 0);
    assert_eq!(slides_of(&show, 1).len(), 4);
}

fn slides_of(show: &Show, item: usize) -> Vec<String> {
    let item = &show.service().items[item];
    show.slides(item)
        .iter()
        .map(|s| s.text.to_string())
        .collect()
}

/// What the editor shows beside the text (SNG-05): the slides of a song that is not in the library, or not as typed.
#[test]
fn sng_06_a_song_being_typed_is_broken_without_changing_the_show() {
    let show = show_with(&[room(json!({}))], look(), three_parts());
    let before = show.clone();
    let typed = song(
        json!([{"label": "V1", "text": verse(0..8)}, {"label": "C", "text": "sing"}]),
        "V1 C",
    );
    let parts: Vec<Vec<String>> = show
        .broken(&typed, &mut fits)
        .into_iter()
        .map(|p| p.into_iter().map(|s| s.text).collect())
        .collect();
    assert_eq!(
        parts,
        [vec![verse(0..4), verse(4..8)], vec!["sing".to_string()]]
    );
    assert_eq!(show, before);
}

#[test]
fn eng_02_a_new_break_changes_no_screen() {
    let long = song(
        json!([{"label": "V1", "text": verse(0..5)}, {"label": "C", "text": "sing"}]),
        "V1 C",
    );
    let mut show = show_with(&[room(json!({}))], look(), long);
    let mut now = 0;
    run(&mut show, &mut now, Command::Go);
    assert_eq!(run(&mut show, &mut now, Command::Go), verse(0..5));
    let air = show.air().clone();
    let mut low = room(json!({}));
    low["boxes"][0]["h"] = json!(200);
    show.save_layout(from_value(low).unwrap()).unwrap();
    show.break_songs(&mut fits);
    assert_eq!(show.air(), &air);
    assert_eq!(slides(&show).len(), 4, "3 + 1 is 2 + 2 + 1, and the chorus");
    // LIV-09: no words were edited, so there is nothing to update; the new breaks come with Go, as the layout does.
    assert!(!show.changed());
    show.apply(now, Command::UpdateLive).unwrap();
    assert_eq!(show.air(), &air);
}

/// While a song is off the list the stage's next box has the slide Go returns to, also after a new break: counted in the
/// breaks that are on, not in the new ones that wait for Go (found in the review of #90).
#[test]
fn liv_09_a_new_break_under_a_song_off_the_list_is_nothing_to_update() {
    for (from, to, index) in [(4, 2, 0), (2, 4, 0), (2, 4, 1), (4, 2, 1)] {
        let parts = json!([{"label": "V1", "text": verse(0..4)}, {"label": "C", "text": "sing"}, {"label": "V2", "text": verse(4..8)}]);
        let mut show = show_with(&[high(from)], look(), song(parts, "V1 C V2 C"));
        let mut other = song(json!([{"label": "V1", "text": "the old word"}]), "V1");
        other.id = "x".into();
        show.apply(0, Command::SetSong(other.clone())).unwrap();
        let mut now = 0;
        let item = "a".into();
        run(&mut show, &mut now, Command::ToSlide { item, index });
        let next = slides(&show)[index + 1].clone();
        run(&mut show, &mut now, Command::ShowSong("x".into()));
        let (air, after) = (show.air().clone(), show.live().after.clone());
        make_high(&mut show, to);
        assert!(!show.changed(), "{from} to {to}, slide {index}");
        show.apply(now, Command::UpdateLive).unwrap();
        assert_eq!(show.air(), &air);
        // With an edit too: the new word, and still the same next slide.
        other.parts[0].text = "the new word".into();
        show.apply(now, Command::SetSong(other)).unwrap();
        show.break_songs(&mut fits);
        assert!(show.changed());
        show.apply(now, Command::UpdateLive).unwrap();
        assert_eq!(live(&show), "the new word");
        assert_eq!(show.live().after, after, "{next}");
    }
}

/// LAY-05: another look shows the live slide at once; its own breaks come with the next slides.
#[test]
fn lay_05_another_look_keeps_the_live_slide_as_it_is() {
    let mut low = room(json!({}));
    low["id"] = json!("low");
    low["boxes"][0]["h"] = json!(200);
    let long = song(
        json!([{"label": "V1", "text": verse(0..4)}, {"label": "C", "text": verse(4..8)}]),
        "V1 C",
    );
    let mut show = show_with(&[room(json!({})), low], look(), long);
    let other =
        json!({"id": "other", "name": "Other", "leading": "room", "screens": {"room": "low"}});
    show.apply(0, Command::SetLook(from_value(other).unwrap()))
        .unwrap();
    let mut now = 0;
    run(&mut show, &mut now, Command::Go);
    run(&mut show, &mut now, Command::Go);
    assert_eq!(
        run(&mut show, &mut now, Command::ChooseLook("other".into())),
        verse(0..4)
    );
    show.break_songs(&mut fits);
    assert_eq!(live(&show), verse(0..4));
    assert_eq!(slides(&show).len(), 4);
}

/// The breaks are measured, not made: they are never part of what the library stores.
#[test]
fn sng_06_a_library_from_a_file_brings_no_breaks() {
    let mut library = show_with(&[room(json!({}))], look(), three_parts())
        .library()
        .clone();
    assert!(!library.breaks.is_empty());
    for parts in library.breaks.values_mut() {
        parts.clear();
    }
    let show = Show::new(library, Service::default()).unwrap();
    assert!(show.library().breaks.is_empty());
}

#[test]
fn eng_08_a_place_on_a_later_slide_of_a_part_is_saved_with_its_breaks() {
    let mut show = show_with(&[room(json!({}))], look(), three_parts());
    let mut now = 0;
    run(
        &mut show,
        &mut now,
        Command::ToSlide {
            item: "a".into(),
            index: 3,
        },
    );
    let saved = serde_json::to_string(show.air()).unwrap();
    let air = serde_json::from_str(&saved).unwrap();
    assert_eq!(&air, show.air());
    let mut again = Show::restore(show.library().clone(), show.service().clone(), air).unwrap();
    again.break_songs(&mut fits);
    again.keep();
    assert_eq!(live(&again), "c two");
    assert_eq!(run(&mut again, &mut now, Command::Go), "c three");
    let place: LiveSlide = from_value(json!({"item": "a", "index": 3})).unwrap();
    assert_eq!(
        place.piece, 0,
        "a place saved before there were slides of a part"
    );
}

// LIV-09: an edit or a new break of what is live waits, and the place is found again in the new slides.

/// The verse and a chorus in a layout this many lines high, `index` live.
fn on_air(lines: u32, verse: &str, index: usize) -> (Show, u64) {
    let parts = json!([{"label": "V1", "text": verse}, {"label": "C", "text": "sing"}]);
    let mut show = show_with(&[high(lines)], look(), song(parts, "V1 C"));
    let mut now = 0;
    run(
        &mut show,
        &mut now,
        Command::ToSlide {
            item: "a".into(),
            index,
        },
    );
    (show, now)
}

fn high(lines: u32) -> Value {
    let mut layout = room(json!({}));
    layout["boxes"][0]["h"] = json!(lines * 96);
    layout
}

fn type_verse(show: &mut Show, text: &str) {
    let mut song = show.library().songs["a"].clone();
    song.parts[0].text = text.into();
    show.apply(0, Command::SetSong(song)).unwrap();
    show.break_songs(&mut fits);
}

fn make_high(show: &mut Show, lines: u32) {
    show.save_layout(from_value(high(lines)).unwrap()).unwrap();
    show.break_songs(&mut fits);
}

fn place(show: &Show) -> (usize, bool) {
    let place = show.place().unwrap();
    assert_eq!(place.slide.item, "a");
    (place.slide.index, place.gone)
}

/// The screen keeps `on`, Back would bring `back` and Go brings `go`.
fn waits(show: &Show, now: u64, on: &str, back: &str, go: &str) {
    assert_eq!(live(show), on, "the screen keeps its slide");
    let (mut a, mut b, mut now) = (show.clone(), show.clone(), now);
    assert_eq!(run(&mut a, &mut now, Command::Back), back);
    assert_eq!(run(&mut b, &mut now, Command::Go), go);
}

#[test]
fn liv_09_a_corrected_word_keeps_the_place_and_go_takes_the_new_text() {
    let (mut show, now) = on_air(4, &verse(0..8), 0);
    type_verse(
        &mut show,
        &verse(0..8)
            .replace("morning", "evening")
            .replace("remembers", "forgets"),
    );
    assert_eq!(place(&show), (0, false));
    waits(&show, now, &verse(0..4), "hello", &verse(4..8));
    // Also when the last line of the live slide is the one that changed, and when only its chords did.
    type_verse(&mut show, &verse(0..8).replace("cold", "[G]colder"));
    assert_eq!(place(&show), (0, false));
}

#[test]
fn liv_09_a_line_added_to_the_live_slide_is_no_other_slide() {
    let (mut show, now) = on_air(5, &verse(0..8), 0);
    let more = format!("{}\nand sing\n{}", verse(0..4), verse(4..8));
    type_verse(&mut show, &more);
    assert_eq!(place(&show), (0, false));
    waits(&show, now, &verse(0..4), "hello", &verse(4..8));
}

#[test]
fn liv_09_a_slide_that_breaks_is_sung_to_its_end() {
    // All four lines are on: Go brings what is after them, not two of them again.
    let (mut show, now) = on_air(5, &verse(0..4), 0);
    type_verse(&mut show, &format!("{}\n\n{}", verse(0..2), verse(2..4)));
    assert_eq!(place(&show), (1, false));
    waits(&show, now, &verse(0..4), &verse(0..2), "sing");
    // The same by a lower layout.
    let (mut show, now) = on_air(5, &verse(0..4), 0);
    make_high(&mut show, 2);
    assert_eq!(place(&show), (1, false));
    waits(&show, now, &verse(0..4), &verse(0..2), "sing");
}

#[test]
fn liv_09_slides_that_join_leave_no_line_unsung() {
    // The first half is on and the halves become one: that slide is gone, and Go brings the one with the rest.
    let (mut show, now) = on_air(4, &verse(0..8), 0);
    make_high(&mut show, 8);
    assert_eq!(place(&show), (0, true));
    waits(&show, now, &verse(0..4), "hello", &verse(0..8));
    // The second half is on: all of it was sung.
    let (mut show, now) = on_air(4, &verse(0..8), 1);
    make_high(&mut show, 8);
    assert_eq!(place(&show), (0, false));
    waits(&show, now, &verse(4..8), "hello", "sing");
}

#[test]
fn liv_09_a_live_slide_that_is_edited_away_is_said_and_go_goes_on_there() {
    let (mut show, now) = on_air(5, "one\n\ntwo", 1);
    type_verse(&mut show, "one");
    assert_eq!(place(&show), (1, true));
    waits(&show, now, "two", "one", "sing");
    // The next live command is in the new slides again.
    let mut now = now;
    run(&mut show, &mut now, Command::Go);
    assert_eq!(place(&show), (1, false));
}

#[test]
fn liv_09_the_same_words_twice_in_a_part_keep_their_own_place() {
    let twice = "sing\nhallelujah\n\nsing\nhallelujah\n\nsing\nhallelujah";
    for index in 0..3 {
        let (mut show, _) = on_air(5, twice, index);
        type_verse(&mut show, &twice.replace("sing", "shout"));
        assert_eq!(place(&show), (index, false));
    }
}

/// FIX-69: a line that was broken between its words has no line of its own in the slide that holds it whole.
#[test]
fn liv_09_a_line_broken_between_its_words_that_joins_leaves_no_word_unsung() {
    let small = |lines: u32| {
        let mut layout = high(lines);
        layout["boxes"][0]["style"]["smallest"] = json!(80);
        layout
    };
    let line = LINES.join(" ");
    let parts = json!([{"label": "V1", "text": line}, {"label": "C", "text": "sing"}]);
    let at = |lines: u32, index: usize| {
        let mut show = show_with(&[small(lines)], look(), song(parts.clone(), "V1 C"));
        let mut now = 0;
        run(
            &mut show,
            &mut now,
            Command::ToSlide {
                item: "a".into(),
                index,
            },
        );
        (show, now)
    };
    let other = |show: &mut Show, lines: u32| {
        show.save_layout(from_value(small(lines)).unwrap()).unwrap();
        show.break_songs(&mut fits);
    };
    let halves = slides(&at(5, 0).0);
    assert_eq!(halves.len(), 3, "{halves:?}");
    // The first half is on and the line becomes whole: gone, and Go brings the words not sung yet.
    let (mut show, now) = at(5, 0);
    other(&mut show, 9);
    assert_eq!(slides(&show), [line.clone(), "sing".into()]);
    assert_eq!(place(&show), (0, true));
    waits(&show, now, &halves[0], "hello", &line);
    // The second half is on: every word was sung.
    let (mut show, now) = at(5, 1);
    other(&mut show, 9);
    assert_eq!(place(&show), (0, false));
    waits(&show, now, &halves[1], "hello", "sing");
    // The other way round: the whole line is on and it breaks.
    let (mut show, now) = at(9, 0);
    other(&mut show, 5);
    assert_eq!(place(&show), (1, false));
    waits(&show, now, &line, &halves[0], "sing");
    // Broken anew in other places: never past a word that was not sung.
    for from in 1..10 {
        for to in 1..10 {
            for index in 0..slides(&at(from, 0).0).len() - 1 {
                let (mut show, mut now) = at(from, index);
                let sung = slides(&show)[..=index].join(" ").split(' ').count();
                other(&mut show, to);
                let new = slides(&show);
                run(&mut show, &mut now, Command::Go);
                let next = show.live().slide.as_ref().unwrap().index;
                let before = new[..next.min(new.len() - 1)].join(" ");
                let before = before.split(' ').filter(|w| !w.is_empty()).count();
                assert!(
                    before <= sung,
                    "{from} to {to} at {index}: {sung} sung, Go after {before}"
                );
                assert!(new[..=next].join(" ").split(' ').count() > sung);
            }
        }
    }
}

/// FIX-69: the live slide's last line is typed anew and another slide ends as it did.
#[test]
fn liv_09_an_edited_last_line_does_not_jump_to_a_slide_that_ends_the_same() {
    let text = "one\nhallelujah\n\ntwo\nhallelujah\n\nthree\nhallelujah";
    for index in 0..3 {
        let (mut show, now) = on_air(5, text, index);
        let on = live(&show);
        let mut slides: Vec<&str> = text.split("\n\n").collect();
        let edited = on.replace("hallelujah", "glory");
        slides[index] = &edited;
        type_verse(&mut show, &slides.join("\n\n"));
        assert_eq!(place(&show), (index, false), "{index}");
        let back = if index == 0 {
            "hello"
        } else {
            slides[index - 1]
        };
        let go = slides.get(index + 1).copied().unwrap_or("sing");
        waits(&show, now, &on, back, go);
    }
    // Also when that line is the whole slide, and the next slide is what it was.
    let (mut show, now) = on_air(5, "one\n\nhallelujah\n\nhallelujah\n\ntwo", 1);
    type_verse(&mut show, "one\n\nglory\n\nhallelujah\n\ntwo");
    assert_eq!(place(&show), (1, false));
    waits(&show, now, "hallelujah", "one", "hallelujah");
}

/// FIX-69: what was on went out of the song or was typed anew, and what follows is not passed by.
#[test]
fn liv_09_go_passes_no_words_by_when_the_live_slide_is_taken_out_or_typed_anew() {
    for (before, index, after, at, go) in [
        // Taken out from between the others.
        ("one\n\ntwo\n\nthree", 1, "one\n\nthree", (1, true), "three"),
        ("one\n\ntwo\n\nthree", 0, "two\n\nthree", (0, true), "two"),
        // Typed anew, and joined with what was not sung.
        (
            "one\n\ntwo\n\nthree",
            1,
            "one\n\nzwei\nthree",
            (1, true),
            "zwei\nthree",
        ),
        (
            "one\n\ntwo\n\nthree",
            1,
            "one\nzwei\n\nthree",
            (0, false),
            "three",
        ),
        // One of two that are the same is left: it was sung.
        (
            "one\n\nsing on\n\nsing on\n\ntwo",
            1,
            "one\n\nsing on\n\ntwo",
            (1, false),
            "two",
        ),
        // Its first words are those of the next slide, which was not sung.
        (
            "one\n\nwe dance\n\nwe\n\ntwo",
            1,
            "one\n\nwe\n\ntwo",
            (1, true),
            "we",
        ),
        // Without words, and then with.
        (
            "[G] [C]\n\none\n\ntwo",
            0,
            "oh\n\none\n\ntwo",
            (0, false),
            "one",
        ),
    ] {
        let (mut show, _) = on_air(5, before, index);
        type_verse(&mut show, after);
        assert_eq!(place(&show), at, "{before:?} to {after:?}");
        assert_eq!(
            run(&mut show, &mut 9000, Command::Go),
            go,
            "{before:?} to {after:?}"
        );
    }
}

/// A part that gets another label and keeps its words is the same part, also when the labels after it move up.
#[test]
fn liv_09_a_part_with_another_label_keeps_its_place() {
    let verse = "a one\n\na two\n\na three\n\na four";
    let parts = |labels: [&str; 3]| json!([{"label": labels[0], "text": "x"}, {"label": labels[1], "text": verse}, {"label": labels[2], "text": "b one\n\nb two"}]);
    let old = ["V1", "V2", "V3"];
    for new in [["V1", "B", "V3"], ["V1", "V3", "V4"], ["V1", "V3", "V2"]] {
        for (index, go) in [(1, "a two"), (3, "a four"), (4, "b one"), (5, "b two")] {
            let mut show = show_with(&[high(5)], look(), song(parts(old), &old.join(" ")));
            let to = Command::ToSlide {
                item: "a".into(),
                index,
            };
            run(&mut show, &mut 0, to);
            show.apply(0, Command::SetSong(song(parts(new), &new.join(" "))))
                .unwrap();
            show.break_songs(&mut fits);
            assert_eq!(place(&show), (index, false), "{new:?}");
            assert_eq!(
                run(&mut show.clone(), &mut 9000, Command::Go),
                go,
                "{new:?}"
            );
            let key = part(new[if index < 5 { 1 } else { 2 }]);
            run(&mut show, &mut 9000, key);
            let at = show.live().slide.as_ref().unwrap().index;
            assert_eq!(at, if index < 5 { 1 } else { 5 }, "its new key, {new:?}");
        }
    }
}

/// The same for a part from aside: Go still goes over its slides, under its new label.
#[test]
fn liv_09_a_part_from_aside_with_another_label_keeps_its_place() {
    let mut show = show_with(&[room(json!({}))], look(), three_parts());
    let mut now = 0;
    let to = Command::ToSlide {
        item: "a".into(),
        index: 3,
    };
    run(&mut show, &mut now, to);
    assert_eq!(run(&mut show, &mut now, part("B")), "b one");
    let mut song = three_parts();
    song.parts[2].label = serde_json::from_value(json!("B2")).unwrap();
    show.apply(0, Command::SetSong(song)).unwrap();
    show.break_songs(&mut fits);
    let at = show.place().unwrap();
    assert_eq!((at.slide.index, at.slide.piece, at.gone), (3, 0, false));
    assert_eq!(at.slide.aside.unwrap().to_string(), "B2");
    assert_eq!(run(&mut show, &mut now, Command::Go), "b two");
    assert_eq!(run(&mut show, &mut now, Command::Go), "c three");
}

/// Another part in the place of the live one is not the live one, however many words they share: Go brings its first slide.
#[test]
fn liv_09_another_part_in_its_place_is_not_the_live_part() {
    let mut show = show_with(&[room(json!({}))], look(), three_parts());
    let mut now = 0;
    let to = Command::ToSlide {
        item: "a".into(),
        index: 3,
    };
    run(&mut show, &mut now, to);
    let mut song = three_parts();
    song.arrangements
        .insert("Standard".into(), "V1 B V1 C".into());
    show.apply(0, Command::SetSong(song)).unwrap();
    show.break_songs(&mut fits);
    assert_eq!(place(&show), (2, true));
    assert_eq!(run(&mut show, &mut now, Command::Go), "b one");
}

/// FIX-69: the live chorus goes out of the arrangement and a later one stays: the verse before it is still to come.
#[test]
fn liv_09_a_live_part_that_goes_out_of_the_arrangement_is_not_the_next_time_it_is_sung() {
    let mut show = show_with(&[room(json!({}))], look(), three_parts());
    let mut now = 0;
    let to = Command::ToSlide {
        item: "a".into(),
        index: 4,
    };
    run(&mut show, &mut now, to);
    let mut song = three_parts();
    song.arrangements
        .insert("Standard".into(), "V1 V1 C".into());
    show.apply(0, Command::SetSong(song)).unwrap();
    show.break_songs(&mut fits);
    assert_eq!(place(&show), (2, true));
    assert_eq!(run(&mut show, &mut now, Command::Go), "v one");
}

#[test]
fn liv_09_a_part_from_aside_keeps_its_place_and_says_when_it_is_gone() {
    let mut show = show_with(&[room(json!({}))], look(), three_parts());
    let mut now = 0;
    run(
        &mut show,
        &mut now,
        Command::ToSlide {
            item: "a".into(),
            index: 3,
        },
    );
    run(&mut show, &mut now, part("B"));
    run(&mut show, &mut now, Command::Go);
    let at = show.place().unwrap();
    assert_eq!((at.slide.index, at.slide.piece, at.gone), (3, 1, false));
    assert_eq!(at.slide.aside.unwrap().to_string(), "B");
    // The verse in one slide: the place moves along with the chorus.
    let mut song = three_parts();
    song.parts[0].text = "v one".into();
    show.apply(0, Command::SetSong(song.clone())).unwrap();
    show.break_songs(&mut fits);
    let at = show.place().unwrap();
    assert_eq!((at.slide.index, at.slide.piece, at.gone), (2, 1, false));
    song.parts[2].text = "b one".into();
    show.apply(0, Command::SetSong(song)).unwrap();
    show.break_songs(&mut fits);
    assert!(show.place().unwrap().gone);
    assert_eq!(live(&show), "b two");
    assert_eq!(run(&mut show, &mut now, Command::Go), "c three");
}

/// A part beside the arrangement that is broken anew while it is on: found by its last sung line, as one in it.
#[test]
fn liv_09_a_new_break_of_a_part_from_aside_skips_no_line_and_back_brings_a_slide_that_is_there() {
    let aside = |high: u32, piece: usize| {
        let parts = json!([{"label": "C", "text": "sing"}, {"label": "B", "text": verse(0..8)}]);
        let mut show = show_with(&[room(json!({}))], look(), song(parts, "C"));
        make_high(&mut show, high);
        let mut now = 0;
        run(
            &mut show,
            &mut now,
            Command::ToSlide {
                item: "a".into(),
                index: 0,
            },
        );
        run(&mut show, &mut now, part("B"));
        for _ in 0..piece {
            run(&mut show, &mut now, Command::Go);
        }
        (show, now)
    };
    let piece = |show: &Show| {
        let place = show.place().unwrap();
        (place.slide.piece, place.gone)
    };
    // The last of four is on and the part has two: Back brings the first of them, which every screen can draw.
    let (mut show, mut now) = aside(2, 3);
    make_high(&mut show, 4);
    assert_eq!(piece(&show), (1, false));
    waits(&show, now, &verse(6..8), &verse(0..4), "bye");
    run(&mut show, &mut now, Command::Back);
    assert!(show.scene("room").is_ok());
    // The first of four is on and half of what is one slide now: gone, and Go brings all of it.
    let (mut show, now) = aside(2, 0);
    make_high(&mut show, 4);
    assert_eq!(piece(&show), (0, true));
    waits(&show, now, &verse(0..2), "sing", &verse(0..4));
    // The first of two is on and becomes two: Go brings what is after them, not one of them again.
    let (mut show, now) = aside(4, 0);
    make_high(&mut show, 2);
    assert_eq!(piece(&show), (1, false));
    waits(&show, now, &verse(0..4), &verse(0..2), &verse(4..6));
}

#[test]
fn liv_09_without_a_live_slide_there_is_no_place() {
    let show = show_with(&[room(json!({}))], look(), three_parts());
    assert_eq!(show.place(), None);
}

/// ENG-08: a service saved by a build that made one slide of a part, blank lines and all.
#[test]
fn eng_08_a_place_saved_before_a_part_had_more_slides_opens_where_it_was() {
    let text = format!("{}\n/\n{}\n\n{}", verse(0..2), verse(2..4), verse(4..8));
    let parts = json!([{"label": "V1", "text": text}, {"label": "C", "text": "sing"}]);
    let new = show_with(&[room(json!({}))], look(), song(parts, "V1 C V1 C"));
    let mut library = new.library().clone();
    library.breaks.clear();
    for (index, go, back) in [
        (0, "sing".to_string(), verse(0..4)),
        (1, verse(0..4), verse(4..8)),
        (3, "bye".to_string(), verse(4..8)),
    ] {
        let mut old = Show::new(library.clone(), new.service().clone()).unwrap();
        old.apply(
            0,
            Command::ToSlide {
                item: "a".into(),
                index,
            },
        )
        .unwrap();
        let air = serde_json::from_str(&serde_json::to_string(old.air()).unwrap()).unwrap();
        let mut show = Show::restore(library.clone(), new.service().clone(), air).unwrap();
        show.break_songs(&mut fits);
        assert!(show.live().after_start());
        assert!(!show.place().unwrap().gone, "place {index}");
        let mut now = 0;
        assert_eq!(
            run(&mut show.clone(), &mut now, Command::Go),
            go,
            "Go from {index}"
        );
        assert_eq!(
            run(&mut show, &mut now, Command::Back),
            back,
            "Back from {index}"
        );
    }
}
