//! The plugins of the gallery on the website (`gallery/`): each one loads, and draws with its
//! defaults, with every number field at its least and its most, and with every choice and switch,
//! in the same engine as the program.

use cnc_plugins::{Kind, Plugin, Value, Values};
use std::path::Path;

/// The board the formulas in the defaults see (`platte_d` …).
fn board() -> shape_edit::Resolved {
    shape_edit::Variables::default().resolve(&[("platte_b", 300.0), ("platte_l", 200.0), ("platte_d", 18.0)])
}

/// Every set of values to try: the defaults, and each field changed on its own.
fn tries(plugin: &Plugin) -> Vec<(String, Values)> {
    let mut out = vec![("defaults".to_string(), Values::new())];
    for p in &plugin.params {
        let mut one = |what: String, value: Value| out.push((format!("{} {what}", p.id), Values::from([(p.id.clone(), value)])));
        match p.kind {
            k if k.is_number() => {
                for (what, bound) in [("least", p.min), ("most", p.max)] {
                    if let Some(n) = bound {
                        one(what.into(), Value::Number(n));
                    }
                }
            }
            Kind::Bool => {
                one("on".into(), Value::Bool(true));
                one("off".into(), Value::Bool(false));
            }
            Kind::Choice => {
                for (key, _) in &p.options {
                    one(key.clone(), Value::Text(key.clone()));
                }
            }
            _ => {}
        }
    }
    out
}

#[test]
fn every_plugin_of_the_gallery_draws_whatever_it_is_given() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("gallery");
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "js")).collect();
    files.sort();
    assert!(files.len() >= 20, "the gallery has {} plugins", files.len());
    let board = board();
    for file in files {
        let name = file.file_name().unwrap().to_string_lossy().into_owned();
        let plugin = Plugin::load(&std::fs::read_to_string(&file).unwrap()).unwrap_or_else(|e| panic!("{name}: {}", e.message));
        assert!(!plugin.help.is_empty(), "{name}: a help text for the gallery");
        for (what, values) in tries(&plugin) {
            let worked = plugin.worked_out(&values, &board).unwrap_or_else(|e| panic!("{name} ({what}): {}", e.message));
            let outlines = plugin.draw(&worked).unwrap_or_else(|e| panic!("{name} ({what}): {}", e.message));
            assert!(!outlines.is_empty(), "{name} ({what}): draws nothing");
            for o in &outlines {
                assert!(o.points.iter().all(|v| v.pos[0].is_finite() && v.pos[1].is_finite()), "{name} ({what}): {} has a point that is no number", o.name);
            }
        }
    }
}

#[test]
fn the_hexagon_is_as_wide_across_its_flats_as_asked() {
    // #117: a polygon by its width across flats, e.g. to hold a nut
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("gallery").join("sechskant.js");
    let plugin = Plugin::load(&std::fs::read_to_string(file).unwrap()).unwrap();
    let values = Values::from([("sw".to_string(), Value::Number(13.0)), ("hole".to_string(), Value::Number(8.4))]);
    let outlines = plugin.draw(&plugin.worked_out(&values, &board()).unwrap()).unwrap();
    let ys: Vec<f64> = outlines[0].points.iter().map(|v| v.pos[1]).collect();
    let across = ys.iter().cloned().fold(f64::MIN, f64::max) - ys.iter().cloned().fold(f64::MAX, f64::min);
    assert!((across - 13.0).abs() < 1e-9, "flat to flat {across}");
    assert_eq!(outlines[0].points.len(), 6);
    assert_eq!(outlines.len(), 2, "with the bolt hole");
    let plain = plugin.draw(&plugin.worked_out(&Values::from([("hole".to_string(), Value::Number(0.0))]), &board()).unwrap()).unwrap();
    assert_eq!(plain.len(), 1, "a bore of 0 is no hole");
}
