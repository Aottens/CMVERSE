//! The two XML formats. No other file is followed and no names of the file's own are filled in (SNG-18).

use roxmltree::{Document, Node, ParsingOptions};

use crate::{openlyrics, opensong, Found};

/// A song is small; more elements than this is not one.
const NODES: u32 = 200_000;

/// The parser compares each attribute of an element with the others: an element with very many is refused first.
const ATTRIBUTES: usize = 5_000;

pub(crate) fn child<'a, 'i>(node: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    node.children().find(|c| c.tag_name().name() == name)
}

/// The text directly inside an element, trimmed.
pub(crate) fn text_of(node: Node) -> String {
    let all: String = node
        .children()
        .filter(Node::is_text)
        .filter_map(|c| c.text())
        .collect();
    all.trim().to_string()
}

/// The song of an XML file; none when the text is not XML.
pub(crate) fn read(name: &str, text: &str) -> Result<Option<Found>, String> {
    let start = text.trim_start();
    if !start.starts_with('<') {
        return Ok(None);
    }
    let surely = ["<?xml", "<song", "<!"]
        .iter()
        .any(|s| start.starts_with(s));
    if start
        .split('<')
        .any(|s| s.matches('=').count() > ATTRIBUTES)
    {
        return Err("This XML file has an element too large to be a song.".into());
    }
    let options = ParsingOptions {
        allow_dtd: false,
        nodes_limit: NODES,
        ..ParsingOptions::default()
    };
    let document = match Document::parse_with_options(start, options) {
        Ok(document) => document,
        Err(roxmltree::Error::DtdDetected) => {
            return Err("This XML file defines names of its own, so it is not read.".into())
        }
        Err(_) if !surely => return Ok(None),
        Err(_) => {
            return Err("This XML file is damaged or cut off: export or download it again.".into())
        }
    };
    let song = document.root_element();
    if song.tag_name().name() == "song" {
        let openlyrics = song
            .tag_name()
            .namespace()
            .is_some_and(|n| n.contains("openlyrics"))
            || child(song, "properties").is_some();
        if openlyrics {
            return openlyrics::read(name, song).map(Some);
        }
        if child(song, "lyrics").is_some() || child(song, "title").is_some() {
            return opensong::read(name, song).map(Some);
        }
    }
    Err("This XML file is not a song CMVERSE knows: OpenLyrics and OpenSong are read.".into())
}
