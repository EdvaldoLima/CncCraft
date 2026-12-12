//! "Kontur scannen": an object's outline from the camera (a tool for a shadow board, say). It lies on the
//! printed calibration sheet ([`cnc_vision::sheet`]) under a camera looking down on it. Three
//! steps, each with only its own controls: what it is for and how it goes; the live picture of the
//! sheet seen straight from above with the outline found on it (the camera, the threshold), where
//! "Weiter" holds a still (the mean of a few pictures, against the camera's noise); and on the
//! still the outline made clean (area, smoothing, turn, simplifying; edges set straight with a left
//! click, holes taken out with a right one) and saved.
//!
//! This module is the window and what it needs ([`ScanWindow`]): it knows nothing of the drawing
//! and only says what the person asked for ([`Asked`]); the app puts the outline into the drawing.
//!
//! - [`worker`]: finds the sheet in the camera's pictures and draws it straight, on a thread of its own.
//! - [`window`]: the window, its settings and the outline traced.
//! - [`illustration`]: the drawing of how the camera is placed over the sheet.
//! - [`cameras`]: the camera chosen last for each set of cameras.
//! - [`preview`]: the picture with the outline, its holes and its size drawn over it.

mod cameras;
mod illustration;
mod preview;
mod shape;
mod window;
mod worker;

pub use cameras::CameraChoices;
pub use shape::Ring;
pub use window::{Asked, ScanWindow, Taken};
