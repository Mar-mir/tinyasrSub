use subtitler::SubtitleFormat;

#[derive(Debug, Clone, PartialEq)]
pub struct Cue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct ParsedSubtitle {
    pub format_name: String,
    pub cues: Vec<Cue>,
    pub warnings: Vec<String>,
}

pub const SUPPORTED_EXTENSIONS: &[&str] = &[
    "srt", "ass", "ssa", "vtt", "sbv", "ttml", "dfxp", "smi", "sami", "sub", "mpl", "mpl2",
    "lrc", "xml",
];

pub fn parse_bytes(data: &[u8]) -> Result<ParsedSubtitle, String> {
    if data.is_empty() {
        return Err("فایل خالی است".to_string());
    }
    // Normalize UTF-16 and UTF-8 BOM so format detection sees plain text.
    let decoded;
    let data: &[u8] = if data.starts_with(&[0xFF, 0xFE]) || data.starts_with(&[0xFE, 0xFF]) {
        let little = data[0] == 0xFF;
        let units: Vec<u16> = data[2..]
            .chunks_exact(2)
            .map(|c| {
                if little {
                    u16::from_le_bytes([c[0], c[1]])
                } else {
                    u16::from_be_bytes([c[0], c[1]])
                }
            })
            .collect();
        decoded = String::from_utf16_lossy(&units).into_bytes();
        &decoded
    } else if data.starts_with(&[0xEF, 0xBB, 0xBF]) {
        &data[3..]
    } else {
        data
    };
    let text_head = String::from_utf8_lossy(&data[..data.len().min(4096)]).to_lowercase();
    if text_head.contains("<sami") || text_head.contains("<sync") {
        return parse_sami(data);
    }
    if is_mpl2(data) {
        return parse_mpl2(data);
    }
    let format = subtitler::detect_format(data)
        .ok_or_else(|| "فرمت این فایل زیرنویس شناخته نشد".to_string())?;
    let file = subtitler::parse_bytes_as(data, format)
        .map_err(|e| format!("خواندن زیرنویس ناموفق بود: {e}"))?;
    let mut warnings = Vec::new();
    let format_name = format!("{format:?}");
    if let subtitler::SubtitleFile::MicroDvd { fps, .. } = &file {
        if (*fps - 23.976).abs() < 0.001 {
            warnings.push(
                "نرخ فریم در فایل MicroDVD نبود. نرخ 23.976 فرض شد.".to_string(),
            );
        }
    }
    let cues: Vec<Cue> = file
        .subtitles()
        .iter()
        .filter(|s| !s.is_comment)
        .map(|s| Cue {
            start_ms: s.start,
            end_ms: s.end.max(s.start),
            text: clean_cue_text(&s.text),
        })
        .collect();
    if cues.is_empty() {
        return Err("هیچ خط زیرنویسی در فایل پیدا نشد".to_string());
    }
    Ok(ParsedSubtitle {
        format_name,
        cues,
        warnings,
    })
}

/// Remove formatting tags and normalize whitespace before translation.
/// Speaker dashes at line starts are kept.
pub fn clean_cue_text(raw: &str) -> String {
    let mut text = raw.replace("\\N", "\n").replace("\\n", "\n").replace("\\h", " ");
    // Remove ASS override blocks {...}
    text = remove_between(&text, '{', '}');
    // Remove HTML like tags <...>
    text = remove_between(&text, '<', '>');
    // Decode a few common entities.
    text = text
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ");
    let lines: Vec<String> = text
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty())
        .collect();
    lines.join("\n")
}

fn remove_between(text: &str, open: char, close: char) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0usize;
    for ch in text.chars() {
        if ch == open {
            depth += 1;
        } else if ch == close {
            depth = depth.saturating_sub(1);
        } else if depth == 0 {
            out.push(ch);
        }
    }
    out
}

/// True for cues that should pass through without translation.
pub fn is_passthrough(text: &str) -> bool {
    let t = text.trim();
    if t.is_empty() {
        return true;
    }
    // Music only or symbols only: no letters or digits.
    !t.chars().any(|c| c.is_alphanumeric())
}

/// Wrap Persian text to at most two lines of about 42 visible characters.
pub fn wrap_persian(text: &str) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= 42 {
        return flat;
    }
    let words: Vec<&str> = flat.split(' ').collect();
    let total: usize = flat.chars().count();
    let mut best: Option<(usize, usize)> = None; // (index, diff from half)
    let mut acc = 0usize;
    for (i, w) in words.iter().enumerate().take(words.len().saturating_sub(1)) {
        acc += w.chars().count() + 1;
        let diff = (total as i64 - 2 * acc as i64).unsigned_abs() as usize;
        if best.map(|(_, d)| diff < d).unwrap_or(true) {
            best = Some((i + 1, diff));
        }
    }
    match best {
        Some((idx, _)) => format!("{}\n{}", words[..idx].join(" "), words[idx..].join(" ")),
        None => flat,
    }
}

pub fn format_timestamp(ms: u64) -> String {
    let h = ms / 3_600_000;
    let m = (ms % 3_600_000) / 60_000;
    let s = (ms % 60_000) / 1000;
    let milli = ms % 1000;
    format!("{h:02}:{m:02}:{s:02},{milli:03}")
}

/// Write SRT bytes: UTF-8 BOM, CRLF, renumbered cues, color tag in every cue
/// when a color is given.
pub fn write_srt(cues: &[Cue], color: &str) -> Vec<u8> {
    let mut out = String::new();
    out.push('\u{feff}');
    for (i, cue) in cues.iter().enumerate() {
        out.push_str(&format!("{}\r\n", i + 1));
        out.push_str(&format!(
            "{} --> {}\r\n",
            format_timestamp(cue.start_ms),
            format_timestamp(cue.end_ms)
        ));
        let text = cue.text.trim();
        if color.is_empty() {
            out.push_str(&text.replace('\n', "\r\n"));
        } else {
            out.push_str(&format!(
                "<font color=\"{color}\">{}</font>",
                text.replace('\n', "\r\n")
            ));
        }
        out.push_str("\r\n\r\n");
    }
    out.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_removes_ass_and_html_tags() {
        assert_eq!(clean_cue_text("{\\pos(10,10)}Hello <b>world</b>\\Nagain"), "Hello world\nagain");
    }
    #[test]
    fn passthrough_music() {
        assert!(is_passthrough("♪ ♪"));
        assert!(is_passthrough(""));
        assert!(!is_passthrough("Hello"));
    }
    #[test]
    fn srt_output_has_bom_crlf_and_orange() {
        let cues = vec![
            Cue { start_ms: 1000, end_ms: 3500, text: "متن فارسی".into() },
            Cue { start_ms: 4000, end_ms: 5000, text: "خط دوم".into() },
        ];
        let bytes = write_srt(&cues, "#FFA500");
        assert_eq!(&bytes[..3], &[0xEF, 0xBB, 0xBF]);
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.contains("\r\n"));
        assert_eq!(text.matches("<font color=\"#FFA500\">").count(), 2);
        assert!(text.contains("00:00:01,000 --> 00:00:03,500"));
        assert!(text.contains("\r\n2\r\n"));
    }
    #[test]
    fn wrap_two_lines() {
        let long = "این یک جمله فارسی نسبتا طولانی است که باید در دو خط نمایش داده شود تا خوانا بماند";
        let wrapped = wrap_persian(long);
        assert_eq!(wrapped.lines().count(), 2);
    }
}

fn is_mpl2(data: &[u8]) -> bool {
    let text = String::from_utf8_lossy(data);
    let mut seen = 0;
    for line in text.lines().take(20) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if parse_mpl2_line(line).is_some() {
            seen += 1;
        } else {
            return false;
        }
    }
    seen > 0
}

fn parse_mpl2_line(line: &str) -> Option<(u64, u64, String)> {
    // MPL2 timing is in deciseconds: [10][35] means 1.0s to 3.5s.
    let rest = line.strip_prefix('[')?;
    let (start, rest) = rest.split_once(']')?;
    let rest = rest.strip_prefix('[')?;
    let (end, text) = rest.split_once(']')?;
    let start: u64 = start.trim().parse().ok()?;
    let end: u64 = end.trim().parse().ok()?;
    Some((start * 100, end * 100, text.replace('|', "\n")))
}

fn parse_mpl2(data: &[u8]) -> Result<ParsedSubtitle, String> {
    let text = String::from_utf8_lossy(data);
    let cues: Vec<Cue> = text
        .lines()
        .filter_map(|l| parse_mpl2_line(l.trim()))
        .map(|(start_ms, end_ms, text)| Cue {
            start_ms,
            end_ms: end_ms.max(start_ms),
            text: clean_cue_text(&text),
        })
        .collect();
    if cues.is_empty() {
        return Err("هیچ خط زیرنویسی در فایل پیدا نشد".to_string());
    }
    Ok(ParsedSubtitle {
        format_name: "Mpl2".to_string(),
        cues,
        warnings: Vec::new(),
    })
}

fn parse_sami(data: &[u8]) -> Result<ParsedSubtitle, String> {
    let text = String::from_utf8_lossy(data);
    let lower = text.to_lowercase();
    let mut points: Vec<(u64, String)> = Vec::new();
    let mut search_from = 0usize;
    while let Some(pos) = lower[search_from..].find("<sync") {
        let tag_start = search_from + pos;
        let Some(tag_end_rel) = lower[tag_start..].find('>') else {
            break;
        };
        let tag = &lower[tag_start..tag_start + tag_end_rel];
        let start_ms = tag
            .split("start=")
            .nth(1)
            .map(|v| {
                v.trim_start_matches(['"', '\''])
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect::<String>()
            })
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        let content_start = tag_start + tag_end_rel + 1;
        let content_end = lower[content_start..]
            .find("<sync")
            .map(|p| content_start + p)
            .unwrap_or(text.len());
        let raw = &text[content_start..content_end];
        let cleaned = clean_cue_text(&raw.replace("<br>", "\n").replace("<BR>", "\n"));
        points.push((start_ms, cleaned));
        search_from = content_start;
    }
    let mut cues = Vec::new();
    for i in 0..points.len() {
        let (start_ms, text) = &points[i];
        if text.trim().is_empty() {
            continue;
        }
        let end_ms = points
            .get(i + 1)
            .map(|(t, _)| *t)
            .unwrap_or(start_ms + 2000)
            .max(*start_ms);
        cues.push(Cue {
            start_ms: *start_ms,
            end_ms,
            text: text.clone(),
        });
    }
    if cues.is_empty() {
        return Err("هیچ خط زیرنویسی در فایل پیدا نشد".to_string());
    }
    Ok(ParsedSubtitle {
        format_name: "Sami".to_string(),
        cues,
        warnings: Vec::new(),
    })
}
