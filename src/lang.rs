//! The languages of the interface. The texts are German in the source and are looked up by that
//! text in `locales/<code>.json` (rust-i18n); the language can be switched at any time because the
//! interface is drawn anew every frame.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    De,
    En,
    /// Brazilian Portuguese.
    PtBr,
    /// Simplified Chinese.
    Zh,
}

impl Lang {
    pub const ALL: [Lang; 4] = [Lang::De, Lang::En, Lang::PtBr, Lang::Zh];

    pub fn code(self) -> &'static str {
        match self {
            Lang::De => "de",
            Lang::En => "en",
            Lang::PtBr => "pt-BR",
            Lang::Zh => "zh-CN",
        }
    }

    /// The short name in the title bar.
    pub fn short(self) -> &'static str {
        match self {
            Lang::De => "DE",
            Lang::En => "EN",
            Lang::PtBr => "PT",
            Lang::Zh => "中文",
        }
    }

    /// The language's name in that language.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::De => "Deutsch",
            Lang::En => "English",
            Lang::PtBr => "Português (Brasil)",
            Lang::Zh => "简体中文",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        let code = code.to_ascii_lowercase().replace('_', "-");
        let base = code.split('-').next().unwrap_or("");
        if base == "pt" {
            // WHY: Brazilian Portuguese is the Portuguese variant we ship; it is more useful than
            // falling back to English for other Portuguese locales or a bare `pt`.
            return Some(Lang::PtBr);
        }
        if base == "zh" {
            // WHY: Taiwan, Hong Kong and Macao write traditional characters, which our simplified
            // texts are not; English serves them better
            let traditional = ["hant", "tw", "hk", "mo"].iter().any(|t| code.split('-').skip(1).any(|p| p == *t));
            return (!traditional).then_some(Lang::Zh);
        }
        Lang::ALL.into_iter().find(|l| l.code() == base)
    }

    /// The language of the operating system when it is one of ours, else English.
    pub fn system() -> Lang {
        Lang::of_locale(sys_locale::get_locale().as_deref())
    }

    /// The language for a system locale such as `de-AT` or `en_US`: ours when we have it, else
    /// English (more people read it than German).
    pub fn of_locale(locale: Option<&str>) -> Lang {
        locale.and_then(Lang::from_code).unwrap_or(Lang::En)
    }

    /// The language the interface is shown in right now.
    pub fn current() -> Lang {
        Lang::from_code(&rust_i18n::locale()).unwrap_or(Lang::De)
    }

    /// The address of a page of the website in this language; `path` is the page's place in the
    /// English site, e.g. `hilfe/Help/page/home/index.html`.
    pub fn site_url(self, path: &str) -> String {
        // WHY: the English site is the root, the German one is the same tree under `de/`
        let prefix = match self {
            Lang::De => "de/",
            // WHY: the website has no Portuguese or Chinese pages; the English ones are the nearest
            Lang::En | Lang::PtBr | Lang::Zh => "",
        };
        format!("https://freegroup.github.io/CncCraft/{prefix}{path}")
    }

    pub fn apply(self) {
        rust_i18n::set_locale(self.code());
    }
}

/// A text that is translated when it is shown, not when it is made: it lives in tables and
/// structs as the German original and always reads in the language in use at that moment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tr(&'static str);

impl Tr {
    pub const fn new(key: &'static str) -> Tr {
        Tr(key)
    }

    /// The German original, which is also the key.
    pub const fn key(self) -> &'static str {
        self.0
    }

    pub fn get(self) -> String {
        rust_i18n::t!(self.0).into_owned()
    }
}

impl std::fmt::Display for Tr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.get())
    }
}

impl From<Tr> for String {
    fn from(t: Tr) -> String {
        t.get()
    }
}

impl From<Tr> for egui::WidgetText {
    fn from(t: Tr) -> egui::WidgetText {
        t.get().into()
    }
}

pub use cnc_core::issues::calc_message;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_help_opens_in_the_language_of_the_interface() {
        let page = "hilfe/Help/page/home/index.html";
        assert_eq!(Lang::De.site_url(page), "https://freegroup.github.io/CncCraft/de/hilfe/Help/page/home/index.html");
        assert_eq!(Lang::En.site_url(page), "https://freegroup.github.io/CncCraft/hilfe/Help/page/home/index.html");
        assert_eq!(Lang::PtBr.site_url(page), "https://freegroup.github.io/CncCraft/hilfe/Help/page/home/index.html");
        assert_eq!(Lang::Zh.site_url(page), "https://freegroup.github.io/CncCraft/hilfe/Help/page/home/index.html");
    }

    #[test]
    fn the_system_language_is_taken_when_it_is_ours_else_english() {
        assert_eq!(Lang::of_locale(Some("de-AT")), Lang::De);
        assert_eq!(Lang::of_locale(Some("en_US")), Lang::En);
        assert_eq!(Lang::of_locale(Some("fr-FR")), Lang::En);
        assert_eq!(Lang::of_locale(None), Lang::En);
        assert_eq!(Lang::of_locale(Some("pt-BR")), Lang::PtBr);
        assert_eq!(Lang::of_locale(Some("pt_BR.UTF-8")), Lang::PtBr);
        assert_eq!(Lang::of_locale(Some("pt")), Lang::PtBr);
        assert_eq!(Lang::of_locale(Some("zh-CN")), Lang::Zh);
        assert_eq!(Lang::of_locale(Some("zh_Hans_CN")), Lang::Zh);
        assert_eq!(Lang::of_locale(Some("zh-SG")), Lang::Zh);
        assert_eq!(Lang::of_locale(Some("zh")), Lang::Zh);
        assert_eq!(Lang::of_locale(Some("zh-TW")), Lang::En);
        assert_eq!(Lang::of_locale(Some("zh-Hant-HK")), Lang::En);
    }

    #[test]
    fn a_language_is_found_again_by_its_code() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_code(lang.code()), Some(lang));
        }
    }

    /// The translations in locales/<code>.json, without `_version`.
    fn translations(code: &str) -> serde_json::Map<String, serde_json::Value> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("locales/{code}.json"));
        let mut json: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        json.remove("_version");
        json
    }

    /// The `%{name}` placeholders of a text, sorted.
    fn placeholders(text: &str) -> Vec<&str> {
        let mut out: Vec<&str> = text.match_indices("%{").filter_map(|(at, _)| text[at..].find('}').map(|end| &text[at..at + end + 1])).collect();
        out.sort();
        out
    }

    #[test]
    fn every_translation_has_every_text_english_has_with_the_same_placeholders() {
        let english = translations("en");
        for code in ["pt-BR", "zh-CN"] {
            let translated = translations(code);
            let mut wrong: Vec<String> = english
                .keys()
                .filter_map(|key| match translated.get(key).and_then(|v| v.as_str()) {
                    None => Some(format!("missing: {key:?}")),
                    Some(text) if placeholders(text) != placeholders(key) => Some(format!("placeholders: {key:?} -> {text:?}")),
                    Some(text) if key.ends_with('\n') != text.ends_with('\n') => Some(format!("line end: {key:?} -> {text:?}")),
                    _ => None,
                })
                .chain(translated.keys().filter(|key| !english.contains_key(*key)).map(|key| format!("unexpected: {key:?}")))
                .collect();
            wrong.sort();
            assert!(wrong.is_empty(), "{} {code} texts wrong:\n{}", wrong.len(), wrong.join("\n"));
        }
    }

    #[test]
    fn no_translation_file_has_a_text_twice() {
        // WHY line by line: a JSON map keeps only the last of two equal keys, so the earlier
        // translation is silently lost; the files hold one text per line
        for code in ["en", "pt-BR", "zh-CN"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("locales/{code}.json"));
            let mut seen = std::collections::HashSet::new();
            let mut twice = vec![];
            for line in std::fs::read_to_string(path).unwrap().lines().filter(|l| l.starts_with(" \"")) {
                let entry: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&format!("{{{}}}", line.trim_end_matches(','))).unwrap();
                for key in entry.keys() {
                    if !seen.insert(key.clone()) {
                        twice.push(key.clone());
                    }
                }
            }
            assert!(twice.is_empty(), "{code}.json has these texts twice: {twice:?}");
        }
    }

    /// The keys of locales/en.json.
    fn english() -> std::collections::HashSet<String> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("locales/en.json");
        let json: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        json.keys().cloned().collect()
    }

    /// Every `.rs` file under `dir`.
    fn rust_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                rust_files(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }

    /// The string literal at the start of `rest` (after its opening quote), unescaped, or None
    /// when it doesn't end.
    fn literal(rest: &str) -> Option<String> {
        let mut out = String::new();
        let mut chars = rest.chars();
        while let Some(c) = chars.next() {
            match c {
                '"' => return Some(out),
                '\\' => match chars.next()? {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'u' => {
                        let hex: String = chars.by_ref().skip(1).take_while(|&c| c != '}').collect();
                        out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                    }
                    '\n' => {
                        // a backslash at the end of a line: the line break and the next line's indent go
                        let rest: String = chars.collect();
                        return literal(rest.trim_start()).map(|tail| out + &tail);
                    }
                    other => out.push(other),
                },
                c => out.push(c),
            }
        }
        None
    }

    /// The German texts given to `t!` and `tr!` as literals in one source file.
    fn keys_in(source: &str) -> Vec<String> {
        let mut keys = Vec::new();
        for (at, _) in source.match_indices("!(\"") {
            // WHY by the name before the `!`: `t!(` and `tr!(` only, not a macro whose name ends in
            // t (`assert!`, `print!` …); searching for `t!("` never found `tr!("` at all
            let name_start = source[..at].rfind(|c: char| !(c.is_alphanumeric() || c == '_')).map_or(0, |n| n + 1);
            let named = matches!(&source[name_start..at], "t" | "tr");
            let line = &source[source[..at].rfind('\n').map_or(0, |n| n + 1)..at];
            if named && !line.trim_start().starts_with("//") {
                keys.extend(literal(&source[at + 3..]));
            }
        }
        keys
    }

    #[test]
    fn every_text_of_the_program_has_an_english_translation() {
        let english = english();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files = Vec::new();
        rust_files(&root.join("src"), &mut files);
        for krate in std::fs::read_dir(root.join("crates")).unwrap().flatten() {
            if krate.path().join("src").is_dir() {
                rust_files(&krate.path().join("src"), &mut files);
            }
        }
        let mut missing: Vec<String> = files
            .iter()
            .flat_map(|f| keys_in(&std::fs::read_to_string(f).unwrap()).into_iter().map(move |k| (f, k)))
            .filter(|(_, k)| !english.contains(k))
            .map(|(f, k)| format!("{}: {k:?}", f.strip_prefix(root).unwrap().display()))
            .collect();
        missing.sort();
        missing.dedup();
        assert!(missing.is_empty(), "{} texts without an English translation:\n{}", missing.len(), missing.join("\n"));
    }

    #[test]
    fn every_plugin_that_comes_with_the_program_or_the_gallery_reads_in_english() {
        let english = english();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("crates/cnc-plugins");
        let mut missing = Vec::new();
        for dir in ["plugins", "gallery"] {
            let mut files: Vec<_> = std::fs::read_dir(root.join(dir)).unwrap().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "js")).collect();
            files.sort();
            for file in files {
                let name = file.file_name().unwrap().to_string_lossy().into_owned();
                let plugin = cnc_plugins::Plugin::load(&std::fs::read_to_string(&file).unwrap()).unwrap();
                let mut texts = vec![plugin.name.clone(), plugin.help.clone()];
                for p in &plugin.params {
                    texts.extend([p.label.clone(), p.help.clone()]);
                    texts.extend(p.options.iter().map(|(_, shown)| shown.clone()));
                }
                missing.extend(texts.into_iter().filter(|t| !t.is_empty() && !english.contains(t)).map(|t| format!("{dir}/{name}: {t:?}")));
            }
        }
        missing.dedup();
        assert!(missing.is_empty(), "{} plugin texts without an English translation:\n{}", missing.len(), missing.join("\n"));
    }
}
