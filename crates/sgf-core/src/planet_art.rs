//! How a planet's ring and atmosphere are drawn about its disc, for the system view and for the
//! pictures baked from the install, so that a planet looks the same in both. Lengths are in
//! radii of the disc.

/// The outer edge of the game's ring mesh, and the ring's half width on screen.
pub const RING_MAJOR: f64 = 2.12;
/// The ring's half height as a share of its half width: seen from well above, as the game shows
/// it.
pub const RING_FLATTENING: f64 = 0.75;
/// The ring's inner edge as a share of its outer one: the game's mesh starts at 1.39 radii.
pub const RING_INNER: f64 = 1.39 / 2.12;
/// The ring's turn on screen, in radians.
pub const RING_TILT: f64 = -0.08;

/// How far past the limb the atmosphere reaches for each unit of the class's `atmosphere_width`.
pub const HAZE_WIDTH: f64 = 0.3;
/// How strong the light it adds at the limb is for each unit of `atmosphere_intensity`.
pub const HAZE_ALPHA: f64 = 0.45;
/// The circles it fades out over.
pub const HAZE_STEPS: u32 = 12;
/// How far inside the limb it starts, as a share of its reach, so that the limb has no edge.
pub const HAZE_INSET: f64 = 0.25;
