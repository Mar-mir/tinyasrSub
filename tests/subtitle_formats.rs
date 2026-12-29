use tinyasrsub::subtitle::{parse_bytes, write_srt};

fn check(name: &str, data: &[u8], min_cues: usize) {
    let parsed = parse_bytes(data).unwrap_or_else(|e| panic!("{name} failed: {e}"));
    assert!(
        parsed.cues.len() >= min_cues,
        "{name}: expected at least {min_cues} cues, got {} ({:?})",
        parsed.cues.len(),
        parsed.cues
    );
    assert!(parsed.cues[0].end_ms >= parsed.cues[0].start_ms, "{name}");
    println!("{name}: {} cues, first {:?}", parsed.cues.len(), parsed.cues[0]);
}

#[test]
fn parse_srt_bom_crlf() {
    let mut data = vec![0xEF, 0xBB, 0xBF];
    data.extend_from_slice(b"1\r\n00:00:01,000 --> 00:00:03,500\r\nHello world\r\n\r\n2\r\n00:00:04,000 --> 00:00:05,000\r\nSecond line\r\n");
    check("srt", &data, 2);
    let parsed = parse_bytes(&data).unwrap();
    assert_eq!(parsed.cues[0].start_ms, 1000);
    assert_eq!(parsed.cues[0].end_ms, 3500);
}

#[test]
fn parse_ass_with_override_tags() {
    let data = b"[Script Info]\nTitle: test\nScriptType: v4.00+\n\n[V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\nStyle: Default,Arial,20,&H00FFFFFF,&H0000FFFF,&H00000000,&H00000000,0,0,0,0,100,100,0,0,1,2,0,2,10,10,10,1\n\n[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\nDialogue: 0,0:00:01.00,0:00:03.50,Default,,0,0,0,,{\\pos(100,200)}Hello ASS\\Nsecond line\nDialogue: 0,0:00:04.00,0:00:05.00,Default,,0,0,0,,Bye\n";
    check("ass", data, 2);
    let parsed = parse_bytes(data).unwrap();
    assert!(!parsed.cues[0].text.contains("pos"), "{:?}", parsed.cues[0].text);
}

#[test]
fn parse_ssa() {
    let data = b"[Script Info]\nTitle: test\n\n[V4 Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, TertiaryColour, BackColour, Bold, Italic, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, AlphaLevel, Encoding\nStyle: Default,Arial,20,16777215,65535,0,0,0,0,1,2,0,2,10,10,10,0,1\n\n[Events]\nFormat: Marked, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\nDialogue: Marked=0,0:00:01.00,0:00:03.00,Default,,0,0,0,,Hello SSA\n";
    check("ssa", data, 1);
}

#[test]
fn parse_vtt_with_cue_settings() {
    let data = b"WEBVTT\n\n00:00:01.000 --> 00:00:03.500 align:center\n<v Speaker>Hello VTT</v>\n\n00:00:04.000 --> 00:00:05.000\nSecond\n";
    check("vtt", data, 2);
}

#[test]
fn parse_sbv() {
    let data = b"0:00:01.000,0:00:03.500\nHello SBV\n\n0:00:04.000,0:00:05.000\nSecond\n";
    check("sbv", data, 2);
}

#[test]
fn parse_ttml() {
    let data = br#"<?xml version="1.0" encoding="UTF-8"?>
<tt xmlns="http://www.w3.org/ns/ttml"><body><div>
<p begin="00:00:01.000" end="00:00:03.500">Hello TTML</p>
<p begin="00:00:04.000" end="00:00:05.000">Second</p>
</div></body></tt>"#;
    check("ttml", data, 2);
}

#[test]
fn parse_dfxp() {
    let data = br#"<?xml version="1.0" encoding="UTF-8"?>
<tt xmlns="http://www.w3.org/2006/10/ttaf1" xml:lang="en"><body><div xml:lang="en">
<p begin="00:00:01.000" end="00:00:03.500">Hello DFXP</p>
</div></body></tt>"#;
    check("dfxp", data, 1);
}

#[test]
fn parse_sami() {
    let data = b"<SAMI>\n<HEAD><TITLE>test</TITLE></HEAD>\n<BODY>\n<SYNC Start=1000><P Class=ENCC>Hello SAMI\n<SYNC Start=3500><P Class=ENCC>&nbsp;\n<SYNC Start=4000><P Class=ENCC>Second\n<SYNC Start=5000><P Class=ENCC>&nbsp;\n</BODY>\n</SAMI>\n";
    check("sami", data, 2);
}

#[test]
fn parse_microdvd_with_fps() {
    let data = b"{1}{1}25.000\n{25}{75}Hello MicroDVD\n{100}{125}Second|line\n";
    check("microdvd", data, 2);
    let parsed = parse_bytes(data).unwrap();
    assert_eq!(parsed.cues[0].start_ms, 1000);
}

#[test]
fn parse_subviewer_sub() {
    let data = b"[INFORMATION]\n[TITLE]test\n[END INFORMATION]\n[SUBTITLE]\n[COLF]&HFFFFFF,[STYLE]bd,[SIZE]18,[FONT]Arial\n00:00:01.00,00:00:03.50\nHello SubViewer\n\n00:00:04.00,00:00:05.00\nSecond\n";
    check("subviewer", data, 2);
}

#[test]
fn parse_mpl2() {
    let data = b"[10][35]Hello MPL2\n[40][50]Second\n";
    check("mpl2", data, 2);
    let parsed = parse_bytes(data).unwrap();
    assert_eq!(parsed.cues[0].start_ms, 1000);
}

#[test]
fn parse_lrc() {
    let data = b"[ti:Test]\n[00:01.00]Hello LRC\n[00:04.00]Second line\n[00:06.00]\n";
    check("lrc", data, 2);
}

#[test]
fn reject_plain_text() {
    let data = b"This is just a plain text file.\nIt has no timings at all.\n";
    assert!(parse_bytes(data).is_err());
}

#[test]
fn reject_empty() {
    assert!(parse_bytes(b"").is_err());
}

#[test]
fn orange_srt_roundtrip() {
    let data = b"1\n00:00:01,000 --> 00:00:03,500\nHello\n\n2\n00:00:04,000 --> 00:00:05,000\nWorld\n";
    let parsed = parse_bytes(data).unwrap();
    let out = write_srt(&parsed.cues, "#FFA500");
    let text = String::from_utf8(out).unwrap();
    assert_eq!(text.matches("#FFA500").count(), 2);
}
