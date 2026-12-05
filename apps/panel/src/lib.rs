//! What Dialer, Messages and Phone Settings share, written once.
//!
//! The apps differ in what they show and what their keys do (each one's `model.rs`
//! and `view.rs`). What they do *around* that is the same, and what changes from
//! one device to the next is gathered behind one trait:
//!
//! - [`Host`]: the machine the app runs on. [`Flipctl`] on a Flipper One's panel;
//!   [`Window`] anywhere else (a uConsole, a PinePhone, a laptop), as a plain
//!   Wayland window. [`host`] picks one when the app starts.
//! - [`Vibration`]: a [`phone_bus::haptics`] pattern played on any [`Motor`].
//! - [`Lent`]: a keyboard the host lends, or the answer that it has none.
//! - [`Tick`]: the app's timer, quick while something animates and slow otherwise.
//! - [`in_front`]: whether the window is the one the owner is looking at.
//! - [`slot!`]: the app's state, reachable from Slint's callbacks.

mod host;
mod motor;

pub use host::{host, Flipctl, Host, Lent, Window};
pub use motor::open as motor;
pub use motor::{Motor, NoMotor, Vibration};

use std::rc::{Rc, Weak};
use std::time::Duration;

/// Declare the app's state as a thread-local slot, with `with_app(|app| …)` to
/// reach it from Slint's callbacks; it returns None before the app is set (or
/// while a callback already holds it).
///
/// ```ignore
/// panel::slot!(App);
/// set_app(App::new(..));
/// let used = with_app(|app| app.key(k)).unwrap_or(true);
/// ```
#[macro_export]
macro_rules! slot {
    ($app:ty) => {
        thread_local! {
            static APP: ::std::cell::RefCell<Option<$app>> = const { ::std::cell::RefCell::new(None) };
        }
        #[allow(dead_code)]
        fn set_app(app: $app) {
            APP.with(|a| *a.borrow_mut() = Some(app));
        }
        #[allow(dead_code)]
        fn with_app<R>(f: impl FnOnce(&mut $app) -> R) -> Option<R> {
            APP.with(|a| a.try_borrow_mut().ok()?.as_mut().map(f))
        }
    };
}

/// The app's repeating timer. Its pace is set from anywhere through a [`Pace`]:
/// quick while a keyboard is up or a call needs the screen, slow once nothing does.
pub struct Tick(Rc<slint::Timer>);

impl Tick {
    pub fn start(every: Duration, mut f: impl FnMut(&Pace) + 'static) -> Self {
        let timer = Rc::new(slint::Timer::default());
        let pace = Pace(Rc::downgrade(&timer));
        timer.start(slint::TimerMode::Repeated, every, move || f(&pace));
        Self(timer)
    }

    pub fn pace(&self) -> Pace {
        Pace(Rc::downgrade(&self.0))
    }
}

/// Sets a [`Tick`]'s interval, doing nothing when it is already that or the tick
/// is gone.
#[derive(Clone)]
pub struct Pace(Weak<slint::Timer>);

impl Pace {
    pub fn set(&self, every: Duration) {
        if let Some(t) = self.0.upgrade().filter(|t| t.interval() != every) {
            t.set_interval(every);
        }
    }
}

/// Whether this window has the keyboard, which is how a compositor (flipctl's
/// among them) marks the app in front. Slint's public API does not say; the
/// window's own state does, and each app's lock file pins the Slint it belongs to.
/// A window never once told it is active (a compositor that does not say) counts
/// as in front, so nothing that used to work goes quiet.
pub fn in_front(window: &slint::Window) -> bool {
    thread_local! {
        static EVER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    let active = slint::private_unstable_api::re_exports::WindowInner::from_pub(window).active();
    EVER.with(|ever| {
        ever.set(ever.get() || active);
        active || !ever.get()
    })
}
