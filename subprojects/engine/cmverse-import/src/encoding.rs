//! The letters of a file (SNG-17).

/// The upper half of Windows-1252 where it is not ISO 8859-1: 0x80 to 0x9F.
const HIGH: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}',
    '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
];

fn windows_1252(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&b| {
            let high = usize::from(b).checked_sub(0x80).and_then(|i| HIGH.get(i));
            high.copied().unwrap_or(char::from(b))
        })
        .collect()
}

/// UTF-16 after its mark; the flag says that something was not a letter.
fn utf16(bytes: &[u8], from: fn([u8; 2]) -> u16) -> (String, bool) {
    let (pairs, rest) = bytes.as_chunks::<2>();
    let mut bad = !rest.is_empty();
    let units = pairs.iter().map(|p| from(*p));
    let text = char::decode_utf16(units)
        .map(|c| {
            c.unwrap_or_else(|_| {
                bad = true;
                char::REPLACEMENT_CHARACTER
            })
        })
        .collect();
    (text, bad)
}

/// The encoding that an XML declaration at the start names, in lower case.
fn declared(bytes: &[u8]) -> Option<String> {
    let start = bytes.get(..bytes.len().min(200))?;
    let start = String::from_utf8_lossy(start).to_ascii_lowercase();
    let declaration = start
        .trim_start()
        .strip_prefix("<?xml")?
        .split("?>")
        .next()?;
    let value = declaration.split_once("encoding")?.1;
    let value = value.trim_start().strip_prefix('=')?.trim_start();
    let quote = value.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    value.split(quote).nth(1).map(str::to_string)
}

/// The text, and whether it had to be guessed.
pub(crate) fn decode(bytes: &[u8]) -> Result<(String, bool), String> {
    if let Some(rest) = bytes.strip_prefix(b"\xff\xfe") {
        return Ok(utf16(rest, u16::from_le_bytes));
    }
    if let Some(rest) = bytes.strip_prefix(b"\xfe\xff") {
        return Ok(utf16(rest, u16::from_be_bytes));
    }
    let marked = bytes.strip_prefix(b"\xef\xbb\xbf");
    let bytes = marked.unwrap_or(bytes);
    match declared(bytes).filter(|_| marked.is_none()).as_deref() {
        None | Some("utf-8" | "us-ascii") => {}
        Some("iso-8859-1" | "latin1" | "windows-1252" | "cp1252") => {
            return Ok((windows_1252(bytes), false));
        }
        Some(other) => {
            return Err(format!(
                "The file says its letters are “{other}”, which cannot be read: save it as UTF-8."
            ));
        }
    }
    Ok(match std::str::from_utf8(bytes) {
        Ok(text) => (text.to_string(), false),
        Err(_) => (windows_1252(bytes), true),
    })
}
