use std::marker::PhantomData;

use crate::{
    Color, ColorMode, Controller, Direction, ModeData, ModeFlag, OpenRgbError, OpenRgbResult,
};

pub use flagset::FlagSet;

/// Kinds of modes that exist. `Direct` is usually the mode you want to use.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum ControllerModeKind<'c> {
    /// Direct mode, leds can be controlled directly. This is the mode you probably want.
    Direct,
    /// Static mode, l
    Static,
    /// Some device specific custom mode, like a gradient effect.
    Custom(&'c str),
}

impl<'c> ControllerModeKind<'c> {
    pub(crate) fn new(mode: &'c ModeData) -> Self {
        match mode.name() {
            "Direct" | "direct" => Self::Direct,
            "Static" | "static" => Self::Static,
            _ => Self::Custom(mode.name()),
        }
    }
}

/// Mode of a controller.
pub struct ControllerMode<'c> {
    data: &'c ModeData,
    kind: ControllerModeKind<'c>,
    is_active: bool,
}

impl<'c> ControllerMode<'c> {
    pub(crate) fn new(data: &'c ModeData, is_active: bool) -> Self {
        let kind = ControllerModeKind::new(data);
        Self {
            data,
            kind,
            is_active,
        }
    }

    pub(crate) fn into_data(self) -> &'c ModeData {
        self.data
    }

    /// The kind of mode this is.
    pub fn kind(&self) -> ControllerModeKind<'c> {
        self.kind
    }

    /// Whether this mode is currently active.
    pub fn is_active(&self) -> bool {
        self.is_active
    }

    /// Creates a [`ControllerModeBuilder`] for this mode.
    ///
    /// This lets you configure the mode and change it on the controller.
    pub fn builder(&self) -> ControllerModeBuilder<'c> {
        ControllerModeBuilder::new(self.data)
    }

    delegate::delegate! {
        to self.data {
            /// The name of this mode.
            pub fn name(&self) -> &str;
            /// The flags of this mode.
            pub(crate) fn flags(&self) -> FlagSet<ModeFlag>;
            /// The speed of this mode, if available.
            pub fn speed(&self) -> Option<u32>;
            /// The minimum speed of this mode, if available.
            pub fn speed_min(&self) -> Option<u32>;
            /// The maximum speed of this mode, if available.
            pub fn speed_max(&self) -> Option<u32>;
            /// The brightness of this mode, if available.
            pub fn brightness(&self) -> Option<u32>;
            /// The minimum brightness of this mode, if available.
            pub fn brightness_min(&self) -> Option<u32>;
            /// The maximum brightness of this mode, if available.
            pub fn brightness_max(&self) -> Option<u32>;
            /// The current color mode.
            pub fn color_mode(&self) -> ColorMode;
            /// The current mode palette.
            pub fn colors(&self) -> &[Color];
            /// The minimum palette size, if available.
            pub fn colors_min(&self) -> Option<u32>;
            /// The maximum palette size, if available.
            pub fn colors_max(&self) -> Option<u32>;
            /// The direction of this mode, if available.
            pub fn direction(&self) -> Option<Direction>;
        }
    }
}

/// Builder for a controller mode.
///
/// This lets you configure the mode, call `execute()` to apply the changes.
pub struct ControllerModeBuilder<'c> {
    data: ModeData,
    _phantom: PhantomData<&'c ()>,
}

impl ControllerModeBuilder<'_> {
    pub(crate) fn new(data: &ModeData) -> Self {
        Self {
            data: data.clone(),
            _phantom: PhantomData,
        }
    }

    /// Applies the changes made in this builder to the controller.
    ///
    /// Remember to call [`Controller::sync_controller_data()`] to sync the changes back.
    pub async fn execute(&self, controller: &Controller) -> OpenRgbResult<()> {
        controller.update_mode(&self.data).await?;
        Ok(())
    }

    /// Sets the speed of this mode.
    ///
    /// # Errors
    ///
    /// Returns an error if the speed is out of bounds, or if this mode does not support speed.
    pub fn set_speed(&mut self, speed: u32) -> OpenRgbResult<&mut Self> {
        if !self.data.flags().contains(ModeFlag::HasSpeed) {
            return Err(OpenRgbError::CommandError(
                "Mode does not support speed".to_owned(),
            ));
        }

        let (Some(speed_min), Some(speed_max)) = (self.data.speed_min(), self.data.speed_max())
        else {
            return Err(OpenRgbError::CommandError(
                "Mode does not support speed".to_owned(),
            ));
        };

        if speed < speed_min || speed > speed_max {
            return Err(OpenRgbError::CommandError(format!(
                "Speed must be between {speed_min} and {speed_max}, got: {speed}",
            )));
        }

        self.data.set_speed(speed);
        Ok(self)
    }

    /// Sets the speed of this mode to the minimum speed.
    ///
    /// # Errors
    ///
    /// Returns an error if this mode does not support speed.
    pub fn set_min_speed(&mut self) -> OpenRgbResult<&mut Self> {
        match self.data.speed_min() {
            Some(max_speed) => self.set_speed(max_speed),
            None => Err(OpenRgbError::CommandError(
                "Mode does not support speed".to_owned(),
            )),
        }
    }

    /// Sets the speed of this mode to the maximum speed.
    ///
    /// # Errors
    ///
    /// Returns an error if this mode does not support speed.
    pub fn set_max_speed(&mut self) -> OpenRgbResult<&mut Self> {
        match self.data.speed_max() {
            Some(max_speed) => self.set_speed(max_speed),
            None => Err(OpenRgbError::CommandError(
                "Mode does not support speed".to_owned(),
            )),
        }
    }

    /// Sets the brightness of this mode.
    ///
    /// # Errors
    ///
    /// Returns an error if the brightness is out of bounds, or if this mode does not support brightness.
    pub fn set_brightness(&mut self, brightness: u32) -> OpenRgbResult<&mut Self> {
        if !self.data.flags().contains(ModeFlag::HasBrightness) {
            return Err(OpenRgbError::CommandError(
                "Mode does not support brightness".to_owned(),
            ));
        }

        let (Some(brightness_min), Some(brightness_max)) =
            (self.data.brightness_min(), self.data.brightness_max())
        else {
            return Err(OpenRgbError::CommandError(
                "Mode does not support brightness".to_owned(),
            ));
        };

        if brightness < brightness_min || brightness > brightness_max {
            return Err(OpenRgbError::CommandError(format!(
                "Brightness must be between {brightness_min} and {brightness_max}, got: {brightness}",
            )));
        }

        self.data.set_brightness(brightness);
        Ok(self)
    }

    /// Sets the brightness of this mode to the minimum brightness.
    ///
    /// # Errors
    ///
    /// Returns an error if this mode does not support brightness.
    pub fn set_max_brightness(&mut self) -> OpenRgbResult<&mut Self> {
        match self.data.brightness_max() {
            Some(max_brightness) => self.set_brightness(max_brightness),
            None => Err(OpenRgbError::CommandError(
                "Mode does not support brightness".to_owned(),
            )),
        }
    }

    /// Sets the brightness of this mode to the minimum brightness.
    ///
    /// # Errors
    ///
    /// Returns an error if this mode does not support brightness.
    pub fn set_min_brightness(&mut self) -> OpenRgbResult<&mut Self> {
        match self.data.brightness_min() {
            Some(min_brightness) => self.set_brightness(min_brightness),
            None => Err(OpenRgbError::CommandError(
                "Mode does not support brightness".to_owned(),
            )),
        }
    }

    /// Selects a supported color mode without replacing the stored palette.
    ///
    /// # Errors
    ///
    /// Returns an error if the requested color mode is unsupported or the
    /// stored palette has an invalid size. Use [`Self::set_colors`] to supply a new palette.
    pub fn set_color_mode(&mut self, mode: ColorMode) -> OpenRgbResult<&mut Self> {
        let flags = self.data.flags();
        let supported = match mode {
            ColorMode::None => self.data.color_mode() == ColorMode::None,
            ColorMode::PerLED => flags.contains(ModeFlag::HasPerLEDColor),
            ColorMode::Random => flags.contains(ModeFlag::HasRandomColor),
            ColorMode::ModeSpecific => {
                self.validate_palette(self.data.colors().len())?;
                true
            }
        };
        if !supported {
            return Err(OpenRgbError::CommandError(format!(
                "Unsupported color mode: {mode:?}"
            )));
        }
        self.data.set_color_mode(mode);
        Ok(self)
    }

    /// Replaces the palette and selects [`ColorMode::ModeSpecific`].
    ///
    /// # Errors
    ///
    /// Returns an error if the mode does not support a palette or its size is out of bounds.
    pub fn set_colors(&mut self, colors: impl Into<Vec<Color>>) -> OpenRgbResult<&mut Self> {
        let colors = colors.into();
        self.validate_palette(colors.len())?;
        self.data.set_colors(colors);
        self.data.set_color_mode(ColorMode::ModeSpecific);
        Ok(self)
    }

    fn validate_palette(&self, count: usize) -> OpenRgbResult<()> {
        if !self.data.flags().contains(ModeFlag::HasModeSpecificColor) {
            return Err(OpenRgbError::CommandError(
                "Mode does not support mode-specific colors".to_owned(),
            ));
        }
        let (Some(min), Some(max)) = (self.data.colors_min(), self.data.colors_max()) else {
            return Err(OpenRgbError::CommandError(
                "Missing palette bounds".to_owned(),
            ));
        };
        if !(min as usize..=max as usize).contains(&count) {
            return Err(OpenRgbError::CommandError(format!(
                "Expected between {min} and {max} colors, got: {count}"
            )));
        }
        Ok(())
    }

    /// Sets the direction of this mode.
    ///
    /// # Errors
    ///
    /// Returns an error if this mode does not support a direction.
    pub fn set_direction(&mut self, dir: Direction) -> OpenRgbResult<&mut Self> {
        if !self.data.flags().contains(ModeFlag::HasDirection) {
            return Err(OpenRgbError::CommandError(
                "Mode does not support direction".to_owned(),
            ));
        }

        self.data.set_direction(dir);
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mode_palette() -> OpenRgbResult<()> {
        let data = ModeData::test_palette_mode();
        let mode = ControllerMode::new(&data, false);
        assert_eq!(mode.colors_min(), Some(1));
        assert_eq!(mode.colors_max(), Some(2));
        let mut builder = mode.builder();
        assert!(builder.set_color_mode(ColorMode::ModeSpecific).is_err());
        let red = Color::new(255, 0, 0);
        let palette = [red, Color::new(0, 0, 255)];
        builder.set_colors([red])?.set_colors(palette)?;
        assert_eq!(builder.data.color_mode(), ColorMode::ModeSpecific);
        assert!(builder.set_colors([]).is_err());
        assert!(builder.set_colors([red; 3]).is_err());
        assert!(builder.set_color_mode(ColorMode::PerLED).is_err());
        assert_eq!(builder.data.color_mode(), ColorMode::ModeSpecific);
        builder.set_color_mode(ColorMode::Random)?;
        assert_eq!(builder.data.color_mode(), ColorMode::Random);
        builder.set_color_mode(ColorMode::ModeSpecific)?;
        assert_eq!(builder.data.colors(), palette);
        assert_eq!(mode.color_mode(), ColorMode::Random);
        assert!(mode.colors().is_empty());
        Ok(())
    }

    #[test]
    fn test_unsupported_palette() {
        let data = ModeData::test_mode();
        let mut builder = ControllerModeBuilder::new(&data);
        assert!(builder.set_colors([Color::new(1, 2, 3)]).is_err());
        assert_eq!(builder.data, data);
    }
}
