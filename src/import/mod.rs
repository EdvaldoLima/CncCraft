//! Importing drawings from files of other programs. Every format has its own file in this folder
//! with a `read` function that turns the file's bytes into shapes; `FORMATS` lists them, so a new
//! format is one new file and one line there. Plain logic without a window, so it can be tested.

pub mod dxf;
mod svg;

use shape_edit::Shape;
use std::path::Path;

/// What reading a file brought in.
// WHY the version, unit and skipped kinds are kept unread: the readers' tests check them, and they
// are what a notice about the import would tell, should one be wanted again (#10)
#[derive(Debug)]
#[cfg_attr(not(test), allow(dead_code))]
pub struct Import {
    /// The shapes, in millimetres, as they lie in the file.
    pub shapes: Vec<Shape>,
    /// The version of the program that wrote the file ("R12", "2018" …); empty if the format has none.
    pub version: String,
    /// The drawing unit the file named (the shapes are converted to millimetres already).
    pub unit: &'static str,
    /// Kinds of things that were left out, with how many of each.
    pub skipped: Vec<(String, usize)>,
    /// The layer of each shape (same order as `shapes`); empty for a format without layers.
    pub layers: Vec<String>,
}

/// A file format that can be imported.
pub struct Format {
    /// Short name, kept on every shape that came from such a file.
    pub name: &'static str,
    /// What the file dialog calls it.
    pub description: &'static str,
    pub extensions: &'static [&'static str],
    pub read: fn(&[u8]) -> Result<Import, String>,
    /// Whether its drawing is made to fit the view when it comes in: a picture to be milled at any
    /// size (SVG), not a drawing of true sizes (DXF).
    pub fits_view: bool,
}

pub const FORMATS: &[Format] = &[
    Format { name: "DXF", description: "DXF-Zeichnung (R12, R14 und neuer)", extensions: &["dxf"], read: dxf::read, fits_view: false },
    Format { name: "SVG", description: "SVG-Zeichnung", extensions: &["svg", "svgz"], read: svg::read, fits_view: true },
];

/// The format a file name belongs to, by its extension.
pub fn format_of(path: &Path) -> Option<&'static Format> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    FORMATS.iter().find(|f| f.extensions.contains(&ext.as_str()))
}

/// Read a file with the reader of its format; a DXF as `dxf` says (its unit, the layers left out).
pub fn read_file_with(path: &Path, dxf: &dxf::Options) -> Result<(&'static Format, Import), String> {
    let format = format_of(path).ok_or_else(|| t!("Dieses Dateiformat kann nicht importiert werden.").to_string())?;
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let imp = if format.name == "DXF" { dxf::read_with(&bytes, dxf)? } else { (format.read)(&bytes)? };
    Ok((format, imp))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_format_comes_from_the_extension() {
        assert_eq!(format_of(Path::new("/tmp/Teil.DXF")).map(|f| f.name), Some("DXF"));
        assert_eq!(format_of(Path::new("/tmp/Teil.SVG")).map(|f| f.name), Some("SVG"));
        assert!(format_of(Path::new("/tmp/teil.ai")).is_none());
        assert!(format_of(Path::new("/tmp/ohne")).is_none());
    }

    #[test]
    fn a_missing_file_is_an_error() {
        assert!(read_file_with(Path::new("/nicht/da/teil.dxf"), &dxf::Options::default()).is_err());
    }
}
