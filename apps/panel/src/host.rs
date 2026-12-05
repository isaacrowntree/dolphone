//! The machine around an app. Everything a panel app asks of it goes through
//! [`Host`], so a new kind of device is one more implementation here, not a change
//! in three apps.

use std::process::{Command, Stdio};

/// What an app needs from the machine it runs on.
pub trait Host {
    /// Lend a keyboard for one line of text. None when the host has none to
    /// lend: the app opens its own.
    fn type_text(&self, title: &str, text: &str) -> Option<flipctl_app::Typing>;
    /// Step out of the way (Back on an app's first screen).
    fn leave(&self, window: &slint::Window);
    /// Bring another of Dolphone's apps up: "dolphone-messages", say.
    fn raise(&self, app: &str);
    /// A short name, for logs.
    fn name(&self) -> &'static str;
}

/// The host this app is running under: flipctl when it started the app (it sets
/// `FLIPCTL_SOCKET`), a plain window otherwise.
pub fn host() -> Box<dyn Host> {
    if std::env::var_os("FLIPCTL_SOCKET").is_some() {
        Box::new(Flipctl)
    } else {
        Box::new(Window)
    }
}

/// A Flipper One's panel: flipctl lends its keyboard, takes the app to the
/// background, and opens bundles from `~/Apps`.
pub struct Flipctl;

impl Host for Flipctl {
    fn type_text(&self, title: &str, text: &str) -> Option<flipctl_app::Typing> {
        Some(flipctl_app::type_text(title, text))
    }

    fn leave(&self, _: &slint::Window) {
        flipctl_app::leave();
    }

    fn raise(&self, app: &str) {
        if let Some(bundle) = phone_core::paths::find_bundle(app) {
            spawn(Command::new("flipctl").arg("open").arg(bundle));
        }
    }

    fn name(&self) -> &'static str {
        "flipctl"
    }
}

/// Any other Linux device with a Wayland compositor: the app is an ordinary
/// window, types on its own keyboard, minimises to leave, and starts the other
/// apps from where it was itself started.
pub struct Window;

impl Host for Window {
    fn type_text(&self, _: &str, _: &str) -> Option<flipctl_app::Typing> {
        None
    }

    fn leave(&self, window: &slint::Window) {
        window.set_minimized(true);
    }

    fn raise(&self, app: &str) {
        // Beside this binary first (a build tree, /usr/share/dolphone/apps), then
        // the PATH.
        let beside = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join(app))).filter(|p| p.is_file());
        spawn(&mut Command::new(beside.as_deref().unwrap_or(app.as_ref())));
    }

    fn name(&self) -> &'static str {
        "window"
    }
}

fn spawn(cmd: &mut Command) {
    match cmd.stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
        // Waited for off the UI thread, so it does not linger as a zombie.
        Ok(mut child) => drop(std::thread::spawn(move || child.wait())),
        Err(e) => eprintln!("{cmd:?}: {e}"),
    }
}

/// A line of text being typed on a keyboard the host lent, and what it is for.
pub struct Lent<T>(Option<(T, flipctl_app::Typing)>);

impl<T> Default for Lent<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T> Lent<T> {
    /// Ask the host's keyboard for `what`. Err gives `what` back when the host
    /// has none to lend, for the app's own keyboard.
    pub fn ask(&mut self, host: &dyn Host, what: T, title: &str, text: &str) -> Result<(), T> {
        match host.type_text(title, text) {
            Some(typing) => {
                self.0 = Some((what, typing));
                Ok(())
            }
            None => Err(what),
        }
    }

    /// Whether a keyboard is out on loan.
    pub fn waiting(&self) -> bool {
        self.0.is_some()
    }

    /// The answer, once there is one: the text (None when cancelled), or why the
    /// keyboard could not be lent after all.
    pub fn answer(&mut self) -> Option<(T, Result<Option<String>, String>)> {
        let answer = self.0.as_ref()?.1.take()?;
        self.0.take().map(|(what, _)| (what, answer))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A host with no keyboard to lend, as a desktop is.
    #[test]
    fn without_a_keyboard_to_lend_the_app_keeps_its_own() {
        let mut lent = Lent::default();
        assert_eq!(lent.ask(&Window, "search", "Search", ""), Err("search"));
        assert!(!lent.waiting());
        assert!(lent.answer().is_none());
    }
}
