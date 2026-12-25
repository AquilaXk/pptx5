use crate::{resolve_color_with_ph, Emu, RgbColor, ThemePalette};
use pptx5_xml::XmlElement;
use std::collections::BTreeMap;
use std::f64::consts::PI;

/// All 62 ECMA-376 `ST_PresetCameraType` 3D scene camera presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PresetCameraType {
    LegacyObliqueTopLeft,
    LegacyObliqueTop,
    LegacyObliqueTopRight,
    LegacyObliqueLeft,
    LegacyObliqueFront,
    LegacyObliqueRight,
    LegacyObliqueBottomLeft,
    LegacyObliqueBottom,
    LegacyObliqueBottomRight,
    LegacyPerspectiveTopLeft,
    LegacyPerspectiveTop,
    LegacyPerspectiveTopRight,
    LegacyPerspectiveLeft,
    LegacyPerspectiveFront,
    LegacyPerspectiveRight,
    LegacyPerspectiveBottomLeft,
    LegacyPerspectiveBottom,
    LegacyPerspectiveBottomRight,
    #[default]
    OrthographicFront,
    IsometricTopUp,
    IsometricTopDown,
    IsometricBottomUp,
    IsometricBottomDown,
    IsometricLeftUp,
    IsometricLeftDown,
    IsometricRightUp,
    IsometricRightDown,
    IsometricOffAxis1Left,
    IsometricOffAxis1Right,
    IsometricOffAxis1Top,
    IsometricOffAxis2Left,
    IsometricOffAxis2Right,
    IsometricOffAxis2Top,
    IsometricOffAxis3Left,
    IsometricOffAxis3Right,
    IsometricOffAxis3Bottom,
    IsometricOffAxis4Left,
    IsometricOffAxis4Right,
    IsometricOffAxis4Bottom,
    ObliqueTopLeft,
    ObliqueTop,
    ObliqueTopRight,
    ObliqueLeft,
    ObliqueRight,
    ObliqueBottomLeft,
    ObliqueBottom,
    ObliqueBottomRight,
    PerspectiveFront,
    PerspectiveLeft,
    PerspectiveRight,
    PerspectiveAbove,
    PerspectiveBelow,
    PerspectiveAboveLeftFacing,
    PerspectiveAboveRightFacing,
    PerspectiveContrastingLeftFacing,
    PerspectiveContrastingRightFacing,
    PerspectiveHeroicLeftFacing,
    PerspectiveHeroicRightFacing,
    PerspectiveHeroicExtremeLeftFacing,
    PerspectiveHeroicExtremeRightFacing,
    PerspectiveRelaxed,
    PerspectiveRelaxedModerately,
}

/// Exhaustive list of all 62 DrawingML preset 3D camera types.
pub const ALL_62_PRESET_CAMERAS: [PresetCameraType; 62] = [
    PresetCameraType::LegacyObliqueTopLeft,
    PresetCameraType::LegacyObliqueTop,
    PresetCameraType::LegacyObliqueTopRight,
    PresetCameraType::LegacyObliqueLeft,
    PresetCameraType::LegacyObliqueFront,
    PresetCameraType::LegacyObliqueRight,
    PresetCameraType::LegacyObliqueBottomLeft,
    PresetCameraType::LegacyObliqueBottom,
    PresetCameraType::LegacyObliqueBottomRight,
    PresetCameraType::LegacyPerspectiveTopLeft,
    PresetCameraType::LegacyPerspectiveTop,
    PresetCameraType::LegacyPerspectiveTopRight,
    PresetCameraType::LegacyPerspectiveLeft,
    PresetCameraType::LegacyPerspectiveFront,
    PresetCameraType::LegacyPerspectiveRight,
    PresetCameraType::LegacyPerspectiveBottomLeft,
    PresetCameraType::LegacyPerspectiveBottom,
    PresetCameraType::LegacyPerspectiveBottomRight,
    PresetCameraType::OrthographicFront,
    PresetCameraType::IsometricTopUp,
    PresetCameraType::IsometricTopDown,
    PresetCameraType::IsometricBottomUp,
    PresetCameraType::IsometricBottomDown,
    PresetCameraType::IsometricLeftUp,
    PresetCameraType::IsometricLeftDown,
    PresetCameraType::IsometricRightUp,
    PresetCameraType::IsometricRightDown,
    PresetCameraType::IsometricOffAxis1Left,
    PresetCameraType::IsometricOffAxis1Right,
    PresetCameraType::IsometricOffAxis1Top,
    PresetCameraType::IsometricOffAxis2Left,
    PresetCameraType::IsometricOffAxis2Right,
    PresetCameraType::IsometricOffAxis2Top,
    PresetCameraType::IsometricOffAxis3Left,
    PresetCameraType::IsometricOffAxis3Right,
    PresetCameraType::IsometricOffAxis3Bottom,
    PresetCameraType::IsometricOffAxis4Left,
    PresetCameraType::IsometricOffAxis4Right,
    PresetCameraType::IsometricOffAxis4Bottom,
    PresetCameraType::ObliqueTopLeft,
    PresetCameraType::ObliqueTop,
    PresetCameraType::ObliqueTopRight,
    PresetCameraType::ObliqueLeft,
    PresetCameraType::ObliqueRight,
    PresetCameraType::ObliqueBottomLeft,
    PresetCameraType::ObliqueBottom,
    PresetCameraType::ObliqueBottomRight,
    PresetCameraType::PerspectiveFront,
    PresetCameraType::PerspectiveLeft,
    PresetCameraType::PerspectiveRight,
    PresetCameraType::PerspectiveAbove,
    PresetCameraType::PerspectiveBelow,
    PresetCameraType::PerspectiveAboveLeftFacing,
    PresetCameraType::PerspectiveAboveRightFacing,
    PresetCameraType::PerspectiveContrastingLeftFacing,
    PresetCameraType::PerspectiveContrastingRightFacing,
    PresetCameraType::PerspectiveHeroicLeftFacing,
    PresetCameraType::PerspectiveHeroicRightFacing,
    PresetCameraType::PerspectiveHeroicExtremeLeftFacing,
    PresetCameraType::PerspectiveHeroicExtremeRightFacing,
    PresetCameraType::PerspectiveRelaxed,
    PresetCameraType::PerspectiveRelaxedModerately,
];

impl PresetCameraType {
    /// Parses an OOXML `ST_PresetCameraType` attribute string.
    pub fn from_xml(s: &str) -> Self {
        match s.trim() {
            "legacyObliqueTopLeft" => Self::LegacyObliqueTopLeft,
            "legacyObliqueTop" => Self::LegacyObliqueTop,
            "legacyObliqueTopRight" => Self::LegacyObliqueTopRight,
            "legacyObliqueLeft" => Self::LegacyObliqueLeft,
            "legacyObliqueFront" => Self::LegacyObliqueFront,
            "legacyObliqueRight" => Self::LegacyObliqueRight,
            "legacyObliqueBottomLeft" => Self::LegacyObliqueBottomLeft,
            "legacyObliqueBottom" => Self::LegacyObliqueBottom,
            "legacyObliqueBottomRight" => Self::LegacyObliqueBottomRight,
            "legacyPerspectiveTopLeft" => Self::LegacyPerspectiveTopLeft,
            "legacyPerspectiveTop" => Self::LegacyPerspectiveTop,
            "legacyPerspectiveTopRight" => Self::LegacyPerspectiveTopRight,
            "legacyPerspectiveLeft" => Self::LegacyPerspectiveLeft,
            "legacyPerspectiveFront" => Self::LegacyPerspectiveFront,
            "legacyPerspectiveRight" => Self::LegacyPerspectiveRight,
            "legacyPerspectiveBottomLeft" => Self::LegacyPerspectiveBottomLeft,
            "legacyPerspectiveBottom" => Self::LegacyPerspectiveBottom,
            "legacyPerspectiveBottomRight" => Self::LegacyPerspectiveBottomRight,
            "orthographicFront" => Self::OrthographicFront,
            "isometricTopUp" => Self::IsometricTopUp,
            "isometricTopDown" => Self::IsometricTopDown,
            "isometricBottomUp" => Self::IsometricBottomUp,
            "isometricBottomDown" => Self::IsometricBottomDown,
            "isometricLeftUp" => Self::IsometricLeftUp,
            "isometricLeftDown" => Self::IsometricLeftDown,
            "isometricRightUp" => Self::IsometricRightUp,
            "isometricRightDown" => Self::IsometricRightDown,
            "isometricOffAxis1Left" => Self::IsometricOffAxis1Left,
            "isometricOffAxis1Right" => Self::IsometricOffAxis1Right,
            "isometricOffAxis1Top" => Self::IsometricOffAxis1Top,
            "isometricOffAxis2Left" => Self::IsometricOffAxis2Left,
            "isometricOffAxis2Right" => Self::IsometricOffAxis2Right,
            "isometricOffAxis2Top" => Self::IsometricOffAxis2Top,
            "isometricOffAxis3Left" => Self::IsometricOffAxis3Left,
            "isometricOffAxis3Right" => Self::IsometricOffAxis3Right,
            "isometricOffAxis3Bottom" => Self::IsometricOffAxis3Bottom,
            "isometricOffAxis4Left" => Self::IsometricOffAxis4Left,
            "isometricOffAxis4Right" => Self::IsometricOffAxis4Right,
            "isometricOffAxis4Bottom" => Self::IsometricOffAxis4Bottom,
            "obliqueTopLeft" => Self::ObliqueTopLeft,
            "obliqueTop" => Self::ObliqueTop,
            "obliqueTopRight" => Self::ObliqueTopRight,
            "obliqueLeft" => Self::ObliqueLeft,
            "obliqueRight" => Self::ObliqueRight,
            "obliqueBottomLeft" => Self::ObliqueBottomLeft,
            "obliqueBottom" => Self::ObliqueBottom,
            "obliqueBottomRight" => Self::ObliqueBottomRight,
            "perspectiveFront" => Self::PerspectiveFront,
            "perspectiveLeft" => Self::PerspectiveLeft,
            "perspectiveRight" => Self::PerspectiveRight,
            "perspectiveAbove" => Self::PerspectiveAbove,
            "perspectiveBelow" => Self::PerspectiveBelow,
            "perspectiveAboveLeftFacing" => Self::PerspectiveAboveLeftFacing,
            "perspectiveAboveRightFacing" => Self::PerspectiveAboveRightFacing,
            "perspectiveContrastingLeftFacing" => Self::PerspectiveContrastingLeftFacing,
            "perspectiveContrastingRightFacing" => Self::PerspectiveContrastingRightFacing,
            "perspectiveHeroicLeftFacing" => Self::PerspectiveHeroicLeftFacing,
            "perspectiveHeroicRightFacing" => Self::PerspectiveHeroicRightFacing,
            "perspectiveHeroicExtremeLeftFacing" => Self::PerspectiveHeroicExtremeLeftFacing,
            "perspectiveHeroicExtremeRightFacing" => Self::PerspectiveHeroicExtremeRightFacing,
            "perspectiveRelaxed" => Self::PerspectiveRelaxed,
            "perspectiveRelaxedModerately" => Self::PerspectiveRelaxedModerately,
            _ => Self::OrthographicFront,
        }
    }

    /// Returns the canonical OOXML attribute name for this camera preset.
    pub fn xml_name(self) -> &'static str {
        match self {
            Self::LegacyObliqueTopLeft => "legacyObliqueTopLeft",
            Self::LegacyObliqueTop => "legacyObliqueTop",
            Self::LegacyObliqueTopRight => "legacyObliqueTopRight",
            Self::LegacyObliqueLeft => "legacyObliqueLeft",
            Self::LegacyObliqueFront => "legacyObliqueFront",
            Self::LegacyObliqueRight => "legacyObliqueRight",
            Self::LegacyObliqueBottomLeft => "legacyObliqueBottomLeft",
            Self::LegacyObliqueBottom => "legacyObliqueBottom",
            Self::LegacyObliqueBottomRight => "legacyObliqueBottomRight",
            Self::LegacyPerspectiveTopLeft => "legacyPerspectiveTopLeft",
            Self::LegacyPerspectiveTop => "legacyPerspectiveTop",
            Self::LegacyPerspectiveTopRight => "legacyPerspectiveTopRight",
            Self::LegacyPerspectiveLeft => "legacyPerspectiveLeft",
            Self::LegacyPerspectiveFront => "legacyPerspectiveFront",
            Self::LegacyPerspectiveRight => "legacyPerspectiveRight",
            Self::LegacyPerspectiveBottomLeft => "legacyPerspectiveBottomLeft",
            Self::LegacyPerspectiveBottom => "legacyPerspectiveBottom",
            Self::LegacyPerspectiveBottomRight => "legacyPerspectiveBottomRight",
            Self::OrthographicFront => "orthographicFront",
            Self::IsometricTopUp => "isometricTopUp",
            Self::IsometricTopDown => "isometricTopDown",
            Self::IsometricBottomUp => "isometricBottomUp",
            Self::IsometricBottomDown => "isometricBottomDown",
            Self::IsometricLeftUp => "isometricLeftUp",
            Self::IsometricLeftDown => "isometricLeftDown",
            Self::IsometricRightUp => "isometricRightUp",
            Self::IsometricRightDown => "isometricRightDown",
            Self::IsometricOffAxis1Left => "isometricOffAxis1Left",
            Self::IsometricOffAxis1Right => "isometricOffAxis1Right",
            Self::IsometricOffAxis1Top => "isometricOffAxis1Top",
            Self::IsometricOffAxis2Left => "isometricOffAxis2Left",
            Self::IsometricOffAxis2Right => "isometricOffAxis2Right",
            Self::IsometricOffAxis2Top => "isometricOffAxis2Top",
            Self::IsometricOffAxis3Left => "isometricOffAxis3Left",
            Self::IsometricOffAxis3Right => "isometricOffAxis3Right",
            Self::IsometricOffAxis3Bottom => "isometricOffAxis3Bottom",
            Self::IsometricOffAxis4Left => "isometricOffAxis4Left",
            Self::IsometricOffAxis4Right => "isometricOffAxis4Right",
            Self::IsometricOffAxis4Bottom => "isometricOffAxis4Bottom",
            Self::ObliqueTopLeft => "obliqueTopLeft",
            Self::ObliqueTop => "obliqueTop",
            Self::ObliqueTopRight => "obliqueTopRight",
            Self::ObliqueLeft => "obliqueLeft",
            Self::ObliqueRight => "obliqueRight",
            Self::ObliqueBottomLeft => "obliqueBottomLeft",
            Self::ObliqueBottom => "obliqueBottom",
            Self::ObliqueBottomRight => "obliqueBottomRight",
            Self::PerspectiveFront => "perspectiveFront",
            Self::PerspectiveLeft => "perspectiveLeft",
            Self::PerspectiveRight => "perspectiveRight",
            Self::PerspectiveAbove => "perspectiveAbove",
            Self::PerspectiveBelow => "perspectiveBelow",
            Self::PerspectiveAboveLeftFacing => "perspectiveAboveLeftFacing",
            Self::PerspectiveAboveRightFacing => "perspectiveAboveRightFacing",
            Self::PerspectiveContrastingLeftFacing => "perspectiveContrastingLeftFacing",
            Self::PerspectiveContrastingRightFacing => "perspectiveContrastingRightFacing",
            Self::PerspectiveHeroicLeftFacing => "perspectiveHeroicLeftFacing",
            Self::PerspectiveHeroicRightFacing => "perspectiveHeroicRightFacing",
            Self::PerspectiveHeroicExtremeLeftFacing => "perspectiveHeroicExtremeLeftFacing",
            Self::PerspectiveHeroicExtremeRightFacing => "perspectiveHeroicExtremeRightFacing",
            Self::PerspectiveRelaxed => "perspectiveRelaxed",
            Self::PerspectiveRelaxedModerately => "perspectiveRelaxedModerately",
        }
    }

    /// Returns `(lat_deg, lon_deg, rev_deg, fov_deg, (oblique_dx, oblique_dy))` for this camera preset.
    pub fn default_angles_deg_and_fov(self) -> (f64, f64, f64, f64, (f64, f64)) {
        match self {
            Self::OrthographicFront | Self::LegacyObliqueFront => (0.0, 0.0, 0.0, 0.0, (0.0, 0.0)),
            Self::LegacyObliqueTopLeft | Self::ObliqueTopLeft => {
                (0.0, 0.0, 0.0, 0.0, (-0.35, -0.35))
            }
            Self::LegacyObliqueTop | Self::ObliqueTop => (0.0, 0.0, 0.0, 0.0, (0.0, -0.45)),
            Self::LegacyObliqueTopRight | Self::ObliqueTopRight => {
                (0.0, 0.0, 0.0, 0.0, (0.35, -0.35))
            }
            Self::LegacyObliqueLeft | Self::ObliqueLeft => (0.0, 0.0, 0.0, 0.0, (-0.45, 0.0)),
            Self::LegacyObliqueRight | Self::ObliqueRight => (0.0, 0.0, 0.0, 0.0, (0.45, 0.0)),
            Self::LegacyObliqueBottomLeft | Self::ObliqueBottomLeft => {
                (0.0, 0.0, 0.0, 0.0, (-0.35, 0.35))
            }
            Self::LegacyObliqueBottom | Self::ObliqueBottom => (0.0, 0.0, 0.0, 0.0, (0.0, 0.45)),
            Self::LegacyObliqueBottomRight | Self::ObliqueBottomRight => {
                (0.0, 0.0, 0.0, 0.0, (0.35, 0.35))
            }
            Self::LegacyPerspectiveFront | Self::PerspectiveFront => {
                (0.0, 0.0, 0.0, 45.0, (0.0, 0.0))
            }
            Self::LegacyPerspectiveTopLeft => (-20.0, 20.0, 0.0, 45.0, (0.0, 0.0)),
            Self::LegacyPerspectiveTop | Self::PerspectiveAbove => {
                (-20.0, 0.0, 0.0, 45.0, (0.0, 0.0))
            }
            Self::LegacyPerspectiveTopRight => (-20.0, -20.0, 0.0, 45.0, (0.0, 0.0)),
            Self::LegacyPerspectiveLeft | Self::PerspectiveLeft => {
                (0.0, 20.0, 0.0, 45.0, (0.0, 0.0))
            }
            Self::LegacyPerspectiveRight | Self::PerspectiveRight => {
                (0.0, -20.0, 0.0, 45.0, (0.0, 0.0))
            }
            Self::LegacyPerspectiveBottomLeft => (20.0, 20.0, 0.0, 45.0, (0.0, 0.0)),
            Self::LegacyPerspectiveBottom | Self::PerspectiveBelow => {
                (20.0, 0.0, 0.0, 45.0, (0.0, 0.0))
            }
            Self::LegacyPerspectiveBottomRight => (20.0, -20.0, 0.0, 45.0, (0.0, 0.0)),
            Self::IsometricTopUp => (-35.264, 45.0, 0.0, 0.0, (0.0, 0.0)),
            Self::IsometricTopDown => (-35.264, -45.0, 0.0, 0.0, (0.0, 0.0)),
            Self::IsometricBottomUp => (35.264, 45.0, 0.0, 0.0, (0.0, 0.0)),
            Self::IsometricBottomDown => (35.264, -45.0, 0.0, 0.0, (0.0, 0.0)),
            Self::IsometricLeftUp => (-35.264, 35.0, 30.0, 0.0, (0.0, 0.0)),
            Self::IsometricLeftDown => (35.264, 35.0, -30.0, 0.0, (0.0, 0.0)),
            Self::IsometricRightUp => (-35.264, -35.0, -30.0, 0.0, (0.0, 0.0)),
            Self::IsometricRightDown => (35.264, -35.0, 30.0, 0.0, (0.0, 0.0)),
            Self::IsometricOffAxis1Left => (-18.0, 64.0, 0.0, 0.0, (0.0, 0.0)),
            Self::IsometricOffAxis1Right => (-18.0, -26.0, 0.0, 0.0, (0.0, 0.0)),
            Self::IsometricOffAxis1Top => (-58.0, 30.0, -20.0, 0.0, (0.0, 0.0)),
            Self::IsometricOffAxis2Left => (-18.0, 26.0, 0.0, 0.0, (0.0, 0.0)),
            Self::IsometricOffAxis2Right => (-18.0, -64.0, 0.0, 0.0, (0.0, 0.0)),
            Self::IsometricOffAxis2Top => (-58.0, -30.0, 20.0, 0.0, (0.0, 0.0)),
            Self::IsometricOffAxis3Left => (18.0, 64.0, 0.0, 0.0, (0.0, 0.0)),
            Self::IsometricOffAxis3Right => (18.0, -26.0, 0.0, 0.0, (0.0, 0.0)),
            Self::IsometricOffAxis3Bottom => (58.0, 30.0, 20.0, 0.0, (0.0, 0.0)),
            Self::IsometricOffAxis4Left => (18.0, 26.0, 0.0, 0.0, (0.0, 0.0)),
            Self::IsometricOffAxis4Right => (18.0, -64.0, 0.0, 0.0, (0.0, 0.0)),
            Self::IsometricOffAxis4Bottom => (58.0, -30.0, -20.0, 0.0, (0.0, 0.0)),
            Self::PerspectiveAboveLeftFacing => (-18.0, 25.0, -6.0, 45.0, (0.0, 0.0)),
            Self::PerspectiveAboveRightFacing => (-18.0, -25.0, 6.0, 45.0, (0.0, 0.0)),
            Self::PerspectiveContrastingLeftFacing => (-12.0, 44.0, -6.0, 45.0, (0.0, 0.0)),
            Self::PerspectiveContrastingRightFacing => (-12.0, -44.0, 6.0, 45.0, (0.0, 0.0)),
            Self::PerspectiveHeroicLeftFacing => (16.0, 34.0, 8.0, 60.0, (0.0, 0.0)),
            Self::PerspectiveHeroicRightFacing => (16.0, -34.0, -8.0, 60.0, (0.0, 0.0)),
            Self::PerspectiveHeroicExtremeLeftFacing => (24.0, 42.0, 12.0, 80.0, (0.0, 0.0)),
            Self::PerspectiveHeroicExtremeRightFacing => (24.0, -42.0, -12.0, 80.0, (0.0, 0.0)),
            Self::PerspectiveRelaxed => (-52.0, 0.0, 0.0, 45.0, (0.0, 0.0)),
            Self::PerspectiveRelaxedModerately => (-32.0, 0.0, 0.0, 45.0, (0.0, 0.0)),
        }
    }
}

/// Euler rotation triple `(lat, lon, rev)` stored in 1/60,000th-degree OOXML units.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rotation3D {
    pub lat_60k: i32,
    pub lon_60k: i32,
    pub rev_60k: i32,
}

/// Resolved `a:camera` preset, field of view, zoom, and optional explicit rotation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Camera3DSpec {
    pub preset: PresetCameraType,
    pub fov_60k: Option<i32>,
    pub zoom_100k: i32,
    pub rot_override: Option<Rotation3D>,
}

impl Camera3DSpec {
    /// Returns `true` when the camera is an unrotated orthographic front view.
    pub fn is_identity_front(&self) -> bool {
        self.preset == PresetCameraType::OrthographicFront
            && self.fov_60k.unwrap_or(0) == 0
            && (self.zoom_100k == 0 || self.zoom_100k == 100_000)
            && self
                .rot_override
                .map(|r| r.lat_60k == 0 && r.lon_60k == 0 && r.rev_60k == 0)
                .unwrap_or(true)
    }

    /// Resolves effective Euler angles, perspective FOV, and oblique shear combining preset and overrides.
    pub fn resolved_angles_and_fov(&self) -> (f64, f64, f64, f64, (f64, f64)) {
        let (d_lat, d_lon, d_rev, d_fov, oblique) = self.preset.default_angles_deg_and_fov();
        let (lat_deg, lon_deg, rev_deg) = match self.rot_override {
            Some(r) => (
                (r.lat_60k as f64) / 60_000.0,
                (r.lon_60k as f64) / 60_000.0,
                (r.rev_60k as f64) / 60_000.0,
            ),
            None => (d_lat, d_lon, d_rev),
        };
        let fov_deg = match self.fov_60k {
            Some(f) => ((f as f64) / 60_000.0).clamp(0.0, 150.0),
            None => d_fov,
        };
        (lat_deg, lon_deg, rev_deg, fov_deg, oblique)
    }
}

/// Row-major 4x4 double-precision homogeneous transform matrix for 3D shape projection.
#[derive(Debug, Clone, Copy)]
pub struct Mat4x4 {
    pub m: [[f64; 4]; 4],
}

impl Mat4x4 {
    /// 4x4 multiplicative identity matrix.
    pub const IDENTITY: Self = Self {
        m: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };

    /// Multiplies two 4x4 matrices (`self * rhs`).
    pub fn mul(&self, rhs: &Self) -> Self {
        let mut out = [[0.0f64; 4]; 4];
        for (r, out_row) in out.iter_mut().enumerate() {
            for (c, cell) in out_row.iter_mut().enumerate() {
                *cell = self.m[r][0] * rhs.m[0][c]
                    + self.m[r][1] * rhs.m[1][c]
                    + self.m[r][2] * rhs.m[2][c]
                    + self.m[r][3] * rhs.m[3][c];
            }
        }
        Self { m: out }
    }

    /// Builds a rotation matrix around the X axis by `rad` radians.
    pub fn rotation_x(rad: f64) -> Self {
        let (s, c) = rad.sin_cos();
        Self {
            m: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, c, -s, 0.0],
                [0.0, s, c, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    /// Builds a rotation matrix around the Y axis by `rad` radians.
    pub fn rotation_y(rad: f64) -> Self {
        let (s, c) = rad.sin_cos();
        Self {
            m: [
                [c, 0.0, s, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [-s, 0.0, c, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    /// Builds a rotation matrix around the Z axis by `rad` radians.
    pub fn rotation_z(rad: f64) -> Self {
        let (s, c) = rad.sin_cos();
        Self {
            m: [
                [c, -s, 0.0, 0.0],
                [s, c, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    /// Constructs a 3D view rotation matrix from a resolved `Camera3DSpec`.
    pub fn from_camera(cam: &Camera3DSpec) -> Self {
        let (lat_deg, lon_deg, rev_deg, _, (ob_x, ob_y)) = cam.resolved_angles_and_fov();
        let rx = Self::rotation_x(lat_deg * (PI / 180.0));
        let ry = Self::rotation_y(-lon_deg * (PI / 180.0));
        let rz = Self::rotation_z(rev_deg * (PI / 180.0));
        let mut rot = rz.mul(&rx.mul(&ry));
        if ob_x.abs() > 1e-6 || ob_y.abs() > 1e-6 {
            let mut sh = Self::IDENTITY;
            sh.m[0][2] = ob_x;
            sh.m[1][2] = ob_y;
            rot = sh.mul(&rot);
        }
        let zoom = if cam.zoom_100k <= 0 {
            1.0
        } else {
            ((cam.zoom_100k as f64) / 100_000.0).clamp(0.1, 8.0)
        };
        if (zoom - 1.0).abs() > 1e-6 {
            for row in &mut rot.m[..3] {
                for cell in &mut row[..3] {
                    *cell *= zoom;
                }
            }
        }
        rot
    }

    /// Transforms a 3D point or vector by the upper-left 3x3 and translation column of this matrix.
    #[inline]
    pub fn transform_vec3(&self, x: f64, y: f64, z: f64) -> (f64, f64, f64) {
        (
            self.m[0][0] * x + self.m[0][1] * y + self.m[0][2] * z + self.m[0][3],
            self.m[1][0] * x + self.m[1][1] * y + self.m[1][2] * z + self.m[1][3],
            self.m[2][0] * x + self.m[2][1] * y + self.m[2][2] * z + self.m[2][3],
        )
    }

    /// Projects a centered 3D point into 2D screen coordinates with perspective or oblique foreshortening.
    #[inline]
    pub fn project_point_centered(
        &self,
        cam: &Camera3DSpec,
        x: f64,
        y: f64,
        z: f64,
        ref_extent: f64,
    ) -> (f64, f64, f64) {
        let (vx, vy, vz) = self.transform_vec3(x, y, z);
        let (_, _, _, fov_deg, _) = cam.resolved_angles_and_fov();
        if fov_deg <= 0.5 {
            return (vx, vy, vz);
        }
        let half_fov = (fov_deg * 0.5 * (PI / 180.0)).clamp(0.05, 1.35);
        let focal = (ref_extent.max(1.0) * 0.5) / half_fov.tan();
        let denom = (focal - vz).max(focal * 0.15);
        let scale = focal / denom;
        (vx * scale, vy * scale, vz)
    }
}

/// All 27 ECMA-376 `ST_LightRigType` 3D lighting rig presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LightRigType {
    LegacyFlat1,
    LegacyFlat2,
    LegacyFlat3,
    LegacyFlat4,
    LegacyNormal1,
    LegacyNormal2,
    LegacyNormal3,
    LegacyNormal4,
    LegacyHarsh1,
    LegacyHarsh2,
    LegacyHarsh3,
    LegacyHarsh4,
    #[default]
    ThreePt,
    Balanced,
    Soft,
    Harsh,
    Flood,
    Contrasting,
    Morning,
    Sunrise,
    Sunset,
    Chilly,
    Freezing,
    Flat,
    TwoPt,
    Glow,
    BrightRoom,
}

/// Exhaustive list of all 27 DrawingML 3D light rig presets.
pub const ALL_27_LIGHT_RIGS: [LightRigType; 27] = [
    LightRigType::LegacyFlat1,
    LightRigType::LegacyFlat2,
    LightRigType::LegacyFlat3,
    LightRigType::LegacyFlat4,
    LightRigType::LegacyNormal1,
    LightRigType::LegacyNormal2,
    LightRigType::LegacyNormal3,
    LightRigType::LegacyNormal4,
    LightRigType::LegacyHarsh1,
    LightRigType::LegacyHarsh2,
    LightRigType::LegacyHarsh3,
    LightRigType::LegacyHarsh4,
    LightRigType::ThreePt,
    LightRigType::Balanced,
    LightRigType::Soft,
    LightRigType::Harsh,
    LightRigType::Flood,
    LightRigType::Contrasting,
    LightRigType::Morning,
    LightRigType::Sunrise,
    LightRigType::Sunset,
    LightRigType::Chilly,
    LightRigType::Freezing,
    LightRigType::Flat,
    LightRigType::TwoPt,
    LightRigType::Glow,
    LightRigType::BrightRoom,
];

impl LightRigType {
    /// Parses an OOXML `ST_PresetCameraType` attribute string.
    pub fn from_xml(s: &str) -> Self {
        match s.trim() {
            "legacyFlat1" => Self::LegacyFlat1,
            "legacyFlat2" => Self::LegacyFlat2,
            "legacyFlat3" => Self::LegacyFlat3,
            "legacyFlat4" => Self::LegacyFlat4,
            "legacyNormal1" => Self::LegacyNormal1,
            "legacyNormal2" => Self::LegacyNormal2,
            "legacyNormal3" => Self::LegacyNormal3,
            "legacyNormal4" => Self::LegacyNormal4,
            "legacyHarsh1" => Self::LegacyHarsh1,
            "legacyHarsh2" => Self::LegacyHarsh2,
            "legacyHarsh3" => Self::LegacyHarsh3,
            "legacyHarsh4" => Self::LegacyHarsh4,
            "threePt" => Self::ThreePt,
            "balanced" => Self::Balanced,
            "soft" => Self::Soft,
            "harsh" => Self::Harsh,
            "flood" => Self::Flood,
            "contrasting" => Self::Contrasting,
            "morning" => Self::Morning,
            "sunrise" => Self::Sunrise,
            "sunset" => Self::Sunset,
            "chilly" => Self::Chilly,
            "freezing" => Self::Freezing,
            "flat" => Self::Flat,
            "twoPt" => Self::TwoPt,
            "glow" => Self::Glow,
            "brightRoom" => Self::BrightRoom,
            _ => Self::ThreePt,
        }
    }
}

/// Cardinal and diagonal azimuth directions for `a:lightRig/@dir`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LightRigDirection {
    TopLeft,
    #[default]
    Top,
    TopRight,
    Left,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

impl LightRigDirection {
    pub fn from_xml(s: Option<&str>) -> Self {
        match s.map(|v| v.trim()) {
            Some("tl") => Self::TopLeft,
            Some("t") => Self::Top,
            Some("tr") => Self::TopRight,
            Some("l") => Self::Left,
            Some("r") => Self::Right,
            Some("bl") => Self::BottomLeft,
            Some("b") => Self::Bottom,
            Some("br") => Self::BottomRight,
            _ => Self::Top,
        }
    }

    /// Returns the lighting rig azimuth angle in radians.
    pub fn azimuth_angle_rad(self) -> f64 {
        match self {
            Self::Top => 0.0,
            Self::TopRight => PI * 0.25,
            Self::Right => PI * 0.50,
            Self::BottomRight => PI * 0.75,
            Self::Bottom => PI,
            Self::BottomLeft => -PI * 0.75,
            Self::Left => -PI * 0.50,
            Self::TopLeft => -PI * 0.25,
        }
    }
}

/// Parsed `a:lightRig` preset, direction, and optional rotation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LightRigSpec {
    pub rig: LightRigType,
    pub dir: LightRigDirection,
    pub rot_override: Option<Rotation3D>,
}

/// Single normalized directional light source with RGB intensity.
#[derive(Debug, Clone, Copy)]
pub struct DirectionalLight3D {
    pub dir: [f64; 3],
    pub color: [f64; 3],
    pub intensity: f64,
}

/// Evaluated ambient term plus directional key/fill/rim lights for Blinn-Phong shading.
#[derive(Debug, Clone, Copy)]
pub struct EvaluatedLightRig {
    pub ambient: [f64; 3],
    pub lights: [DirectionalLight3D; 3],
    pub light_count: usize,
}

fn norm3(x: f64, y: f64, z: f64) -> [f64; 3] {
    let l = (x * x + y * y + z * z).sqrt().max(1e-9);
    [x / l, y / l, z / l]
}

fn rot_z_dir(d: [f64; 3], ang: f64) -> [f64; 3] {
    let (s, c) = ang.sin_cos();
    [d[0] * c - d[1] * s, d[0] * s + d[1] * c, d[2]]
}

impl LightRigSpec {
    /// Evaluates this light rig into concrete directional light vectors and ambient intensity.
    pub fn evaluate(&self) -> EvaluatedLightRig {
        let az = self.dir.azimuth_angle_rad()
            + self
                .rot_override
                .map(|r| (r.rev_60k as f64) / 60_000.0 * (PI / 180.0))
                .unwrap_or(0.0);

        let (amb, k_int, f_int, b_int, tint_k, tint_f) = match self.rig {
            LightRigType::Flat
            | LightRigType::LegacyFlat1
            | LightRigType::LegacyFlat2
            | LightRigType::LegacyFlat3
            | LightRigType::LegacyFlat4 => {
                (0.68, 0.36, 0.14, 0.0, [1.0, 1.0, 1.0], [1.0, 1.0, 1.0])
            }
            LightRigType::Soft => (0.50, 0.52, 0.26, 0.12, [1.0, 1.0, 1.0], [0.96, 0.98, 1.0]),
            LightRigType::Harsh
            | LightRigType::LegacyHarsh1
            | LightRigType::LegacyHarsh2
            | LightRigType::LegacyHarsh3
            | LightRigType::LegacyHarsh4
            | LightRigType::Contrasting => {
                (0.22, 0.92, 0.18, 0.24, [1.0, 1.0, 1.0], [0.90, 0.94, 1.0])
            }
            LightRigType::Flood | LightRigType::BrightRoom => {
                (0.55, 0.72, 0.38, 0.18, [1.0, 1.0, 0.98], [0.98, 0.98, 1.0])
            }
            LightRigType::Morning | LightRigType::Sunrise => {
                (0.36, 0.78, 0.28, 0.16, [1.0, 0.94, 0.84], [0.88, 0.93, 1.0])
            }
            LightRigType::Sunset => (
                0.32,
                0.82,
                0.24,
                0.18,
                [1.0, 0.86, 0.72],
                [0.82, 0.86, 0.98],
            ),
            LightRigType::Chilly | LightRigType::Freezing => {
                (0.38, 0.76, 0.30, 0.16, [0.90, 0.96, 1.0], [0.82, 0.90, 1.0])
            }
            LightRigType::Glow => (0.58, 0.56, 0.34, 0.22, [1.0, 0.98, 0.94], [0.96, 0.98, 1.0]),
            LightRigType::TwoPt => (0.34, 0.76, 0.36, 0.0, [1.0, 1.0, 1.0], [0.95, 0.97, 1.0]),
            LightRigType::Balanced
            | LightRigType::ThreePt
            | LightRigType::LegacyNormal1
            | LightRigType::LegacyNormal2
            | LightRigType::LegacyNormal3
            | LightRigType::LegacyNormal4 => {
                (0.36, 0.74, 0.30, 0.18, [1.0, 0.99, 0.98], [0.92, 0.95, 1.0])
            }
        };

        let key = DirectionalLight3D {
            dir: rot_z_dir(norm3(-0.48, -0.56, 0.68), az),
            color: tint_k,
            intensity: k_int,
        };
        let fill = DirectionalLight3D {
            dir: rot_z_dir(norm3(0.58, 0.34, 0.74), az),
            color: tint_f,
            intensity: f_int,
        };
        let back = DirectionalLight3D {
            dir: rot_z_dir(norm3(0.15, -0.78, -0.60), az),
            color: [1.0, 1.0, 1.0],
            intensity: b_int,
        };

        EvaluatedLightRig {
            ambient: [amb, amb, amb],
            lights: [key, fill, back],
            light_count: if b_int > 0.01 { 3 } else { 2 },
        }
    }
}

/// All 12 ECMA-376 `ST_BevelPresetType` 3D bevel contour profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BevelPresetType {
    RelaxedInset,
    #[default]
    Circle,
    Slope,
    Cross,
    Angle,
    SoftRound,
    Convex,
    CoolSlant,
    Divot,
    Riblet,
    HardEdge,
    ArtDeco,
}

/// Exhaustive list of all 12 DrawingML 3D bevel contour presets.
pub const ALL_12_BEVEL_PRESETS: [BevelPresetType; 12] = [
    BevelPresetType::RelaxedInset,
    BevelPresetType::Circle,
    BevelPresetType::Slope,
    BevelPresetType::Cross,
    BevelPresetType::Angle,
    BevelPresetType::SoftRound,
    BevelPresetType::Convex,
    BevelPresetType::CoolSlant,
    BevelPresetType::Divot,
    BevelPresetType::Riblet,
    BevelPresetType::HardEdge,
    BevelPresetType::ArtDeco,
];

impl BevelPresetType {
    pub fn from_xml(s: Option<&str>) -> Self {
        match s.map(|v| v.trim()) {
            Some("relaxedInset") => Self::RelaxedInset,
            Some("circle") => Self::Circle,
            Some("slope") => Self::Slope,
            Some("cross") => Self::Cross,
            Some("angle") => Self::Angle,
            Some("softRound") => Self::SoftRound,
            Some("convex") => Self::Convex,
            Some("coolSlant") => Self::CoolSlant,
            Some("divot") => Self::Divot,
            Some("riblet") => Self::Riblet,
            Some("hardEdge") => Self::HardEdge,
            Some("artDeco") => Self::ArtDeco,
            _ => Self::Circle,
        }
    }

    /// Evaluates normalized bevel height and surface slope at normalized inward distance `d_in` in `0.0..=1.0`.
    pub fn eval_height_and_slope(self, d_in: f64) -> (f64, f64) {
        let t = d_in.clamp(0.0, 1.0);
        if t >= 1.0 - 1e-6 {
            return (1.0, 0.0);
        }
        match self {
            Self::Circle => {
                let u = 1.0 - t;
                let h = (1.0 - u * u).max(0.0).sqrt();
                let dh = u / h.max(0.06);
                (h, dh)
            }
            Self::RelaxedInset => {
                let h = t * t * (3.0 - 2.0 * t);
                let dh = 6.0 * t * (1.0 - t);
                (h, dh)
            }
            Self::Slope | Self::Angle => (t, 1.0),
            Self::SoftRound => {
                let h = (t * PI * 0.5).sin();
                let dh = (PI * 0.5) * (t * PI * 0.5).cos();
                (h, dh)
            }
            Self::Convex => {
                let s = (t * PI).sin();
                let h = 0.65 * t + 0.35 * s;
                let dh = 0.65 + 0.35 * PI * (t * PI).cos();
                (h.min(1.15), dh)
            }
            Self::CoolSlant => {
                if t < 0.55 {
                    let k = t / 0.55;
                    (k * 0.85, 0.85 / 0.55)
                } else {
                    let k = (t - 0.55) / 0.45;
                    (0.85 + k * 0.15, 0.15 / 0.45)
                }
            }
            Self::Cross => {
                if t < 0.35 {
                    (t * 1.4, 1.4)
                } else if t < 0.65 {
                    (0.49, 0.0)
                } else {
                    (0.49 + (t - 0.65) * (0.51 / 0.35), 0.51 / 0.35)
                }
            }
            Self::Divot => {
                let dip = -(t * 2.0 * PI).sin() * 0.22;
                let d_dip = -(2.0 * PI) * (t * 2.0 * PI).cos() * 0.22;
                ((t + dip).clamp(0.0, 1.0), 1.0 + d_dip)
            }
            Self::Riblet => {
                let wave = (t * 4.0 * PI).sin() * 0.12;
                let dw = (4.0 * PI) * (t * 4.0 * PI).cos() * 0.12;
                ((t + wave).clamp(0.0, 1.0), 1.0 + dw)
            }
            Self::HardEdge => {
                if t < 0.5 {
                    (t * 1.9, 1.9)
                } else {
                    (0.95 + (t - 0.5) * 0.1, 0.1)
                }
            }
            Self::ArtDeco => {
                if t < 0.33 {
                    (t * 1.2, 1.2)
                } else if t < 0.66 {
                    (0.396 + (t - 0.33) * 0.3, 0.3)
                } else {
                    (0.495 + (t - 0.66) * (0.505 / 0.34), 0.505 / 0.34)
                }
            }
        }
    }
}

/// Parsed `a:bevelT` or `a:bevelB` width, height, and contour preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BevelContourSpec {
    pub preset: BevelPresetType,
    pub width: Emu,
    pub height: Emu,
}

/// All 15 ECMA-376 `ST_PresetMaterialType` 3D surface material presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PresetMaterialType {
    LegacyMatte,
    LegacyPlastic,
    LegacyMetal,
    LegacyWireframe,
    Matte,
    #[default]
    WarmMatte,
    Plastic,
    Metal,
    DkEdge,
    SoftEdge,
    Clear,
    Flat,
    SoftMetal,
    Powder,
    TranslucentPowder,
}

/// Exhaustive list of all 15 DrawingML 3D surface materials.
pub const ALL_15_MATERIALS: [PresetMaterialType; 15] = [
    PresetMaterialType::LegacyMatte,
    PresetMaterialType::LegacyPlastic,
    PresetMaterialType::LegacyMetal,
    PresetMaterialType::LegacyWireframe,
    PresetMaterialType::Matte,
    PresetMaterialType::WarmMatte,
    PresetMaterialType::Plastic,
    PresetMaterialType::Metal,
    PresetMaterialType::DkEdge,
    PresetMaterialType::SoftEdge,
    PresetMaterialType::Clear,
    PresetMaterialType::Flat,
    PresetMaterialType::SoftMetal,
    PresetMaterialType::Powder,
    PresetMaterialType::TranslucentPowder,
];

/// Ambient, diffuse, specular, shininess, and metallic shading coefficients for Blinn-Phong lighting.
#[derive(Debug, Clone, Copy)]
pub struct MaterialBlinnPhong {
    pub ambient: f64,
    pub diffuse: f64,
    pub specular: f64,
    pub shininess: f64,
    pub metallic_tint: f64,
    pub edge_darken: f64,
    pub opacity_mul: f64,
    pub wireframe: bool,
}

impl PresetMaterialType {
    pub fn from_xml(s: Option<&str>) -> Self {
        match s.map(|v| v.trim()) {
            Some("legacyMatte") => Self::LegacyMatte,
            Some("legacyPlastic") => Self::LegacyPlastic,
            Some("legacyMetal") => Self::LegacyMetal,
            Some("legacyWireframe") => Self::LegacyWireframe,
            Some("matte") => Self::Matte,
            Some("warmMatte") => Self::WarmMatte,
            Some("plastic") => Self::Plastic,
            Some("metal") => Self::Metal,
            Some("dkEdge") => Self::DkEdge,
            Some("softEdge") => Self::SoftEdge,
            Some("clear") => Self::Clear,
            Some("flat") => Self::Flat,
            Some("softmetal") => Self::SoftMetal,
            Some("powder") => Self::Powder,
            Some("translucentPowder") => Self::TranslucentPowder,
            _ => Self::WarmMatte,
        }
    }

    /// Returns the physical Blinn-Phong shading coefficients for this preset material.
    pub fn coefficients(self) -> MaterialBlinnPhong {
        match self {
            Self::Flat => MaterialBlinnPhong {
                ambient: 0.88,
                diffuse: 0.16,
                specular: 0.0,
                shininess: 1.0,
                metallic_tint: 0.0,
                edge_darken: 0.0,
                opacity_mul: 1.0,
                wireframe: false,
            },
            Self::Matte | Self::LegacyMatte => MaterialBlinnPhong {
                ambient: 0.44,
                diffuse: 0.68,
                specular: 0.06,
                shininess: 8.0,
                metallic_tint: 0.0,
                edge_darken: 0.0,
                opacity_mul: 1.0,
                wireframe: false,
            },
            Self::WarmMatte => MaterialBlinnPhong {
                ambient: 0.42,
                diffuse: 0.72,
                specular: 0.16,
                shininess: 14.0,
                metallic_tint: 0.0,
                edge_darken: 0.0,
                opacity_mul: 1.0,
                wireframe: false,
            },
            Self::Plastic | Self::LegacyPlastic => MaterialBlinnPhong {
                ambient: 0.34,
                diffuse: 0.74,
                specular: 0.54,
                shininess: 38.0,
                metallic_tint: 0.0,
                edge_darken: 0.0,
                opacity_mul: 1.0,
                wireframe: false,
            },
            Self::Metal | Self::LegacyMetal => MaterialBlinnPhong {
                ambient: 0.24,
                diffuse: 0.58,
                specular: 0.88,
                shininess: 64.0,
                metallic_tint: 0.65,
                edge_darken: 0.14,
                opacity_mul: 1.0,
                wireframe: false,
            },
            Self::SoftMetal => MaterialBlinnPhong {
                ambient: 0.32,
                diffuse: 0.64,
                specular: 0.62,
                shininess: 26.0,
                metallic_tint: 0.48,
                edge_darken: 0.08,
                opacity_mul: 1.0,
                wireframe: false,
            },
            Self::DkEdge => MaterialBlinnPhong {
                ambient: 0.36,
                diffuse: 0.70,
                specular: 0.34,
                shininess: 24.0,
                metallic_tint: 0.0,
                edge_darken: 0.45,
                opacity_mul: 1.0,
                wireframe: false,
            },
            Self::SoftEdge | Self::Powder => MaterialBlinnPhong {
                ambient: 0.48,
                diffuse: 0.62,
                specular: 0.12,
                shininess: 10.0,
                metallic_tint: 0.0,
                edge_darken: -0.15,
                opacity_mul: 1.0,
                wireframe: false,
            },
            Self::Clear => MaterialBlinnPhong {
                ambient: 0.40,
                diffuse: 0.48,
                specular: 0.74,
                shininess: 72.0,
                metallic_tint: 0.0,
                edge_darken: 0.10,
                opacity_mul: 0.62,
                wireframe: false,
            },
            Self::TranslucentPowder => MaterialBlinnPhong {
                ambient: 0.46,
                diffuse: 0.54,
                specular: 0.22,
                shininess: 16.0,
                metallic_tint: 0.0,
                edge_darken: 0.0,
                opacity_mul: 0.76,
                wireframe: false,
            },
            Self::LegacyWireframe => MaterialBlinnPhong {
                ambient: 0.80,
                diffuse: 0.25,
                specular: 0.0,
                shininess: 1.0,
                metallic_tint: 0.0,
                edge_darken: 0.0,
                opacity_mul: 1.0,
                wireframe: true,
            },
        }
    }
}

/// Combined `a:scene3d` camera/light-rig and `a:sp3d` extrusion/bevel/material state for a shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ThreeDProperties {
    pub camera: Camera3DSpec,
    pub light_rig: LightRigSpec,
    pub has_scene3d: bool,
    pub top_bevel: Option<BevelContourSpec>,
    pub bottom_bevel: Option<BevelContourSpec>,
    pub extrusion_h: Emu,
    pub contour_w: Emu,
    pub z_anchor: Emu,
    pub material: PresetMaterialType,
    pub extrusion_color: Option<(RgbColor, u8)>,
    pub contour_color: Option<(RgbColor, u8)>,
}

impl ThreeDProperties {
    /// Returns `true` when non-identity 3D rotation, extrusion, contour, or bevel is present.
    pub fn is_active(&self) -> bool {
        (self.has_scene3d && !self.camera.is_identity_front())
            || self.top_bevel.is_some()
            || self.bottom_bevel.is_some()
            || self.extrusion_h.0 > 0
            || self.contour_w.0 > 0
    }
}

fn parse_rot_3d(parent: &XmlElement) -> Option<Rotation3D> {
    let rot = parent.find_child("rot")?;
    Some(Rotation3D {
        lat_60k: rot.attr_i32("lat").unwrap_or(0),
        lon_60k: rot.attr_i32("lon").unwrap_or(0),
        rev_60k: rot.attr_i32("rev").unwrap_or(0),
    })
}

/// Parses `a:scene3d` and `a:sp3d` children from a shape properties element.
pub fn parse_three_d_properties(
    sp_pr: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<ThreeDProperties> {
    let scene_el = sp_pr.find_child("scene3d");
    let sp3d_el = sp_pr.find_child("sp3d");
    if scene_el.is_none() && sp3d_el.is_none() {
        return None;
    }

    let mut props = ThreeDProperties::default();
    if let Some(sc) = scene_el {
        props.has_scene3d = true;
        if let Some(cam) = sc.find_child("camera") {
            props.camera = Camera3DSpec {
                preset: PresetCameraType::from_xml(cam.attr("prst").unwrap_or("orthographicFront")),
                fov_60k: cam.attr_i32("fov"),
                zoom_100k: cam.attr_i32("zoom").unwrap_or(100_000),
                rot_override: parse_rot_3d(cam),
            };
        }
        if let Some(lr) = sc.find_child("lightRig") {
            props.light_rig = LightRigSpec {
                rig: LightRigType::from_xml(lr.attr("rig").unwrap_or("threePt")),
                dir: LightRigDirection::from_xml(lr.attr("dir")),
                rot_override: parse_rot_3d(lr),
            };
        }
    }

    if let Some(sp3d) = sp3d_el {
        props.extrusion_h = Emu(sp3d.attr_i64("extrusionH").unwrap_or(0).max(0));
        props.contour_w = Emu(sp3d.attr_i64("contourW").unwrap_or(0).max(0));
        props.z_anchor = Emu(sp3d.attr_i64("z").unwrap_or(0));
        props.material = PresetMaterialType::from_xml(sp3d.attr("prstMaterial"));

        if let Some(bt) = sp3d.find_child("bevelT") {
            props.top_bevel = Some(BevelContourSpec {
                preset: BevelPresetType::from_xml(bt.attr("prst")),
                width: Emu(bt.attr_i64("w").unwrap_or(76_200).max(0)),
                height: Emu(bt.attr_i64("h").unwrap_or(76_200).max(0)),
            });
        }
        if let Some(bb) = sp3d.find_child("bevelB") {
            props.bottom_bevel = Some(BevelContourSpec {
                preset: BevelPresetType::from_xml(bb.attr("prst")),
                width: Emu(bb.attr_i64("w").unwrap_or(76_200).max(0)),
                height: Emu(bb.attr_i64("h").unwrap_or(76_200).max(0)),
            });
        }
        props.extrusion_color = sp3d
            .find_child("extrusionClr")
            .and_then(|c| resolve_color_with_ph(c, theme, color_map, None));
        props.contour_color = sp3d
            .find_child("contourClr")
            .and_then(|c| resolve_color_with_ph(c, theme, color_map, None));
    }

    if props.is_active() {
        Some(props)
    } else {
        None
    }
}

/// DrawingML color overlay blend mode (`ST_BlendMode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayBlendMode {
    Over,
    Mult,
    Screen,
    Darken,
    Lighten,
}

impl OverlayBlendMode {
    pub fn from_xml(s: Option<&str>) -> Self {
        match s.map(|v| v.trim()) {
            Some("mult") => Self::Mult,
            Some("screen") => Self::Screen,
            Some("darken") => Self::Darken,
            Some("lighten") => Self::Lighten,
            _ => Self::Over,
        }
    }
}

/// Ordered DrawingML image blip effect (`grayscl`, `biLevel`, `duotone`, `lum`, `clrChange`, `alphaModFix`, `tint`, `blur`, `fillOverlay`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlipFilter {
    AlphaModFix {
        amt_100k: i32,
    },
    AlphaBiLevel {
        thresh_100k: i32,
    },
    AlphaCeiling,
    AlphaFloor,
    AlphaInv,
    BiLevel {
        thresh_100k: i32,
    },
    Blur {
        rad_emu: i64,
        grow: bool,
    },
    ClrChange {
        from_rgb: RgbColor,
        from_alpha: u8,
        to_rgb: RgbColor,
        to_alpha: u8,
        use_alpha: bool,
    },
    ClrRepl {
        rgb: RgbColor,
        alpha: u8,
    },
    Duotone {
        dark: RgbColor,
        light: RgbColor,
    },
    FillOverlay {
        rgb: RgbColor,
        alpha: u8,
        blend: OverlayBlendMode,
    },
    Grayscale,
    Hsl {
        hue_60k: i32,
        sat_100k: i32,
        lum_100k: i32,
    },
    Luminance {
        bright_100k: i32,
        contrast_100k: i32,
    },
    Tint {
        hue_60k: i32,
        amt_100k: i32,
    },
}

/// Parses the ordered list of image color/alpha filters attached to an `a:blip` element.
pub fn parse_blip_filter_chain(
    blip: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
    ph_color: Option<(RgbColor, u8)>,
) -> Vec<BlipFilter> {
    let mut chain = Vec::new();
    for child in blip.child_elements() {
        match child.local_name() {
            "alphaModFix" => {
                let amt = child.attr_i32("amt").unwrap_or(100_000).clamp(0, 100_000);
                chain.push(BlipFilter::AlphaModFix { amt_100k: amt });
            }
            "alphaBiLevel" => {
                let thresh = child.attr_i32("thresh").unwrap_or(50_000).clamp(0, 100_000);
                chain.push(BlipFilter::AlphaBiLevel {
                    thresh_100k: thresh,
                });
            }
            "alphaCeiling" => chain.push(BlipFilter::AlphaCeiling),
            "alphaFloor" => chain.push(BlipFilter::AlphaFloor),
            "alphaInv" => chain.push(BlipFilter::AlphaInv),
            "biLevel" => {
                let thresh = child.attr_i32("thresh").unwrap_or(50_000).clamp(0, 100_000);
                chain.push(BlipFilter::BiLevel {
                    thresh_100k: thresh,
                });
            }
            "blur" => {
                let rad = child.attr_i64("rad").unwrap_or(0).max(0);
                let grow = child.attr_bool("grow").unwrap_or(true);
                if rad > 0 {
                    chain.push(BlipFilter::Blur { rad_emu: rad, grow });
                }
            }
            "clrChange" => {
                let use_a = child.attr_bool("useA").unwrap_or(true);
                let from_c = child
                    .find_child("clrFrom")
                    .and_then(|e| resolve_color_with_ph(e, theme, color_map, ph_color));
                let to_c = child
                    .find_child("clrTo")
                    .and_then(|e| resolve_color_with_ph(e, theme, color_map, ph_color));
                if let (Some((fr, fa)), Some((tr, ta))) = (from_c, to_c) {
                    chain.push(BlipFilter::ClrChange {
                        from_rgb: fr,
                        from_alpha: fa,
                        to_rgb: tr,
                        to_alpha: ta,
                        use_alpha: use_a,
                    });
                }
            }
            "clrRepl" => {
                if let Some((rgb, alpha)) = resolve_color_with_ph(child, theme, color_map, ph_color)
                {
                    chain.push(BlipFilter::ClrRepl { rgb, alpha });
                }
            }
            "duotone" => {
                let mut cols = Vec::with_capacity(2);
                for dc in child.child_elements() {
                    let mut wrap = XmlElement::new("c");
                    wrap.children.push(pptx5_xml::XmlNode::Element(dc.clone()));
                    if let Some((c, _)) = resolve_color_with_ph(&wrap, theme, color_map, ph_color) {
                        cols.push(c);
                    }
                }
                if cols.len() >= 2 {
                    chain.push(BlipFilter::Duotone {
                        dark: cols[0],
                        light: cols[1],
                    });
                }
            }
            "fillOverlay" => {
                let blend = OverlayBlendMode::from_xml(child.attr("blend"));
                let solid = child
                    .find_child("solidFill")
                    .and_then(|sf| resolve_color_with_ph(sf, theme, color_map, ph_color));
                if let Some((rgb, alpha)) = solid {
                    chain.push(BlipFilter::FillOverlay { rgb, alpha, blend });
                }
            }
            "grayscl" => chain.push(BlipFilter::Grayscale),
            "hsl" => {
                let hue = child.attr_i32("hue").unwrap_or(0);
                let sat = child.attr_i32("sat").unwrap_or(0);
                let lum = child.attr_i32("lum").unwrap_or(0);
                chain.push(BlipFilter::Hsl {
                    hue_60k: hue,
                    sat_100k: sat,
                    lum_100k: lum,
                });
            }
            "lum" => {
                let b = child
                    .attr_i32("bright")
                    .unwrap_or(0)
                    .clamp(-100_000, 100_000);
                let c = child
                    .attr_i32("contrast")
                    .unwrap_or(0)
                    .clamp(-100_000, 100_000);
                if b != 0 || c != 0 {
                    chain.push(BlipFilter::Luminance {
                        bright_100k: b,
                        contrast_100k: c,
                    });
                }
            }
            "tint" => {
                let hue = child.attr_i32("hue").unwrap_or(0);
                let amt = child.attr_i32("amt").unwrap_or(0).clamp(-100_000, 100_000);
                chain.push(BlipFilter::Tint {
                    hue_60k: hue,
                    amt_100k: amt,
                });
            }
            _ => {}
        }
    }
    chain
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_62_cameras_27_light_rigs_12_bevels_15_materials_are_well_posed() {
        assert_eq!(ALL_62_PRESET_CAMERAS.len(), 62);
        for &cam_prst in &ALL_62_PRESET_CAMERAS {
            assert_eq!(PresetCameraType::from_xml(cam_prst.xml_name()), cam_prst);
            let spec = Camera3DSpec {
                preset: cam_prst,
                fov_60k: None,
                zoom_100k: 100_000,
                rot_override: None,
            };
            let mat = Mat4x4::from_camera(&spec);
            let (px, py, pz) = mat.project_point_centered(&spec, 100.0, -50.0, -30.0, 400.0);
            assert!(px.is_finite() && py.is_finite() && pz.is_finite());
        }

        assert_eq!(ALL_27_LIGHT_RIGS.len(), 27);
        for &rig in &ALL_27_LIGHT_RIGS {
            let ev = (LightRigSpec {
                rig,
                dir: LightRigDirection::TopLeft,
                rot_override: None,
            })
            .evaluate();
            assert!(ev.light_count >= 2);
            assert!(ev.ambient[0] > 0.0);
        }

        assert_eq!(ALL_12_BEVEL_PRESETS.len(), 12);
        for &bev in &ALL_12_BEVEL_PRESETS {
            let (h0, _) = bev.eval_height_and_slope(0.0);
            let (h1, s1) = bev.eval_height_and_slope(1.0);
            assert!(h0.abs() < 1e-6);
            assert!((h1 - 1.0).abs() < 1e-6 && s1.abs() < 1e-6);
        }

        assert_eq!(ALL_15_MATERIALS.len(), 15);
        for &m in &ALL_15_MATERIALS {
            let c = m.coefficients();
            assert!(c.opacity_mul > 0.0 && c.opacity_mul <= 1.0);
        }
    }
}
