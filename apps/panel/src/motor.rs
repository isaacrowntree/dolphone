//! Vibration on whatever motor the device has.

use std::cell::RefCell;
use std::rc::Rc;

use phone_bus::haptics::Player;

/// Something that buzzes for a number of milliseconds.
pub trait Motor {
    fn buzz(&mut self, ms: u16);
}

/// No motor: a desktop, a test, or a panel whose motor would not open.
#[derive(Default)]
pub struct NoMotor;

impl Motor for NoMotor {
    fn buzz(&mut self, _: u16) {}
}

impl<M: Motor> Motor for Option<M> {
    fn buzz(&mut self, ms: u16) {
        if let Some(m) = self {
            m.buzz(ms);
        }
    }
}

impl Motor for Box<dyn Motor> {
    fn buzz(&mut self, ms: u16) {
        (**self).buzz(ms);
    }
}

#[cfg(feature = "device")]
impl Motor for flipctl_app::Haptic {
    fn buzz(&mut self, ms: u16) {
        // Effect 3 is the driver's plain buzz; the length is ours.
        self.play(3, ms);
    }
}

/// The device's own motor: the panel's through evdev, or none.
pub fn open() -> Box<dyn Motor> {
    #[cfg(feature = "device")]
    if let Ok(h) = flipctl_app::Haptic::open() {
        return Box::new(h);
    }
    Box::new(NoMotor)
}

/// A motor and the pattern it is playing. Each pulse is played and the next one
/// timed here, so the app only says what to play.
pub struct Vibration<M: Motor> {
    state: Rc<RefCell<(M, Player)>>,
    timer: Rc<slint::Timer>,
}

impl Vibration<Box<dyn Motor>> {
    /// The device's own motor, if it has one.
    pub fn open() -> Self {
        Self::new(open())
    }
}

impl<M: Motor + 'static> Vibration<M> {
    pub fn new(motor: M) -> Self {
        Self { state: Rc::new(RefCell::new((motor, Player::default()))), timer: Rc::new(slint::Timer::default()) }
    }

    /// Play a pattern (phone_bus::haptics), dropping whatever was playing.
    pub fn play(&self, pattern: &[u16]) {
        self.state.borrow_mut().1.start(pattern);
        self.timer.stop();
        step(&self.state, &self.timer);
    }

    /// One buzz now, outside any pattern: a touchpad key's click.
    pub fn buzz(&self, ms: u16) {
        self.state.borrow_mut().0.buzz(ms);
    }
}

fn step<M: Motor + 'static>(state: &Rc<RefCell<(M, Player)>>, timer: &Rc<slint::Timer>) {
    let wait = {
        let (motor, player) = &mut *state.borrow_mut();
        let Some((on, wait)) = player.pulse() else { return };
        motor.buzz(on);
        wait
    };
    if let Some(wait) = wait {
        let (s, t) = (Rc::downgrade(state), Rc::downgrade(timer));
        timer.start(slint::TimerMode::SingleShot, wait, move || {
            if let (Some(s), Some(t)) = (s.upgrade(), t.upgrade()) {
                step(&s, &t);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records what it was asked to buzz.
    #[derive(Clone, Default)]
    struct Spy(Rc<RefCell<Vec<u16>>>);

    impl Motor for Spy {
        fn buzz(&mut self, ms: u16) {
            self.0.borrow_mut().push(ms);
        }
    }

    #[test]
    fn a_pattern_starts_at_once_and_a_buzz_plays_alone() {
        let spy = Spy::default();
        let v = Vibration::new(spy.clone());
        v.play(phone_bus::haptics::TEXT);
        v.buzz(8);
        // The first pulse now; the second waits for the timer.
        assert_eq!(*spy.0.borrow(), vec![60, 8]);
    }

    #[test]
    fn no_motor_is_a_motor() {
        Vibration::new(NoMotor).play(phone_bus::haptics::ALERT);
        Vibration::new(None::<NoMotor>).buzz(10);
    }
}
