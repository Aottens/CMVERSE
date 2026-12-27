//! OUT-02: what the program knows of the displays, without needing one.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

use cmverse_draw::Painter;
use cmverse_output::display::{
    choose, follow, identities_now, keep_names, known_again, lines, monitors, number_scene,
    own_space_line, Display, Identity,
};

fn id(system: &str, serial: u32) -> Identity {
    Identity {
        vendor: 0x10ac,
        model: 0xa0f1,
        serial,
        system: system.into(),
    }
}

fn display(name: &str, id: Identity) -> Display {
    Display {
        id,
        name: name.into(),
        width: 1920,
        height: 1080,
        rate: 60.0,
        main: false,
        mirrors: None,
        handle: 0,
    }
}

#[test]
fn out_02_a_display_is_known_again_by_what_it_is_not_by_its_order_or_cable() {
    let (left, right) = (id("AAAA", 11), id("BBBB", 22));
    let saved = [left.clone(), right.clone()];
    // Plugged in the other way round: another order.
    let swapped = [display("R", right), display("L", left)];
    assert_eq!(known_again(&saved, &swapped), [Some(1), Some(0)]);
    // Another cable: the system calls them something else, their numbers stay.
    let recabled = [display("R", id("CCCC", 22)), display("L", id("DDDD", 11))];
    assert_eq!(known_again(&saved, &recabled), [Some(1), Some(0)]);
    // One of them is gone; the other does not take its place.
    let one = [display("R", id("BBBB", 22))];
    assert_eq!(known_again(&saved, &one), [None, Some(0)]);
}

#[test]
fn out_02_two_of_a_kind_without_a_number_are_not_mixed_up() {
    let saved = [id("AAAA", 0), id("BBBB", 0)];
    // The system still knows them apart.
    let same = [display("B", id("BBBB", 0)), display("A", id("AAAA", 0))];
    assert_eq!(known_again(&saved, &same), [Some(1), Some(0)]);
    // A is gone and B is still B: A's picture may not jump to B.
    assert_eq!(known_again(&saved, &same[..1]), [None, Some(0)]);
    // One of them on another cable: it is the only one left over.
    let one_moved = [display("B", id("BBBB", 0)), display("A", id("CCCC", 0))];
    assert_eq!(known_again(&saved, &one_moved), [Some(1), Some(0)]);
    // Both on other cables: nobody can tell, so nobody guesses.
    let both = [display("?", id("CCCC", 0)), display("?", id("DDDD", 0))];
    assert_eq!(known_again(&saved, &both), [None, None]);
    // The same port, but another display hangs on it now.
    let other = [display("X", id("AAAA", 7))];
    assert_eq!(known_again(&[id("AAAA", 5)], &other), [None]);
}

#[test]
fn out_02_an_identity_can_be_written_down_and_read_back() {
    let one = id("37D8832A-2D66-02CA-B9F7-8F30A301B230", 0x4c56_3432);
    let text = one.to_string();
    assert_eq!(
        text,
        "10ac-a0f1-4c563432-37D8832A-2D66-02CA-B9F7-8F30A301B230"
    );
    assert_eq!(text.parse::<Identity>(), Ok(one));
    for wrong in ["", "2", "10ac-a0f1", "x-y-z-AAAA"] {
        assert!(wrong.parse::<Identity>().is_err(), "{wrong:?}");
    }
}

#[test]
fn out_02_every_display_is_listed_with_its_name_size_and_rate_and_a_mirror_as_a_problem() {
    let mut main = display("Desk", id("AAAA", 1));
    main.main = true;
    let mut hall = display("Hall", id("BBBB", 2));
    hall.rate = 59.94;
    let text = lines(&[main.clone(), hall.clone()]).join("\n");
    assert!(text.contains("1  Desk  1920 × 1080  60 Hz"), "{text}");
    assert!(text.contains("2  Hall  1920 × 1080  59.94 Hz"), "{text}");
    assert!(text.contains(&hall.id.to_string()), "{text}");
    assert!(!text.contains("same picture"), "{text}");
    hall.mirrors = Some("Desk".into());
    let text = lines(&[main, hall]).join("\n");
    assert!(
        text.contains("“Hall” shows the same picture as “Desk”"),
        "{text}"
    );
}

#[test]
fn out_02_the_number_on_a_display_is_drawn_large() {
    // From the display as the answer tells it (OUT-02), so that *Identify* in `live` draws the same.
    let hall = monitors(&[display("Hall", id("A", 1))]);
    let drawing = Painter::new().draw(&number_scene(2, &hall[0]), 960, 540);
    assert_eq!(drawing.problems, []);
    let white = |row: &[u8]| row.chunks(4).any(|p| p[0] > 200);
    let rows = drawing.pixels.chunks(960 * 4).filter(|r| white(r)).count();
    assert!(rows > 540 / 3, "letters on {rows} of 540 rows");
}

#[test]
fn out_02_the_picture_goes_to_the_display_that_is_not_the_operators() {
    let mut desk = display("Desk", id("AAAA", 1));
    desk.main = true;
    let hall = display("Hall", id("BBBB", 2));
    let stage = display("Stage", id("CCCC", 3));
    assert_eq!(choose(&[desk.clone(), hall.clone()], None), Ok(1));
    // By its number or by its identity; the operator's own only when asked for.
    let three = [desk.clone(), hall.clone(), stage.clone()];
    assert_eq!(choose(&three, Some("3")), Ok(2));
    assert_eq!(choose(&three, Some("1")), Ok(0));
    assert_eq!(choose(&three, Some("10ac-a0f1-00000002-ZZZZ")), Ok(1));
    // Never a guess: what is wrong is said.
    assert!(choose(&three, None).unwrap_err().contains("which"));
    assert!(choose(&[desk.clone()], None)
        .unwrap_err()
        .contains("second display"));
    assert!(choose(&[], None).is_err());
    for wrong in ["0", "4", "Hall", "10ac-a0f1-00000009-BBBB"] {
        assert!(choose(&three, Some(wrong)).is_err(), "{wrong}");
    }
    let mut mirror = hall;
    mirror.mirrors = Some("Desk".into());
    for wanted in [None, Some("2")] {
        let said = choose(&[desk.clone(), mirror.clone()], wanted).unwrap_err();
        assert!(said.contains("same picture as “Desk”"), "{said}");
    }
}

#[test]
fn out_03_a_display_that_cannot_be_read_for_a_moment_does_not_hold_up_the_others() {
    let mut desk = display("Desk", id("AAAA", 1));
    desk.main = true;
    let hall = display("Hall", id("BBBB", 2));
    let saved = [desk.id.clone(), hall.id.clone()];
    assert_eq!(
        follow(&saved, &[desk.clone(), hall.clone()]),
        (vec![Some(0), Some(1)], false)
    );
    // The hall is pulled out while the system cannot say yet how large or how fast the desk is. The hall's window has
    // to go now: its picture may not land on the desk. And the system is asked again.
    for (width, rate) in [(0, 60.0), (1920, 0.0)] {
        let unread = Display {
            width,
            rate,
            ..desk.clone()
        };
        assert_eq!(follow(&saved, &[unread]), (vec![Some(0), None], true));
    }
    // The hall itself cannot be read: it is still there, so its picture stays, and the system is asked again.
    let unread = Display {
        height: 0,
        ..hall.clone()
    };
    assert_eq!(
        follow(&saved, &[desk.clone(), unread]),
        (vec![Some(0), Some(1)], true)
    );
    // A mirror shows somebody else's picture, so it is no place for an output.
    let mirror = Display {
        mirrors: Some("Desk".into()),
        ..hall
    };
    assert_eq!(
        follow(&saved, &[desk, mirror]),
        (vec![Some(0), None], false)
    );
}

/// FIX-13: a run says in which of the two settings of the Mac it was made, or that nobody knows.
#[test]
fn out_03_a_setting_that_could_not_be_read_is_not_said_to_be_off() {
    for (own, word) in [
        (Some(true), "on"),
        (Some(false), "off"),
        (None, "could not be read"),
    ] {
        let line = format!("Each display has its own space: {word}");
        assert_eq!(own_space_line(own), line);
    }
}

/// FIX-16: the system has no name for a display while it mirrors another, so it keeps the one it had.
#[test]
fn out_02_a_mirror_keeps_the_name_it_had_before() {
    let (desk, hall) = (id("AAAA", 1), id("BBBB", 2));
    let saved = [desk.clone(), hall.clone()];
    let mut names = ["Desk".to_string(), "Display 2".to_string()];
    let mut now = [display("Desk", desk.clone()), display("Hall", hall.clone())];
    keep_names(&saved, &mut names, &mut now);
    assert_eq!(names, ["Desk", "Hall"], "learned while it has one");
    let mirror = |name: &str, id: Identity| Display {
        mirrors: Some("Desk".into()),
        ..display(name, id)
    };
    let mut now = [
        display("Desk", desk),
        mirror("Display 2", hall),
        mirror("Display 3", id("CCCC", 3)),
    ];
    keep_names(&saved, &mut names, &mut now);
    let shown: Vec<&str> = now.iter().map(|d| d.name.as_str()).collect();
    // One that was never seen by itself has nothing better.
    assert_eq!(shown, ["Desk", "Hall", "Display 3"]);
    assert_eq!(names, ["Desk", "Hall"]);
}

/// FIX-18, FIX-84: a display that comes back on another cable is called something else by the system. Its output is
/// looked up by what it is called now, or its test picture gets no size and rate.
#[test]
fn out_08_the_display_of_an_output_is_found_under_the_name_the_system_has_for_it_now() {
    let saved = [id("AAAA", 1), id("BBBB", 2)];
    let same = saved.clone().map(|i| display("D", i));
    assert_eq!(identities_now(&saved, &same), saved);
    let recabled = [same[0].clone(), display("Hall", id("CCCC", 2))];
    let now = identities_now(&saved, &recabled);
    assert_eq!(now, [id("AAAA", 1), id("CCCC", 2)]);
    // Gone: what it was.
    assert_eq!(identities_now(&saved, &same[..1]), saved);
}

/// FIX-84: two of a kind, on two outputs. Neither is taken for the other in what is said of their outputs.
#[test]
fn out_09_an_output_is_never_said_to_be_on_the_twin_of_its_display() {
    let saved = [id("DESK", 9), id("AAAA", 0), id("BBBB", 0)];
    let desk = || display("Desk", saved[0].clone());
    let twin = |system: &str| display("Twin", id(system, 0));
    // The cable of one is out, whichever: its output is on what it was, not on the other.
    assert_eq!(identities_now(&saved, &[desk(), twin("BBBB")]), saved);
    assert_eq!(identities_now(&saved, &[desk(), twin("AAAA")]), saved);
    // The other mirrors the desk: that says nothing of this one, and the mirror is still itself.
    let mirror = Display {
        mirrors: Some("Desk".into()),
        ..twin("BBBB")
    };
    assert_eq!(identities_now(&saved, &[desk(), mirror]), saved);
    // It comes back under another id: it is the only one left over, so that is where its output is.
    let back = identities_now(&saved, &[desk(), twin("BBBB"), twin("CCCC")]);
    assert_eq!(back, [id("DESK", 9), id("CCCC", 0), id("BBBB", 0)]);
    let back = identities_now(&saved, &[desk(), twin("CCCC"), twin("AAAA")]);
    assert_eq!(back, [id("DESK", 9), id("AAAA", 0), id("CCCC", 0)]);
    // Both under other ids: nobody can tell, so nobody guesses.
    let both = identities_now(&saved, &[desk(), twin("CCCC"), twin("DDDD")]);
    assert_eq!(both, saved);
}
