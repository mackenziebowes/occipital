use crate::core::types::TextCluster;

const UNITS: &[&str] = &[
    "mmHg", "units", "mmol", "mEq", "mcg", "USD", "min", "sec", "bpm", "mg", "kg", "mL", "hr",
    "px", "ms", "g", "L", "%", "$",
];

pub fn scan_cluster(cluster: &TextCluster) -> Vec<String> {
    if cluster.word_count <= 6 {
        return Vec::new();
    }
    scan(&cluster.text)
}

pub fn scan(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut matches = Vec::new();
    let mut i = 0;
    while i < len {
        if bytes[i] == b'$' && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric()) {
            if let Some(end) = parse_number(bytes, i + 1) {
                if end == len || !bytes[end].is_ascii_alphanumeric() {
                    matches.push(text[i..end].to_string());
                    i = end;
                    continue;
                }
            }
        }
        if bytes[i].is_ascii_digit()
            && (i == 0 || (!bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'.'))
        {
            if let Some(num_end) = parse_number(bytes, i) {
                if let Some(unit_end) = match_unit_after(text, bytes, num_end) {
                    matches.push(text[i..unit_end].to_string());
                    i = unit_end;
                    continue;
                }
                if !text[i..num_end].contains('.') {
                    if let Some(ratio_end) = match_ratio_after(text, bytes, num_end) {
                        matches.push(text[i..ratio_end].to_string());
                        i = ratio_end;
                        continue;
                    }
                }
                i = num_end;
                continue;
            }
        }
        i += 1;
    }
    matches
}

fn parse_number(bytes: &[u8], start: usize) -> Option<usize> {
    let len = bytes.len();
    let mut p = start;
    while p < len && bytes[p].is_ascii_digit() {
        p += 1;
    }
    if p == start {
        return None;
    }
    if p + 1 < len && bytes[p] == b'.' && bytes[p + 1].is_ascii_digit() {
        p += 1;
        while p < len && bytes[p].is_ascii_digit() {
            p += 1;
        }
    }
    Some(p)
}

fn match_unit_after(text: &str, bytes: &[u8], num_end: usize) -> Option<usize> {
    let mut p = num_end;
    while p < bytes.len() && bytes[p] == b' ' {
        p += 1;
    }
    let rest = &text[p..];
    for unit in UNITS {
        if rest.starts_with(unit) {
            let end = p + unit.len();
            if *unit == "%" || *unit == "$" {
                if end == bytes.len() || !bytes[end].is_ascii_alphanumeric() {
                    return Some(end);
                }
            } else if end == bytes.len() || !bytes[end].is_ascii_alphanumeric() {
                return Some(end);
            }
        }
    }
    None
}

fn match_ratio_after(text: &str, bytes: &[u8], num_end: usize) -> Option<usize> {
    let len = bytes.len();
    let mut p = num_end;
    while p < len && bytes[p] == b' ' {
        p += 1;
    }
    if p < len && bytes[p] == b'/' {
        p += 1;
    } else if p > num_end && text[p..].starts_with("of") {
        p += 2;
        if p >= len || bytes[p] != b' ' {
            return None;
        }
    } else {
        return None;
    }
    while p < len && bytes[p] == b' ' {
        p += 1;
    }
    let mut end = p;
    while end < len && bytes[end].is_ascii_digit() {
        end += 1;
    }
    if end == p {
        return None;
    }
    if end < len && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'.') {
        return None;
    }
    Some(end)
}
