use std::path::PathBuf;

// Binary assets are stored base64 encoded so the repository can be
// pushed as plain text. They are decoded here into OUT_DIR.
fn decode_base64(input: &str) -> Vec<u8> {
    let mut table = [255u8; 256];
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    for (i, c) in alphabet.iter().enumerate() {
        table[*c as usize] = i as u8;
    }
    let clean: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace() && *b != b'=')
        .collect();
    let mut out = Vec::with_capacity(clean.len() * 3 / 4);
    for chunk in clean.chunks(4) {
        let mut vals = [0u8; 4];
        for (i, b) in chunk.iter().enumerate() {
            vals[i] = table[*b as usize];
        }
        out.push((vals[0] << 2) | (vals[1] >> 4));
        if chunk.len() > 2 {
            out.push((vals[1] << 4) | (vals[2] >> 2));
        }
        if chunk.len() > 3 {
            out.push((vals[2] << 6) | vals[3]);
        }
    }
    out
}

fn decode_asset(src: &str, dest_name: &str, out_dir: &PathBuf) {
    println!("cargo:rerun-if-changed={src}");
    // Large base64 assets are stored as .partNN chunks in the repository.
    let text = if std::path::Path::new(src).exists() {
        std::fs::read_to_string(src).expect("read base64 asset")
    } else {
        let mut joined = String::new();
        for n in 1.. {
            let part = format!("{src}.part{n:02}");
            println!("cargo:rerun-if-changed={part}");
            match std::fs::read_to_string(&part) {
                Ok(chunk) => joined.push_str(&chunk),
                Err(_) => break,
            }
        }
        assert!(!joined.is_empty(), "missing base64 asset {src}");
        joined
    };
    let bytes = decode_base64(&text);
    std::fs::write(out_dir.join(dest_name), bytes).expect("write decoded asset");
}

fn main() {
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    decode_asset("assets/fonts/Vazirmatn-Regular.ttf.b64", "Vazirmatn-Regular.ttf", &out_dir);
    decode_asset("assets/fonts/Vazirmatn-Bold.ttf.b64", "Vazirmatn-Bold.ttf", &out_dir);
    decode_asset("assets/icon.rgba.b64", "icon.rgba", &out_dir);
    decode_asset("assets/icon.ico.b64", "icon.ico", &out_dir);
    embed_model_packs(&out_dir);

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon(out_dir.join("icon.ico").to_str().expect("icon path"));
        res.set("ProductName", "tinyasrSub");
        res.set("FileDescription", "tinyasrSub offline subtitle translation");
        res.set("CompanyName", "tinyasrSub");
        let _ = res.compile();
    }
}

// The English to Persian model packs are embedded into the exe itself.
// CI downloads the five pinned .ttpack.gz files into embedded-models/
// before building. They are copied to OUT_DIR and included with
// include_bytes, so the finished exe needs no pack files beside it.
// A build without the packs still compiles for interface tests, but
// the engine then reports that the embedded model is missing.
fn embed_model_packs(out_dir: &PathBuf) {
    let names = [
        ("CORE_GZ", "core.ttpack.gz"),
        ("EN_GZ", "en.ttpack.gz"),
        ("EN_IN_GZ", "en_in.ttpack.gz"),
        ("FA_GZ", "fa.ttpack.gz"),
        ("FA_OUT_GZ", "fa_out.ttpack.gz"),
    ];
    let mut code = String::new();
    let mut all_present = true;
    for (const_name, file_name) in names {
        let src = PathBuf::from("embedded-models").join(file_name);
        println!("cargo:rerun-if-changed={}", src.display());
        if src.exists() {
            let dest = out_dir.join(file_name);
            std::fs::copy(&src, &dest).expect("copy embedded model pack");
            code.push_str(&format!(
                "pub static {const_name}: &[u8] = include_bytes!({:?});\n",
                dest.to_string_lossy()
            ));
        } else {
            all_present = false;
            code.push_str(&format!("pub static {const_name}: &[u8] = &[];\n"));
        }
    }
    code.push_str(&format!(
        "pub const EMBEDDED_MODEL_PRESENT: bool = {all_present};\n"
    ));
    std::fs::write(out_dir.join("embedded_packs.rs"), code).expect("write embedded packs");
}
