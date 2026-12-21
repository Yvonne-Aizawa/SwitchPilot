use std::convert::Infallible;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    A,
    B,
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
}
