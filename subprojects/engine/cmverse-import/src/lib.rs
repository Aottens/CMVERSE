//! Songs of other programs (SNG-16, SNG-17, SNG-18): bytes in, the core's songs and what was not understood out, and what
//! they are against the songs that are there. Pure: no files, no clock.

mod chordpro;
mod compare;
mod draft;
mod encoding;
mod openlyrics;
mod opensong;
mod text;
mod xml;

pub use compare::{Differs, Is, Known, Verdict};
pub use draft::ending;

use cmverse_core::Song;

/// What a file turned out to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Text,
    ChordPro,
    OpenLyrics,
    OpenSong,
}

/// A song that was read. Its id is empty: the engine gives one when it is saved.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub song: Song,
    pub format: Format,
    /// What its row says beside it, in plain words: what was not taken as words (SNG-17).
    pub says: Vec<String>,
    /// The same, of what the user has to look at: a guess, a part that was renamed, words that are not there.
    pub look: Vec<String>,
}

/// SNG-18.
const FILE_LIMIT: usize = 5 * 1024 * 1024;
const PASTE_LIMIT: usize = 500 * 1024;

const PROPRESENTER: &str = "ProPresenter files cannot be read yet.";

/// The songs in a file, or why it is not read, in plain words. `name` is the file's name, empty for pasted text; it is only
/// used for a title that is missing.
pub fn read(name: &str, bytes: &[u8]) -> Result<Vec<Found>, String> {
    if name.is_empty() && bytes.len() > PASTE_LIMIT {
        return Err("The pasted text is over 500 kB: paste fewer songs at once.".into());
    }
    if bytes.len() > FILE_LIMIT {
        return Err("The file is over 5 MB, which is too large for a song.".into());
    }
    let lower = name.to_lowercase();
    let pro = lower.ends_with(".pro") || lower.ends_with(".probundle");
    if bytes.starts_with(b"PK\x03\x04") {
        return Err(if pro {
            PROPRESENTER.into()
        } else {
            "This is a packed (zip) file: unpack it and import the songs in it.".into()
        });
    }
    let (text, guessed) = encoding::decode(bytes)?;
    // Control characters that no text holds.
    if text.contains(|c| matches!(c, '\0'..='\u{8}' | '\u{e}'..='\u{19}' | '\u{1b}'..='\u{1f}')) {
        return Err(if pro {
            PROPRESENTER.into()
        } else {
            "This is not a text file, so no song can be read from it.".into()
        });
    }
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    if text.trim().is_empty() {
        return Err("The file is empty: there are no words in it.".into());
    }
    let mut found = match xml::read(name, &text)? {
        Some(found) => vec![found],
        None if chordpro::is_chordpro(&text) => chordpro::read(name, &text)?,
        None => vec![text::read(name, &text)?],
    };
    // ChordPro uses the ending too; words that are only text in such a file are ProPresenter's.
    if pro && found.iter().all(|f| f.format == Format::Text) {
        return Err(PROPRESENTER.into());
    }
    if guessed {
        for f in &mut found {
            f.look
                .push("Not all letters could be read for sure: look at the accents.".into());
        }
    }
    Ok(found)
}
