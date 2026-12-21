use std::convert::Infallible;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    A,
    B,
    X,
    Y,
    L,
    R,
    ZL,
    ZR,
    Plus,
    Minus,
    Home,
    Capture,
    LStick,
    RStick,
    DpadUp,
    DpadDown,
    DpadLeft,
    DpadRight,
}

pub trait Controller {
    type Error;

    fn press(&mut self, button: Button) -> Result<(), Self::Error>;
}

/// Records button presses in the order they were requested.
#[derive(Default)]
pub struct RecordingController {
    presses: Vec<Button>,
}

impl RecordingController {
    pub fn presses(&self) -> &[Button] {
        &self.presses
    }
}

impl Controller for RecordingController {
    type Error = Infallible;

    fn press(&mut self, button: Button) -> Result<(), Self::Error> {
        self.presses.push(button);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_each_press_in_order() -> Result<(), Infallible> {
        let mut recorder = RecordingController::default();
        let controller: &mut dyn Controller<Error = Infallible> = &mut recorder;
        controller.press(Button::A)?;
        controller.press(Button::B)?;
        controller.press(Button::A)?;

        assert_eq!(recorder.presses(), &[Button::A, Button::B, Button::A]);
        Ok(())
    }

    #[test]
    fn records_all_buttons_and_repeated_direction_in_order() -> Result<(), Infallible> {
        let expected = [
            Button::A,
            Button::B,
            Button::X,
            Button::Y,
            Button::L,
            Button::R,
            Button::ZL,
            Button::ZR,
            Button::Plus,
            Button::Minus,
            Button::Home,
            Button::Capture,
            Button::LStick,
            Button::RStick,
            Button::DpadUp,
            Button::DpadDown,
            Button::DpadLeft,
            Button::DpadRight,
            Button::DpadRight,
        ];
        let mut recorder = RecordingController::default();
        let controller: &mut dyn Controller<Error = Infallible> = &mut recorder;
        for button in expected {
            controller.press(button)?;
        }

        assert_eq!(recorder.presses(), &expected);
        Ok(())
    }
}
