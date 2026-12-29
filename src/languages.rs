// Language manifest generated from the pinned tinytranslate commit.
// Sizes are the exact compressed pack sizes at that commit.

pub struct Language {
    pub code: &'static str,
    pub persian_name: &'static str,
    pub native_name: &'static str,
    pub english_name: &'static str,
    pub pack_size: u64,
    pub pack_in_size: u64,
}

impl Language {
    pub fn download_size(&self) -> u64 { self.pack_size + self.pack_in_size }
    pub fn pack_file(&self) -> String { format!("{}.ttpack.gz", self.code) }
    pub fn pack_in_file(&self) -> String { format!("{}_in.ttpack.gz", self.code) }
}

pub const LANGUAGES: &[Language] = &[
    Language { code: "en", persian_name: "انگلیسی", native_name: "English", english_name: "English", pack_size: 3379341, pack_in_size: 7045355 },
    Language { code: "ru", persian_name: "روسی", native_name: "Русский", english_name: "Russian", pack_size: 3397292, pack_in_size: 7020295 },
    Language { code: "zh", persian_name: "چینی", native_name: "中文", english_name: "Chinese", pack_size: 3374439, pack_in_size: 7000540 },
    Language { code: "uk", persian_name: "اوکراینی", native_name: "Українська", english_name: "Ukrainian", pack_size: 3388325, pack_in_size: 7006911 },
    Language { code: "uz", persian_name: "ازبکی", native_name: "Oʼzbekcha", english_name: "Uzbek", pack_size: 3391899, pack_in_size: 7009632 },
    Language { code: "es", persian_name: "اسپانیایی", native_name: "Español", english_name: "Spanish", pack_size: 3374850, pack_in_size: 7002879 },
    Language { code: "ar", persian_name: "عربی", native_name: "العربية", english_name: "Arabic", pack_size: 3380796, pack_in_size: 7006533 },
    Language { code: "tr", persian_name: "ترکی", native_name: "Türkçe", english_name: "Turkish", pack_size: 3386264, pack_in_size: 6998549 },
    Language { code: "de", persian_name: "آلمانی", native_name: "Deutsch", english_name: "German", pack_size: 3385888, pack_in_size: 7011897 },
    Language { code: "fr", persian_name: "فرانسوی", native_name: "Français", english_name: "French", pack_size: 3375121, pack_in_size: 7010033 },
    Language { code: "vi", persian_name: "ویتنامی", native_name: "Tiếng Việt", english_name: "Vietnamese", pack_size: 3367444, pack_in_size: 6990790 },
    Language { code: "id", persian_name: "اندونزیایی", native_name: "Bahasa Indonesia", english_name: "Bahasa Indonesia", pack_size: 3374128, pack_in_size: 7006154 },
    Language { code: "ko", persian_name: "کره‌ای", native_name: "한국어", english_name: "Korean", pack_size: 3385690, pack_in_size: 6992363 },
    Language { code: "pt", persian_name: "پرتغالی", native_name: "Português", english_name: "Portuguese", pack_size: 3380506, pack_in_size: 7018898 },
    Language { code: "it", persian_name: "ایتالیایی", native_name: "Italiano", english_name: "Italian", pack_size: 3382260, pack_in_size: 7019381 },
    Language { code: "pl", persian_name: "لهستانی", native_name: "Polski", english_name: "Polish", pack_size: 3386460, pack_in_size: 7015779 },
    Language { code: "he", persian_name: "عبری", native_name: "עברית", english_name: "Hebrew", pack_size: 3377565, pack_in_size: 7016354 },
    Language { code: "ja", persian_name: "ژاپنی", native_name: "日本語", english_name: "Japanese", pack_size: 3390188, pack_in_size: 7017503 },
    Language { code: "sr", persian_name: "صربی", native_name: "Српски", english_name: "Serbian", pack_size: 3392950, pack_in_size: 7018944 },
    Language { code: "my", persian_name: "برمه‌ای", native_name: "မြန်မာ", english_name: "Burmese", pack_size: 3334082, pack_in_size: 7013414 },
    Language { code: "ro", persian_name: "رومانیایی", native_name: "Română", english_name: "Romanian", pack_size: 3383101, pack_in_size: 7017321 },
    Language { code: "nl", persian_name: "هلندی", native_name: "Nederlands", english_name: "Dutch", pack_size: 3381864, pack_in_size: 7014683 },
    Language { code: "cs", persian_name: "چکی", native_name: "Čeština", english_name: "Czech", pack_size: 3387294, pack_in_size: 199 },
    Language { code: "th", persian_name: "تایلندی", native_name: "ไทย", english_name: "Thai", pack_size: 3412928, pack_in_size: 7017665 },
    Language { code: "el", persian_name: "یونانی", native_name: "Ελληνικά", english_name: "Greek", pack_size: 3399769, pack_in_size: 7019115 },
    Language { code: "sk", persian_name: "اسلواکی", native_name: "Slovenčina", english_name: "Slovak", pack_size: 3385979, pack_in_size: 7013771 },
    Language { code: "bg", persian_name: "بلغاری", native_name: "Български", english_name: "Bulgarian", pack_size: 3399875, pack_in_size: 7016825 },
    Language { code: "be", persian_name: "بلاروسی", native_name: "Беларуская", english_name: "Belarusian", pack_size: 3406675, pack_in_size: 7012569 },
    Language { code: "hu", persian_name: "مجاری", native_name: "Magyar", english_name: "Hungarian", pack_size: 3393430, pack_in_size: 7015104 },
    Language { code: "bn", persian_name: "بنگالی", native_name: "বাংলা", english_name: "Bengali", pack_size: 3404511, pack_in_size: 7002511 },
    Language { code: "km", persian_name: "خمر", native_name: "ខ្មែរ", english_name: "Khmer", pack_size: 3419899, pack_in_size: 7005980 },
    Language { code: "ms", persian_name: "مالایی", native_name: "Bahasa Melayu", english_name: "Malay", pack_size: 3374283, pack_in_size: 7012281 },
    Language { code: "hi", persian_name: "هندی", native_name: "हिन्दी", english_name: "Hindi", pack_size: 3403029, pack_in_size: 7006245 },
    Language { code: "kk", persian_name: "قزاقی", native_name: "Қазақша", english_name: "Kazakh", pack_size: 3404135, pack_in_size: 7006090 },
    Language { code: "hr", persian_name: "کرواتی", native_name: "Hrvatski", english_name: "Croatian", pack_size: 3382127, pack_in_size: 7006960 },
    Language { code: "az", persian_name: "آذربایجانی", native_name: "Azərbaycan", english_name: "Azerbaijani", pack_size: 3396273, pack_in_size: 7009167 },
    Language { code: "tg", persian_name: "تاجیکی", native_name: "Тоҷикӣ", english_name: "Tajik", pack_size: 3395179, pack_in_size: 7012117 },
    Language { code: "am", persian_name: "امهری", native_name: "አማርኛ", english_name: "Amharic", pack_size: 3388488, pack_in_size: 7004920 },
    Language { code: "no", persian_name: "نروژی", native_name: "Norsk", english_name: "Norwegian", pack_size: 3380034, pack_in_size: 7010545 },
    Language { code: "sv", persian_name: "سوئدی", native_name: "Svenska", english_name: "Swedish", pack_size: 3386586, pack_in_size: 7013392 },
    Language { code: "fi", persian_name: "فنلاندی", native_name: "Suomi", english_name: "Finnish", pack_size: 3385707, pack_in_size: 7011030 },
    Language { code: "da", persian_name: "دانمارکی", native_name: "Dansk", english_name: "Danish", pack_size: 3382438, pack_in_size: 7010287 },
    Language { code: "ky", persian_name: "قرقیزی", native_name: "Кыргызча", english_name: "Kyrgyz", pack_size: 3408270, pack_in_size: 7010168 },
    Language { code: "hy", persian_name: "ارمنی", native_name: "Հայերեն", english_name: "Armenian", pack_size: 3405815, pack_in_size: 6992563 },
    Language { code: "ca", persian_name: "کاتالان", native_name: "Català", english_name: "Catalan", pack_size: 3379207, pack_in_size: 7015160 },
    Language { code: "bs", persian_name: "بوسنیایی", native_name: "Bosanski", english_name: "Bosnian", pack_size: 3387367, pack_in_size: 7009348 },
    Language { code: "lt", persian_name: "لیتوانیایی", native_name: "Lietuvių", english_name: "Lithuanian", pack_size: 3385021, pack_in_size: 7009186 },
    Language { code: "ur", persian_name: "اردو", native_name: "اردو", english_name: "Urdu", pack_size: 3383618, pack_in_size: 7011668 },
    Language { code: "mt", persian_name: "مالتی", native_name: "Malti", english_name: "Maltese", pack_size: 3383308, pack_in_size: 7009613 },
    Language { code: "ka", persian_name: "گرجی", native_name: "ქართული", english_name: "Georgian", pack_size: 3402812, pack_in_size: 6993384 },
    Language { code: "sl", persian_name: "اسلوونیایی", native_name: "Slovenščina", english_name: "Slovenian", pack_size: 3380524, pack_in_size: 7000951 },
    Language { code: "mn", persian_name: "مغولی", native_name: "Монгол", english_name: "Mongolian", pack_size: 3391663, pack_in_size: 6980201 },
    Language { code: "lv", persian_name: "لتونیایی", native_name: "Latviešu", english_name: "Latvian", pack_size: 3386453, pack_in_size: 6991830 },
    Language { code: "mk", persian_name: "مقدونی", native_name: "Македонски", english_name: "Macedonian", pack_size: 3401900, pack_in_size: 7001455 },
    Language { code: "af", persian_name: "آفریکانس", native_name: "Afrikaans", english_name: "Afrikaans", pack_size: 3378230, pack_in_size: 7003444 },
    Language { code: "et", persian_name: "استونیایی", native_name: "Eesti", english_name: "Estonian", pack_size: 3384703, pack_in_size: 7004381 },
    Language { code: "sq", persian_name: "آلبانیایی", native_name: "Shqip", english_name: "Albanian", pack_size: 3382852, pack_in_size: 7005426 },
    Language { code: "ku", persian_name: "کردی", native_name: "Kurdî", english_name: "Kurdish", pack_size: 3394550, pack_in_size: 6996873 },
    Language { code: "mr", persian_name: "مراتی", native_name: "मराठी", english_name: "Marathi", pack_size: 3401585, pack_in_size: 6991631 },
    Language { code: "ta", persian_name: "تامیلی", native_name: "தமிழ்", english_name: "Tamil", pack_size: 3396960, pack_in_size: 6996051 },
    Language { code: "te", persian_name: "تلوگو", native_name: "తెలుగు", english_name: "Telugu", pack_size: 3405337, pack_in_size: 6998664 },
    Language { code: "ml", persian_name: "مالایالام", native_name: "മലയാളം", english_name: "Malayalam", pack_size: 3395453, pack_in_size: 6999399 },
    Language { code: "si", persian_name: "سینهالی", native_name: "සිංහල", english_name: "Sinhala", pack_size: 3400159, pack_in_size: 6970604 },
    Language { code: "tk", persian_name: "ترکمنی", native_name: "Türkmençe", english_name: "Turkmen", pack_size: 3380901, pack_in_size: 6994813 },
    Language { code: "kn", persian_name: "کانادا", native_name: "ಕನ್ನಡ", english_name: "Kannada", pack_size: 3396591, pack_in_size: 6993443 },
    Language { code: "pa", persian_name: "پنجابی", native_name: "ਪੰਜਾਬੀ", english_name: "Punjabi", pack_size: 3388779, pack_in_size: 6986550 },
    Language { code: "gu", persian_name: "گجراتی", native_name: "ગુજરાતી", english_name: "Gujarati", pack_size: 3392050, pack_in_size: 6988932 },
    Language { code: "or", persian_name: "اودیا", native_name: "ଓଡ଼ିଆ", english_name: "Odia", pack_size: 3410192, pack_in_size: 6990995 },
    Language { code: "as", persian_name: "آسامی", native_name: "অসমীয়া", english_name: "Assamese", pack_size: 3391238, pack_in_size: 6992767 },
    Language { code: "lo", persian_name: "لائوسی", native_name: "ລາວ", english_name: "Lao", pack_size: 3415249, pack_in_size: 6996360 },
    Language { code: "is", persian_name: "ایسلندی", native_name: "Íslenska", english_name: "Icelandic", pack_size: 3386910, pack_in_size: 7007167 },
    Language { code: "tt", persian_name: "تاتاری", native_name: "Татарча", english_name: "Tatar", pack_size: 3396973, pack_in_size: 7001421 },
    Language { code: "ba", persian_name: "باشقیری", native_name: "Башҡортса", english_name: "Bashkir", pack_size: 3404025, pack_in_size: 6998651 },
    Language { code: "yue", persian_name: "کانتونی", native_name: "粵語", english_name: "Cantonese", pack_size: 3371774, pack_in_size: 6975699 },
    Language { code: "tl", persian_name: "تاگالوگ", native_name: "Tagalog", english_name: "Filipino", pack_size: 3377164, pack_in_size: 7002192 },
    Language { code: "gl", persian_name: "گالیسی", native_name: "Galego", english_name: "Galician", pack_size: 3377528, pack_in_size: 7003343 },
    Language { code: "so", persian_name: "سومالیایی", native_name: "Soomaali", english_name: "Somali", pack_size: 3379146, pack_in_size: 6988760 },
    Language { code: "cy", persian_name: "ولزی", native_name: "Cymraeg", english_name: "Welsh", pack_size: 3378920, pack_in_size: 6991859 },
    Language { code: "jv", persian_name: "جاوه‌ای", native_name: "Basa Jawa", english_name: "Javanese", pack_size: 3369059, pack_in_size: 6999443 },
    Language { code: "ps", persian_name: "پشتو", native_name: "پښتو", english_name: "Pashto", pack_size: 3389734, pack_in_size: 7001597 },
    Language { code: "ne", persian_name: "نپالی", native_name: "नेपाली", english_name: "Nepali", pack_size: 3403907, pack_in_size: 6997796 },
];

pub fn find(code: &str) -> Option<&'static Language> {
    LANGUAGES.iter().find(|l| l.code == code)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manifest_has_japanese_and_turkish() {
        assert!(find("ja").is_some());
        assert!(find("tr").is_some());
        assert!(find("en").is_some());
        assert!(find("fa").is_none());
    }
    #[test]
    fn manifest_entries_have_both_packs() {
        for l in LANGUAGES {
            assert!(l.pack_size > 0 && l.pack_in_size > 0, "{}", l.code);
            assert_eq!(l.pack_file(), format!("{}.ttpack.gz", l.code));
            assert_eq!(l.pack_in_file(), format!("{}_in.ttpack.gz", l.code));
        }
        assert_eq!(LANGUAGES.len(), 81);
    }
}
