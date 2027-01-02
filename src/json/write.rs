use super::error::JsonError;

/// Writes `value` with the keys of every object sorted.
///
/// Sorts the text `serde_json` writes, which is compact and valid, so that no
/// tree of values is built.
pub(super) fn canonical<T: serde::Serialize>(value: &T) -> Result<String, JsonError> {
    let text = serde_json::to_string(value).map_err(|e| JsonError::write(&e))?;
    let mut out = String::with_capacity(text.len());
    copy_sorted(&text, 0, &mut out);
    Ok(out)
}

/// Copies the value that starts at `at` and returns where it ends.
fn copy_sorted(text: &str, mut at: usize, out: &mut String) -> usize {
    let bytes = text.as_bytes();
    let end = match bytes[at] {
        b'{' => return copy_object(text, at, out),
        b'[' => {
            out.push('[');
            at += 1;
            while bytes[at] != b']' {
                if bytes[at] == b',' {
                    out.push(',');
                    at += 1;
                }
                at = copy_sorted(text, at, out);
            }
            out.push(']');
            return at + 1;
        }
        b'"' => string_end(bytes, at),
        _ => bytes[at..]
            .iter()
            .position(|b| matches!(b, b',' | b']' | b'}'))
            .map_or(bytes.len(), |n| at + n),
    };
    out.push_str(&text[at..end]);
    end
}

/// Writes the members as they come, and puts them in order only if they are not.
fn copy_object(text: &str, mut at: usize, out: &mut String) -> usize {
    let bytes = text.as_bytes();
    out.push('{');
    at += 1;
    let start = out.len();
    let mut members: Vec<(&str, std::ops::Range<usize>)> = Vec::new();
    while bytes[at] != b'}' {
        if bytes[at] == b',' {
            out.push(',');
            at += 1;
        }
        let from = out.len();
        let key_end = string_end(bytes, at);
        out.push_str(&text[at..=key_end]); // with the colon
        let key = &text[at + 1..key_end - 1];
        at = copy_sorted(text, key_end + 1, out);
        members.push((key, from..out.len()));
    }
    if !members.is_sorted_by(|(a, _), (b, _)| compare(a, b).is_le()) {
        members.sort_by(|(a, _), (b, _)| compare(a, b));
        let unsorted = out.split_off(start);
        for (i, (_, member)) in members.into_iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&unsorted[member.start - start..member.end - start]);
        }
    }
    out.push('}');
    at + 1
}

/// The end of the string literal that starts at `at`.
fn string_end(bytes: &[u8], at: usize) -> usize {
    let mut end = at + 1;
    while bytes[end] != b'"' {
        end += if bytes[end] == b'\\' { 2 } else { 1 };
    }
    end + 1
}

/// UTF-16 order, as RFC 8785 asks for, of two keys as they are written. For plain
/// ASCII that is byte order.
fn compare(a: &str, b: &str) -> std::cmp::Ordering {
    let plain = |s: &str| s.is_ascii() && !s.contains('\\');
    if plain(a) && plain(b) {
        return a.cmp(b);
    }
    let unescape =
        |s: &str| serde_json::from_str(&format!("\"{s}\"")).unwrap_or_else(|_| s.to_owned());
    let (a, b): (String, String) = (unescape(a), unescape(b));
    a.encode_utf16().cmp(b.encode_utf16())
}
