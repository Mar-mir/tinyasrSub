// Translation engine wrapper.
//
// The real engine is tinytranslate pinned at commit
// 7a5531ca12c0712394664dd7dc9f94d888c9a6c5, vendored under
// vendor/tinytranslate and enabled with the `engine` Cargo feature.
//
// The English to Persian model packs are embedded inside the exe
// itself and decompressed in memory. No pack files beside the exe
// are needed for English. Downloaded extra source languages keep
// their two packs as per user files and reuse the embedded core
// and Persian packs.
//
// Without the `engine` feature the app builds and the interface and
// subtitle pipeline can be tested, but translation reports a clear
// error instead of pretending to work.

use crate::packs::{embedded, embedded_model_present, embedded_pack, pack_path};

pub struct Engine {
    #[cfg(feature = "engine")]
    inner: tinytranslate::Translator,
    #[cfg(not(feature = "engine"))]
    _src: String,
}

impl Engine {
    pub fn load(src_code: &str) -> Result<Engine, String> {
        if !embedded_model_present() {
            return Err(
                "مدل انگلیسی به فارسی داخل این ساخت نیست. ساخت رسمی برنامه را نصب کنید."
                    .to_string(),
            );
        }
        #[cfg(feature = "engine")]
        {
            let core = embedded_pack(embedded::CORE_GZ)?;
            let fa = embedded_pack(embedded::FA_GZ)?;
            let fa_out = embedded_pack(embedded::FA_OUT_GZ)?;
            let (src, src_in) = if src_code == "en" {
                (
                    embedded_pack(embedded::EN_GZ)?,
                    embedded_pack(embedded::EN_IN_GZ)?,
                )
            } else {
                let src_path = pack_path(&format!("{src_code}.ttpack.gz"));
                let src_in_path = pack_path(&format!("{src_code}_in.ttpack.gz"));
                for f in [&src_path, &src_in_path] {
                    if !f.exists() {
                        return Err(format!(
                            "فایل مدل پیدا نشد: {}",
                            f.file_name().unwrap_or_default().to_string_lossy()
                        ));
                    }
                }
                (
                    std::fs::read(&src_path).map_err(|e| e.to_string())?,
                    std::fs::read(&src_in_path).map_err(|e| e.to_string())?,
                )
            };
            let mut inner =
                tinytranslate::Translator::from_bytes(&core, &src, &src_in, &fa, &fa_out)
                    .map_err(|e| format!("بارگذاری مدل ناموفق بود: {e}"))?;
            let threads = std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(4)
                .clamp(1, 8);
            inner.set_threads(threads);
            Ok(Engine { inner })
        }
        #[cfg(not(feature = "engine"))]
        {
            let _ = src_code;
            Err("موتور ترجمه در این ساخت آزمایشی وصل نشده است".to_string())
        }
    }

    pub fn translate(&mut self, text: &str, ctrl_mask: u32, beam: u32) -> Result<String, String> {
        #[cfg(feature = "engine")]
        {
            let options = tinytranslate::TranslateOptions {
                beam: beam as usize,
                ctrl_mask: ctrl_mask as u16,
                ..Default::default()
            };
            Ok(self.inner.translate_with_options(text, options))
        }
        #[cfg(not(feature = "engine"))]
        {
            let _ = (text, ctrl_mask, beam);
            Err("موتور ترجمه در این ساخت آزمایشی وصل نشده است".to_string())
        }
    }
}
