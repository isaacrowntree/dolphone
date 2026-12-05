//! The address book as every front end shows it.

use std::time::{Duration, Instant, SystemTime};

use phone_core::contacts::Book;
use phone_core::number;

/// The name to show for a number. `draw` is what the front end's font makes of a
/// string, `?` for each character it cannot draw: the panel's fonts are ASCII
/// (`flipctl_app::font::ascii`), the desktop's draw anything (pass [`any_font`]).
/// A name mostly made of `?` tells nobody who is calling, so the number shows
/// instead.
pub fn name_for(book: &Book, n: &str, region: &str, draw: impl Fn(&str) -> String) -> String {
    if n.is_empty() {
        return "Unknown".into();
    }
    let name = book.name_for(n, region);
    let shown = draw(&name);
    let unknown = shown.chars().filter(|c| *c == '?').count();
    if unknown * 3 >= shown.chars().count().max(1) {
        number::display(n, region)
    } else {
        name
    }
}

/// A font that draws every character: the desktop's.
pub fn any_font(s: &str) -> String {
    s.to_string()
}

/// The contacts directory, watched. phoned says when it changes the book; anyone
/// may drop files in too, so a look at the directory (a stat, not a parse) every
/// 20 seconds says whether there is anything to read again.
pub struct Watch {
    stamp: Option<(SystemTime, usize)>,
    checked: Instant,
}

impl Default for Watch {
    fn default() -> Self {
        Self::new()
    }
}

impl Watch {
    /// Watching from how the directory looks now.
    pub fn new() -> Self {
        Self { stamp: crate::files::stamp(&phone_core::store::contacts_dir()), checked: Instant::now() }
    }

    /// The book read again, when the directory has changed since it was last
    /// looked at (at most every 20 s).
    pub fn changed(&mut self, region: &str) -> Option<Book> {
        if self.checked.elapsed() < Duration::from_secs(20) {
            return None;
        }
        self.checked = Instant::now();
        let dir = phone_core::store::contacts_dir();
        let stamp = crate::files::stamp(&dir);
        (stamp != self.stamp).then(|| {
            self.stamp = stamp;
            Book::load(&dir, region)
        })
    }

    /// The book read now, whatever the directory looks like.
    pub fn load(&mut self, region: &str) -> Book {
        let dir = phone_core::store::contacts_dir();
        self.stamp = crate::files::stamp(&dir);
        self.checked = Instant::now();
        Book::load(&dir, region)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_number_and_an_undrawable_name_show_the_number() {
        let book = Book::default();
        assert_eq!(name_for(&book, "", "AU", any_font), "Unknown");
        let shown = name_for(&book, "+61491570156", "AU", |s| "?".repeat(s.chars().count()));
        assert!(shown.contains("491"), "{shown}");
    }
}
