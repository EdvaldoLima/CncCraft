//! The fonts a [`Text`](crate::Text) can be set in: the one built into the program and the fonts
//! installed on this computer (TrueType and OpenType, single files and collections).
//!
//! A text names its font by the font's full name ("Helvetica Neue Bold"); the empty name is the
//! built-in font. The installed fonts are found once: each file is mapped into memory, so only the
//! parts looked at are read — names, character map, and the outlines of A–Z and a–z, which a font
//! must draw to be offered at all (see [`faces_in`]). The letters of a font in use are loaded once
//! and kept; a font that is named but not available here is replaced by the built-in one, so a
//! project from another computer still opens and shows its texts.
//!
//! The fonts are looked for where the system keeps them: on macOS in the system, library and user
//! font folders; on Windows in the Windows font folder and the user's own (fonts installed without
//! administrator rights); on Linux in the shared and the user's font folders.

use std::collections::HashMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

/// The name the built-in font is shown under.
pub const BUILT_IN: &str = "Ubuntu Light";

/// One installed font face.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontInfo {
    /// The full name, e.g. "Helvetica Neue Bold" — what a text stores.
    pub name: String,
    /// The family, e.g. "Helvetica Neue".
    pub family: String,
    /// The style within the family, e.g. "Bold".
    pub style: String,
    /// How heavy the letters are: 100 (thin) … 400 (regular) … 700 (bold) … 900 (black).
    pub weight: u16,
    /// Slanted (italic or oblique).
    pub italic: bool,
    /// The file, and the face's number in it (a collection holds several).
    pub path: PathBuf,
    pub index: u32,
}

impl FontInfo {
    /// Bold or heavier.
    pub fn is_bold(&self) -> bool {
        self.weight >= BOLD_FROM
    }
}

/// From this weight on a face counts as bold (semibold and up).
const BOLD_FROM: u16 = 600;

/// The faces of one font family — regular, bold, italic … — sorted upright first, then by weight.
#[derive(Debug)]
pub struct Family {
    pub name: String,
    pub faces: Vec<&'static FontInfo>,
}

impl Family {
    /// The face closest to `weight` among those slanted as `italic` (or among all when there are
    /// none): what keeps a text's look when its family changes.
    pub fn closest(&self, weight: u16, italic: bool) -> &'static FontInfo {
        let slanted: Vec<&'static FontInfo> = self.faces.iter().copied().filter(|f| f.italic == italic).collect();
        let pool = if slanted.is_empty() { &self.faces } else { &slanted };
        pool.iter().copied().min_by_key(|f| f.weight.abs_diff(weight)).expect("a family has a face")
    }

    /// The upright face closest to regular weight: the family's face for showing it.
    pub fn regular(&self) -> &'static FontInfo {
        self.closest(REGULAR, false)
    }
}

const REGULAR: u16 = 400;

/// Every installed font with outlines, sorted by name; found on the first call (later calls return
/// the same list).
pub fn installed() -> &'static [FontInfo] {
    static LIST: OnceLock<Vec<FontInfo>> = OnceLock::new();
    LIST.get_or_init(|| scan(&font_dirs()))
}

/// The installed fonts grouped into families, sorted by family name.
pub fn families() -> &'static [Family] {
    static LIST: OnceLock<Vec<Family>> = OnceLock::new();
    LIST.get_or_init(|| {
        let mut by_name: Vec<Family> = Vec::new();
        for f in installed() {
            match by_name.iter_mut().find(|fam| fam.name == f.family) {
                Some(fam) => fam.faces.push(f),
                None => by_name.push(Family { name: f.family.clone(), faces: vec![f] }),
            }
        }
        for fam in &mut by_name {
            fam.faces.sort_by(|a, b| (a.italic, a.weight, &a.style).cmp(&(b.italic, b.weight, &b.style)));
        }
        by_name.sort_by_key(|fam| fam.name.to_lowercase());
        by_name
    })
}

/// The installed font named `name`.
pub fn find(name: &str) -> Option<&'static FontInfo> {
    installed().iter().find(|f| f.name == name)
}

/// The family the installed font `name` belongs to.
pub fn family_of(name: &str) -> Option<&'static Family> {
    let family = &find(name)?.family;
    families().iter().find(|fam| &fam.name == family)
}

/// The font meant by `name` — a full font name ("Arial Bold") or a family ("Arial", any case) — in
/// bold and/or italic if asked and the family has it; the empty name or [`BUILT_IN`] is the built-in
/// font (""). `None` when no such font is installed.
pub fn resolve(name: &str, bold: bool, italic: bool) -> Option<String> {
    let name = name.trim();
    if name.is_empty() || name.eq_ignore_ascii_case(BUILT_IN) {
        return Some(String::new());
    }
    // a single-line font has its one style only
    if let Some(single) = crate::single_line::all().iter().find(|f| f.name.eq_ignore_ascii_case(name)) {
        return Some(single.name.clone());
    }
    let fam = match find(name) {
        Some(f) if !bold && !italic => return Some(f.name.clone()),
        Some(f) => family_of(&f.name)?,
        None => families().iter().find(|fam| fam.name.eq_ignore_ascii_case(name))?,
    };
    Some(fam.closest(if bold { 700 } else { REGULAR }, italic).name.clone())
}

/// The font of `name`'s family with bold switched `on` or off, keeping italic — `None` when the
/// family has no such face (the built-in font has only its one).
pub fn with_bold(name: &str, on: bool) -> Option<&'static str> {
    let me = find(name)?;
    let (target, fits): (u16, fn(&FontInfo) -> bool) = if on { (700, |f| f.is_bold()) } else { (REGULAR, |f| !f.is_bold()) };
    family_of(name)?.faces.iter().filter(|f| f.italic == me.italic && fits(f)).min_by_key(|f| f.weight.abs_diff(target)).map(|f| f.name.as_str())
}

/// The font of `name`'s family with italic switched `on` or off, keeping the weight as near as
/// there is — `None` when the family has no such face.
pub fn with_italic(name: &str, on: bool) -> Option<&'static str> {
    let me = find(name)?;
    family_of(name)?.faces.iter().filter(|f| f.italic == on).min_by_key(|f| f.weight.abs_diff(me.weight)).map(|f| f.name.as_str())
}

/// Whether the font `name` can be used here: the built-in ones (the empty name, the single-line
/// fonts) always can.
pub fn is_available(name: &str) -> bool {
    name.is_empty() || crate::single_line::find(name).is_some() || find(name).is_some()
}

/// Run `f` on the font named `name`, loading and keeping it on first use. The built-in font stands
/// in for the empty name and for a font that is not installed (or cannot be read).
pub fn with_face<R>(name: &str, f: impl FnOnce(&ttf_parser::Face) -> R) -> R {
    let data = if name.is_empty() { None } else { kept(name) };
    with_data(data.as_deref().map(Vec::as_slice), name, f)
}

/// As [`with_face`], but a font not already kept is read for this call only and then let go — for
/// looking through many fonts (previews) without holding all of them in memory.
pub fn with_face_once<R>(name: &str, f: impl FnOnce(&ttf_parser::Face) -> R) -> R {
    if name.is_empty() {
        return with_data(None, name, f);
    }
    let held = cache().lock().ok().and_then(|c| c.get(name).cloned());
    let data = held.or_else(|| find(name).and_then(|info| std::fs::read(&info.path).ok()).map(Arc::new));
    with_data(data.as_deref().map(Vec::as_slice), name, f)
}

fn with_data<R>(data: Option<&[u8]>, name: &str, f: impl FnOnce(&ttf_parser::Face) -> R) -> R {
    let index = find_index(name);
    if let Some(face) = data.and_then(|d| ttf_parser::Face::parse(d, index).ok()) {
        return f(&face);
    }
    let face = ttf_parser::Face::parse(epaint_default_fonts::UBUNTU_LIGHT, 0).expect("the built-in font parses");
    f(&face)
}

/// The face number of the installed font `name` in its file (0 when it isn't one).
fn find_index(name: &str) -> u32 {
    if name.is_empty() {
        return 0;
    }
    find(name).map_or(0, |f| f.index)
}

/// The fonts in use, by name, loaded once.
fn cache() -> &'static Mutex<HashMap<String, Arc<Vec<u8>>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<Vec<u8>>>>> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}

/// The file contents of the installed font `name`, loaded on first use and kept.
fn kept(name: &str) -> Option<Arc<Vec<u8>>> {
    if let Some(d) = cache().lock().ok()?.get(name) {
        return Some(d.clone());
    }
    let data = Arc::new(std::fs::read(&find(name)?.path).ok()?);
    cache().lock().ok()?.insert(name.to_string(), data.clone());
    Some(data)
}

/// Where this computer keeps its fonts.
fn font_dirs() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut dirs = Vec::new();
    if cfg!(target_os = "macos") {
        dirs.extend([PathBuf::from("/System/Library/Fonts"), PathBuf::from("/Library/Fonts")]);
        dirs.extend(home.map(|h| h.join("Library/Fonts")));
    } else if cfg!(windows) {
        let windir = std::env::var_os("WINDIR").map_or(PathBuf::from("C:\\Windows"), PathBuf::from);
        dirs.push(windir.join("Fonts"));
        dirs.extend(std::env::var_os("LOCALAPPDATA").map(|l| PathBuf::from(l).join("Microsoft\\Windows\\Fonts")));
    } else {
        dirs.extend([PathBuf::from("/usr/share/fonts"), PathBuf::from("/usr/local/share/fonts")]);
        if let Some(h) = home {
            dirs.extend([h.join(".local/share/fonts"), h.join(".fonts")]);
        }
    }
    dirs
}

/// The fonts in `dirs` (and below), sorted by name, each name once.
fn scan(dirs: &[PathBuf]) -> Vec<FontInfo> {
    let mut files = Vec::new();
    for d in dirs {
        font_files(d, 0, &mut files);
    }
    let mut fonts: Vec<FontInfo> = files.iter().flat_map(|p| faces_in(p).unwrap_or_default()).collect();
    fonts.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.path.cmp(&b.path)));
    fonts.dedup_by(|a, b| a.name == b.name);
    fonts
}

/// The font files in `dir`, searched to a few folders deep.
fn font_files(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            if depth < 6 {
                font_files(&p, depth + 1, out);
            }
        } else if p.extension().and_then(|x| x.to_str()).is_some_and(|x| matches!(x.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc" | "otc")) {
            out.push(p);
        }
    }
}

/// The usable faces in one font file. The file is mapped into memory rather than read, so only the
/// parts looked at — names, character map, the outlines of the letter test — are loaded from disk.
///
/// A face is only listed when it can really draw lettering: it must give an outline for every
/// letter A–Z and a–z ([`draws_latin`]). That leaves out what would show nothing or a different
/// font: symbol and dingbat fonts (Wingdings, Webdings), maths and ornament fonts, fonts for other
/// scripts without Latin letters (Arabic, Devanagari …), bitmap-only fonts such as colour emoji, and
/// system fonts whose outlines are not given out (macOS "System Font").
fn faces_in(path: &Path) -> Option<Vec<FontInfo>> {
    let file = File::open(path).ok()?;
    // SAFETY: the font file is only read; a font replaced on disk while it is being looked at at
    // worst gives a face that fails to parse, which is then left out
    let map = unsafe { memmap2::Mmap::map(&file) }.ok()?;
    let count = ttf_parser::fonts_in_collection(&map).unwrap_or(1);
    let mut faces = Vec::new();
    for index in 0..count {
        let Ok(face) = ttf_parser::Face::parse(&map, index) else { continue };
        let Some(info) = describe(&face, path, index) else { continue };
        // a hidden system font (".SF NS …") is not for choosing
        if info.family.starts_with('.') || !draws_latin(&face) {
            continue;
        }
        faces.push(info);
    }
    Some(faces)
}

/// The names, weight and slant of `face`; `None` when it has no readable family name.
fn describe(face: &ttf_parser::Face, path: &Path, index: u32) -> Option<FontInfo> {
    let pick = |id: u16| -> Option<String> {
        let mut found: Option<(u8, String)> = None;
        for n in face.names().into_iter().filter(|n| n.name_id == id) {
            let Some((rank, s)) = name_text(&n) else { continue };
            if !s.trim().is_empty() && found.as_ref().is_none_or(|(r, _)| rank < *r) {
                found = Some((rank, s));
            }
        }
        found.map(|(_, s)| s.trim().to_string())
    };
    let family = pick(ttf_parser::name_id::TYPOGRAPHIC_FAMILY).or_else(|| pick(ttf_parser::name_id::FAMILY))?;
    let style = pick(ttf_parser::name_id::TYPOGRAPHIC_SUBFAMILY).or_else(|| pick(ttf_parser::name_id::SUBFAMILY)).unwrap_or_else(|| "Regular".into());
    let name = pick(ttf_parser::name_id::FULL_NAME).unwrap_or_else(|| format!("{family} {style}"));
    // the weight from the OS/2 table (the style's name for a font without one); slanted when the
    // table says so or the style is called so — some faces ("Helvetica Neue Thin Italic") don't set
    // the flag
    let lower = style.to_lowercase();
    let weight = if face.tables().os2.is_some() {
        let w = face.weight().to_number();
        // a few old fonts count 1…9 instead of 100…900
        if (1..=9).contains(&w) { w * 100 } else { w.max(1) }
    } else if lower.contains("bold") {
        700
    } else {
        REGULAR
    };
    let italic = face.is_italic() || face.is_oblique() || lower.contains("italic") || lower.contains("oblique");
    Some(FontInfo { name, family, style, weight, italic, path: path.to_path_buf(), index })
}

/// A name record's text and how good a choice it is (lower is better): English (Windows, US) first,
/// then any Unicode name, then the old Macintosh English name (Mac Roman), then other languages.
/// Older Apple fonts — Helvetica, Menlo, Times, Courier — carry their names only the Macintosh way.
fn name_text(n: &ttf_parser::name::Name) -> Option<(u8, String)> {
    use ttf_parser::PlatformId;
    match n.platform_id {
        PlatformId::Windows => Some((if n.language_id == 0x0409 { 0 } else { 3 }, n.to_string()?)),
        PlatformId::Unicode => Some((1, n.to_string()?)),
        // Roman script, English
        PlatformId::Macintosh if n.encoding_id == 0 && n.language_id == 0 => Some((2, mac_roman(n.name))),
        _ => None,
    }
}

/// Text in the old Macintosh character set (Mac Roman): ASCII below 128, its own table above.
fn mac_roman(bytes: &[u8]) -> String {
    const HIGH: &str = "ÄÅÇÉÑÖÜáàâäãåçéèêëíìîïñóòôöõúùûü†°¢£§•¶ß®©™´¨≠ÆØ∞±≤≥¥µ∂∑∏π∫ªºΩæø¿¡¬√ƒ≈∆«»…\u{A0}ÀÃÕŒœ–—“”‘’÷◊ÿŸ⁄€‹›ﬁﬂ‡·‚„‰ÂÊÁËÈÍÎÏÌÓÔ\u{F8FF}ÒÚÛÙıˆ˜¯˘˙˚¸˝˛ˇ";
    bytes.iter().map(|&b| if b < 0x80 { b as char } else { HIGH.chars().nth((b - 0x80) as usize).unwrap_or('?') }).collect()
}

/// Whether `face` gives an outline for every letter A–Z and a–z — the test a font must pass to be
/// offered for lettering.
fn draws_latin(face: &ttf_parser::Face) -> bool {
    /// Notes whether an outline drew anything at all.
    struct Drawn(bool);
    impl ttf_parser::OutlineBuilder for Drawn {
        fn move_to(&mut self, _: f32, _: f32) {}
        fn line_to(&mut self, _: f32, _: f32) {
            self.0 = true;
        }
        fn quad_to(&mut self, _: f32, _: f32, _: f32, _: f32) {
            self.0 = true;
        }
        fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {
            self.0 = true;
        }
        fn close(&mut self) {}
    }
    ('A'..='Z').chain('a'..='z').all(|c| {
        face.glyph_index(c).is_some_and(|g| {
            let mut drawn = Drawn(false);
            face.outline_glyph(g, &mut drawn).is_some() && drawn.0
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_font_stands_in_for_an_empty_or_unknown_name() {
        let glyphs = |name: &str| with_face(name, |f| f.number_of_glyphs());
        let built_in = glyphs("");
        assert!(built_in > 0);
        assert!(is_available(""), "the built-in font is always there");
        assert!(!is_available("No Such Font 4711"));
        assert_eq!(glyphs("No Such Font 4711"), built_in, "an unknown font falls back to the built-in one");
    }

    #[test]
    fn bold_and_italic_switch_within_the_family() {
        assert_eq!(with_bold("", true), None, "the built-in font has no bold face");
        // any family here with a regular, a bold and an italic face (the list depends on the computer)
        let Some(fam) = families().iter().find(|f| {
            let r = f.regular();
            !r.is_bold() && !r.italic && f.faces.iter().any(|x| x.is_bold() && !x.italic) && f.faces.iter().any(|x| x.italic && !x.is_bold())
        }) else {
            return;
        };
        let regular = fam.regular().name.as_str();
        let bold = with_bold(regular, true).expect("the family has a bold face");
        assert!(find(bold).unwrap().is_bold() && !find(bold).unwrap().italic, "{bold}: bold, still upright");
        let italic = with_italic(regular, true).expect("the family has an italic face");
        assert!(find(italic).unwrap().italic && !find(italic).unwrap().is_bold(), "{italic}: italic, not bold");
        let back = with_bold(bold, false).unwrap();
        assert!(!find(back).unwrap().is_bold() && find(back).unwrap().family == fam.name, "{back}: bold off again, same family");
        // a family name with bold resolves to the same bold face
        assert_eq!(resolve(&fam.name.to_uppercase(), true, false).as_deref(), Some(bold));
    }

    #[test]
    fn old_macintosh_names_are_read() {
        let all: Vec<u8> = (0x80..=0xFF).collect();
        let s: Vec<char> = mac_roman(&all).chars().collect();
        assert_eq!(s.len(), 128, "one character per byte");
        assert_eq!((s[0x00], s[0x27], s[0x4A], s[0x5B], s[0x70], s[0x7F]), ('Ä', 'ß', '\u{A0}', '€', '\u{F8FF}', 'ˇ'));
        assert_eq!(mac_roman(b"Helvetica"), "Helvetica");
    }

    #[test]
    fn every_listed_font_draws_latin_letters() {
        // the list offers only fonts that really draw lettering: each letter has an outline
        for f in installed() {
            let ok = with_face_once(&f.name, |face| draws_latin(face));
            assert!(ok, "{} is listed but cannot draw A–Z a–z", f.name);
        }
    }

    #[test]
    fn a_name_resolves_to_the_built_in_font_or_an_installed_one() {
        assert_eq!(resolve("", false, false).as_deref(), Some(""));
        assert_eq!(resolve(BUILT_IN, true, false).as_deref(), Some(""), "the built-in font, bold or not");
        assert_eq!(resolve("No Such Font 4711", false, false), None);
        if let Some(f) = installed().first() {
            assert_eq!(resolve(&f.name, false, false).as_deref(), Some(f.name.as_str()), "a full name is itself");
        }
    }

    #[test]
    fn an_installed_font_is_listed_by_its_names_and_can_be_used() {
        // the list depends on the computer: check what is there, never require a particular font
        for f in installed().iter().take(20) {
            assert!(!f.name.is_empty() && !f.family.is_empty(), "{f:?}");
            assert!(with_face_once(&f.name, |face| face.number_of_glyphs()) > 0, "{} opens", f.name);
        }
        let names: Vec<&str> = installed().iter().map(|f| f.name.as_str()).collect();
        let mut sorted = names.clone();
        sorted.sort_by_key(|n| n.to_lowercase());
        assert_eq!(names, sorted, "sorted by name");
    }
}
