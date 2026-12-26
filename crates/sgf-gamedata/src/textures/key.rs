//! The texture key grammar: parsing and formatting `TextureKey`.

use std::fmt;
use std::str::FromStr;

use super::{NO_CULTURE, TextureError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextureKey {
    StarClass {
        icon: String,
    },
    /// Deposit art under `gfx/interface/icons/deposits/`, `.dds` left off; at most one
    /// folder deep (`unused/d_strategic_resources`).
    Deposit {
        icon: String,
    },
    /// An icon under `gfx/interface/icons/`, named by its path (`planet_modifiers/pm_x.dds`).
    Icon {
        path: String,
    },
    Flag {
        category: String,
        file: String,
    },
    /// A flag icon as the game draws it on the map: its alpha in solid white.
    Symbol {
        category: String,
        file: String,
    },
    Sprite {
        name: String,
        frame: Option<u32>,
    },
    EmpireFlag {
        background: String,
        /// The emblem's category and file; `None` draws the background alone.
        icon: Option<(String, String)>,
        colours: [String; 4],
    },
    /// A planet class's surface map baked into a lit disc, that of its `model`-th numbered model
    /// counted from 1 as the entity's name counts them; the first without one
    /// (`planet_disc:<class>[:model<n>]`, then what [`Dress`] writes).
    PlanetDisc {
        class: String,
        model: Option<u16>,
        dress: Dress,
    },
    /// A planet class whose model is in pieces: its pieces' map baked as [`Self::PlanetDisc`]
    /// bakes a class's, then broken apart as `seed`, a planet's id, says.
    ShatteredDisc {
        class: String,
        seed: u32,
    },
    /// A planet model's surface map baked as [`Self::PlanetDisc`] bakes a class's, for a
    /// planet whose save names a model of its own.
    PlanetModel {
        entity: String,
        dress: Dress,
    },
    /// The landscape behind a planet in the planet view, its ground layers over its sky, `px`
    /// pixels wide and no wider than its sky.
    Landscape {
        landscape: String,
        px: Option<u32>,
    },
    /// The texture of the game's gas giant ring mesh.
    PlanetRing,
    /// A star planet class's sphere baked as the system view shows it.
    StarDisc {
        class: String,
    },
    /// A megastructure's or starbase's model in a graphical culture, by its entity name
    /// without the culture's prefix, turned `yaw` whole degrees about its up axis, seen from
    /// `tilt` whole degrees off straight down, and baked at most `px` pixels along its longer
    /// side (`model:<culture>:<entity>[:yaw<degrees>][:tilt<degrees>][:px<pixels>]`, the turn
    /// left out when it is 0, the tilt when it is the map's and the cap when there is none). A
    /// tilt of its own makes it a thumbnail, drawn brighter.
    Model {
        culture: String,
        entity: String,
        yaw: u16,
        /// From 1 to [`MAX_TILT`] degrees; `None` is the system map's own tilt.
        tilt: Option<u8>,
        px: Option<u32>,
    },
    /// A leader's or a species' trait's icon, its layers stacked and tinted, by the trait's key.
    LeaderTrait {
        trait_key: String,
    },
    /// The bar under the portrait of a leader of a tier, by what ends its file name: `none`,
    /// `renowned` or `paragon`.
    LeaderTier {
        name: String,
    },
    /// A portrait from `gfx/portraits/portraits`, or the first portrait of a portrait group,
    /// drawn front on: its `texture`-th character texture and the `clothes`-th and
    /// `attachment`-th textures its selectors offer, each counted from 0, at `px` pixels along
    /// its longer side
    /// (`portrait:<name>[:tex<i>][:clothes<i>][:attach<i>][:px<pixels>]`, each index left out
    /// when it is 0 and the size when it is the default).
    Portrait {
        name: String,
        texture: u16,
        clothes: u16,
        attachment: u16,
        px: Option<u32>,
    },
}

/// What a planet's disc is baked with (`[:ring][:haze:<class>][:px<pixels>]`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Dress {
    /// The game's ring about it.
    pub ring: bool,
    /// The atmosphere of this planet class about it; a class without one adds nothing.
    pub haze: Option<String>,
    /// The disc's side in pixels, and no more than its map can fill. With a ring or a haze the
    /// picture is as wide as a ring is, `RING_ART.major` times the disc.
    pub px: Option<u32>,
}

impl Dress {
    /// What the parts left of a key ask for; `None` for any other part.
    fn parse<'a>(mut parts: impl Iterator<Item = &'a str>) -> Option<Self> {
        let mut dress = Self::default();
        let mut next = parts.next();
        if next == Some("ring") {
            dress.ring = true;
            next = parts.next();
        }
        if next == Some("haze") {
            dress.haze = Some(component(parts.next()?)?);
            next = parts.next();
        }
        if let Some(px) = next {
            dress.px = Some(pixels(px)?);
        }
        parts.next().is_none().then_some(dress)
    }
}

impl fmt::Display for Dress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.ring {
            f.write_str(":ring")?;
        }
        if let Some(class) = &self.haze {
            write!(f, ":haze:{class}")?;
        }
        size(f, self.px)
    }
}

/// `:px<pixels>` for a key with a size of its own.
fn size(f: &mut fmt::Formatter<'_>, px: Option<u32>) -> fmt::Result {
    match px {
        Some(px) => write!(f, ":px{px}"),
        None => Ok(()),
    }
}

impl TextureKey {
    /// Deposit art by its icon name; `None` for a name the key grammar refuses.
    pub fn deposit(icon: &str) -> Option<Self> {
        relative_path(icon, 2).map(|icon| Self::Deposit { icon })
    }

    /// `entity`'s model as no empire owns it, unturned, at the map's tilt and with no size cap
    /// (`model:none:<entity>`); `None` for a name the key grammar refuses.
    pub fn bare_model(entity: &str) -> Option<Self> {
        component(entity).map(|entity| Self::Model {
            culture: NO_CULTURE.to_owned(),
            entity,
            yaw: 0,
            tilt: None,
            px: None,
        })
    }

    /// A leader's or a species' trait's finished icon; `None` for a key the key grammar refuses.
    pub fn leader_trait(key: &str) -> Option<Self> {
        component(key).map(|trait_key| Self::LeaderTrait { trait_key })
    }

    /// A leader tier's bar; `None` for a name the key grammar refuses.
    pub fn leader_tier(name: &str) -> Option<Self> {
        component(name).map(|name| Self::LeaderTier { name })
    }

    /// A portrait at its default size, wearing the `texture`-th, `clothes`-th and
    /// `attachment`-th of what it offers; `None` for a name or a number the key grammar refuses.
    pub fn portrait(name: &str, worn: [usize; 3]) -> Option<Self> {
        let [texture, clothes, attachment] = worn.map(|at| u16::try_from(at).ok());
        Some(Self::Portrait {
            name: component(name)?,
            texture: texture?,
            clothes: clothes?,
            attachment: attachment?,
            px: None,
        })
    }

    /// An icon by its `.dds` path under `gfx/interface/icons/`.
    pub fn icon(path: &str) -> Option<Self> {
        relative_path(path, usize::MAX)
            .filter(|p| p.ends_with(".dds"))
            .map(|path| Self::Icon { path })
    }

    /// A `GFX_` sprite, or one frame of it, counted from 1.
    pub fn sprite(name: &str, frame: Option<u32>) -> Option<Self> {
        if frame == Some(0) {
            return None;
        }
        component(name).map(|name| Self::Sprite { name, frame })
    }
}

impl FromStr for TextureKey {
    type Err = TextureError;

    fn from_str(s: &str) -> Result<Self, TextureError> {
        let bad = || TextureError::BadKey(s.to_owned());
        if s == "planet_ring" {
            return Ok(Self::PlanetRing);
        }
        let (kind, rest) = s.split_once(':').ok_or_else(bad)?;
        let key = match kind {
            "star_class" => Self::StarClass {
                icon: component(rest).ok_or_else(bad)?,
            },
            "deposit" => Self::Deposit {
                icon: relative_path(rest, 2).ok_or_else(bad)?,
            },
            "icon" => Self::Icon {
                path: relative_path(rest, usize::MAX)
                    .filter(|p| p.ends_with(".dds"))
                    .ok_or_else(bad)?,
            },
            "flag" => {
                let (category, file) = split_file(rest).ok_or_else(bad)?;
                Self::Flag { category, file }
            }
            "symbol" => {
                let (category, file) = split_file(rest).ok_or_else(bad)?;
                Self::Symbol { category, file }
            }
            "sprite" => {
                let (name, frame) = match rest.split_once('#') {
                    Some((name, frame)) => (name, Some(frame.parse().ok().filter(|f| *f >= 1))),
                    None => (rest, None),
                };
                Self::Sprite {
                    name: component(name).ok_or_else(bad)?,
                    frame: frame.map(|f| f.ok_or_else(bad)).transpose()?,
                }
            }
            "empire_flag" => {
                let mut parts = rest.splitn(3, ':');
                let background = parts.next().and_then(component).ok_or_else(bad)?;
                let icon = match parts.next().ok_or_else(bad)? {
                    "" => None,
                    icon => Some(split_file(icon).ok_or_else(bad)?),
                };
                let colours: Vec<String> = parts
                    .next()
                    .ok_or_else(bad)?
                    .split(',')
                    .map(|c| colour_name(c).ok_or_else(bad))
                    .collect::<Result<_, _>>()?;
                Self::EmpireFlag {
                    background,
                    icon,
                    colours: colours.try_into().map_err(|_| bad())?,
                }
            }
            "planet_disc" => {
                let mut parts = rest.split(':').peekable();
                let class = parts.next().and_then(component).ok_or_else(bad)?;
                let model = parts.peek().and_then(|part| index(part, "model"));
                if model.is_some() {
                    parts.next();
                }
                Self::PlanetDisc {
                    class,
                    model,
                    dress: Dress::parse(parts).ok_or_else(bad)?,
                }
            }
            "planet_disc_shattered" => {
                let (class, seed) = rest.rsplit_once(':').ok_or_else(bad)?;
                let digits = !seed.is_empty() && seed.bytes().all(|b| b.is_ascii_digit());
                Self::ShatteredDisc {
                    class: component(class).ok_or_else(bad)?,
                    seed: seed.parse().ok().filter(|_| digits).ok_or_else(bad)?,
                }
            }
            "planet_model" => {
                let mut parts = rest.split(':');
                Self::PlanetModel {
                    entity: parts.next().and_then(component).ok_or_else(bad)?,
                    dress: Dress::parse(parts).ok_or_else(bad)?,
                }
            }
            "landscape" => {
                let (landscape, px) = match rest.split_once(':') {
                    Some((landscape, px)) => (landscape, Some(pixels(px).ok_or_else(bad)?)),
                    None => (rest, None),
                };
                Self::Landscape {
                    landscape: component(landscape).ok_or_else(bad)?,
                    px,
                }
            }
            "star_disc" => Self::StarDisc {
                class: component(rest).ok_or_else(bad)?,
            },
            "leader_trait" => Self::leader_trait(rest).ok_or_else(bad)?,
            "leader_tier" => Self::leader_tier(rest).ok_or_else(bad)?,
            "model" => {
                let mut parts = rest.split(':');
                let culture = parts.next().and_then(component).ok_or_else(bad)?;
                let entity = parts.next().and_then(component).ok_or_else(bad)?;
                let mut next = parts.next();
                let yaw = match next.and_then(yaw_degrees) {
                    Some(yaw) => {
                        next = parts.next();
                        yaw
                    }
                    None => 0,
                };
                let tilt = next.and_then(tilt_degrees);
                if tilt.is_some() {
                    next = parts.next();
                }
                let px = next.map(|cap| pixels(cap).ok_or_else(bad)).transpose()?;
                if parts.next().is_some() {
                    return Err(bad());
                }
                Self::Model {
                    culture,
                    entity,
                    yaw,
                    tilt,
                    px,
                }
            }
            "portrait" => {
                let mut parts = rest.split(':').peekable();
                let name = parts.next().and_then(component).ok_or_else(bad)?;
                let mut take = |prefix: &str| match parts.peek().and_then(|p| index(p, prefix)) {
                    Some(i) => {
                        parts.next();
                        i
                    }
                    None => 0,
                };
                let (texture, clothes, attachment) = (take("tex"), take("clothes"), take("attach"));
                let px = parts
                    .next()
                    .map(|cap| pixels(cap).ok_or_else(bad))
                    .transpose()?;
                if parts.next().is_some() {
                    return Err(bad());
                }
                Self::Portrait {
                    name,
                    texture,
                    clothes,
                    attachment,
                    px,
                }
            }
            _ => return Err(bad()),
        };
        Ok(key)
    }
}

impl fmt::Display for TextureKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StarClass { icon } => write!(f, "star_class:{icon}"),
            Self::Deposit { icon } => write!(f, "deposit:{icon}"),
            Self::Icon { path } => write!(f, "icon:{path}"),
            Self::Flag { category, file } => write!(f, "flag:{category}/{file}"),
            Self::Symbol { category, file } => write!(f, "symbol:{category}/{file}"),
            Self::Sprite { name, frame: None } => write!(f, "sprite:{name}"),
            Self::Sprite {
                name,
                frame: Some(frame),
            } => write!(f, "sprite:{name}#{frame}"),
            Self::EmpireFlag {
                background,
                icon,
                colours,
            } => {
                let icon = icon.as_ref().map_or(String::new(), |(category, file)| {
                    format!("{category}/{file}")
                });
                write!(f, "empire_flag:{background}:{icon}:{}", colours.join(","))
            }
            Self::PlanetDisc {
                class,
                model,
                dress,
            } => {
                write!(f, "planet_disc:{class}")?;
                if let Some(model) = model {
                    write!(f, ":model{model}")?;
                }
                write!(f, "{dress}")
            }
            Self::ShatteredDisc { class, seed } => {
                write!(f, "planet_disc_shattered:{class}:{seed}")
            }
            Self::PlanetModel { entity, dress } => write!(f, "planet_model:{entity}{dress}"),
            Self::Landscape { landscape, px } => {
                write!(f, "landscape:{landscape}")?;
                size(f, *px)
            }
            Self::PlanetRing => f.write_str("planet_ring"),
            Self::StarDisc { class } => write!(f, "star_disc:{class}"),
            Self::LeaderTrait { trait_key } => write!(f, "leader_trait:{trait_key}"),
            Self::LeaderTier { name } => write!(f, "leader_tier:{name}"),
            Self::Model {
                culture,
                entity,
                yaw,
                tilt,
                px,
            } => {
                write!(f, "model:{culture}:{entity}")?;
                if *yaw != 0 {
                    write!(f, ":yaw{yaw}")?;
                }
                if let Some(tilt) = tilt {
                    write!(f, ":tilt{tilt}")?;
                }
                size(f, *px)
            }
            Self::Portrait {
                name,
                texture,
                clothes,
                attachment,
                px,
            } => {
                write!(f, "portrait:{name}")?;
                for (prefix, i) in [
                    ("tex", texture),
                    ("clothes", clothes),
                    ("attach", attachment),
                ] {
                    if *i != 0 {
                        write!(f, ":{prefix}{i}")?;
                    }
                }
                size(f, *px)
            }
        }
    }
}

/// `yaw<degrees>`, whole degrees, as a turn from 0 up to 360.
fn yaw_degrees(s: &str) -> Option<u16> {
    let degrees: i32 = s.strip_prefix("yaw")?.parse().ok()?;
    u16::try_from(degrees.rem_euclid(360)).ok()
}

/// The steepest camera tilt a `model:` key takes, in degrees off straight down.
const MAX_TILT: u8 = 80;

/// `tilt<degrees>`, whole degrees from 1 to [`MAX_TILT`], written without a leading zero.
fn tilt_degrees(s: &str) -> Option<u8> {
    let digits = s.strip_prefix("tilt")?;
    let clean = !digits.starts_with('0') && digits.bytes().all(|b| b.is_ascii_digit());
    digits.parse().ok().filter(|t| clean && *t <= MAX_TILT)
}

/// `px<pixels>`, a whole number of pixels above 0.
fn pixels(s: &str) -> Option<u32> {
    let digits = s.strip_prefix("px")?;
    let clean = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
    digits.parse().ok().filter(|px| clean && *px > 0)
}

/// `<prefix><index>`, a whole number from 1 written without a leading zero.
fn index(s: &str, prefix: &str) -> Option<u16> {
    let digits = s.strip_prefix(prefix)?;
    let clean = !digits.starts_with('0') && digits.bytes().all(|b| b.is_ascii_digit());
    digits.parse().ok().filter(|_| clean)
}

/// One path segment: non-empty, no separators, no `..`.
fn component(s: &str) -> Option<String> {
    let clean = s != ".." && !s.contains(['/', '\\', '#']) && colour_name(s).is_some();
    clean.then(|| s.to_owned())
}

/// A colour name or `#rrggbb`: non-empty, none of the key's own separators.
fn colour_name(s: &str) -> Option<String> {
    let clean = !s.is_empty() && !s.contains([':', ',']) && !s.chars().any(char::is_control);
    clean.then(|| s.to_owned())
}

/// Up to `max_parts` `/`-separated path segments, each a [`component`] that does not end
/// in a dot or a space (Windows trims those, so `.. ` would be `..`), so the path stays
/// below the folder the key kind names.
fn relative_path(s: &str, max_parts: usize) -> Option<String> {
    let parts: Vec<&str> = s.split('/').collect();
    let clean = parts.len() <= max_parts
        && parts
            .iter()
            .all(|part| !part.ends_with(['.', ' ']) && component(part).is_some());
    clean.then(|| s.to_owned())
}

fn split_file(s: &str) -> Option<(String, String)> {
    let (category, file) = s.split_once('/')?;
    Some((component(category)?, component(file)?))
}
