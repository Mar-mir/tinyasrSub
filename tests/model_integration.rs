// Real model tests. The English to Persian packs are embedded in the
// binary by build.rs from embedded-models/*.ttpack.gz.
// Run with: cargo test --features engine --test model_integration -- --ignored --nocapture
// Japanese and Turkish packs must exist as decompressed files under
// $TINYASRSUB_DATA/models for the second test.
use std::time::Instant;

fn has_persian(s: &str) -> bool {
    s.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c))
}

#[test]
#[ignore]
fn english_to_persian_informal_and_formal() {
    assert!(tinyasrsub::packs::embedded_model_present());
    let t = Instant::now();
    let mut engine = tinyasrsub::engine::Engine::load("en").expect("load embedded en model");
    println!("load_ms={}", t.elapsed().as_millis());
    let sentences = [
        "I told you not to go in there alone.",
        "You have got to be kidding me.",
        "We need to get out of here before they find us.",
        "She said she would meet us at the station at 7:30.",
    ];
    for (name, ctrl) in [("auto", 0), ("informal", 2), ("formal", 4)] {
        for s in sentences {
            let t = Instant::now();
            let out = engine.translate(s, ctrl, 4).expect("translate");
            println!("{name} | {s} | {out} | {}ms", t.elapsed().as_millis());
            assert!(has_persian(&out), "no Persian in output: {out}");
        }
    }
}

#[test]
#[ignore]
fn japanese_and_turkish_to_persian() {
    for (code, text) in [
        ("ja", "駅で7時30分に会いましょう。"),
        ("tr", "İstasyonda saat yedi buçukta buluşalım."),
    ] {
        let t = Instant::now();
        let mut engine = tinyasrsub::engine::Engine::load(code).expect("load language model");
        let out = engine.translate(text, 2, 4).expect("translate");
        println!("{code} | {text} | {out} | {}ms", t.elapsed().as_millis());
        assert!(has_persian(&out), "no Persian in output: {out}");
    }
}
