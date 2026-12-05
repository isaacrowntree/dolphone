//! Row icons for the panel's lists, in the shape `flipctl_app::icon` takes: 14 lines
//! of 14, `#` where the row draws. Only the shape counts: the row colours it, black,
//! or white on a selected row, as FlipCTL's own menu icons are.

/// An answered call that came in: an arrow down and to the left.
pub const CALL_IN: [&str; 14] = [
    "..............",
    "..........##..",
    ".........##...",
    "........##....",
    ".......##.....",
    "..##..##......",
    "..##.##.......",
    "..####........",
    "..###.........",
    "..#######.....",
    "..#######.....",
    "..............",
    "..............",
    "..............",
];

/// A call that went out: the same arrow, up and to the right.
pub const CALL_OUT: [&str; 14] = [
    "..............",
    ".....#######..",
    ".....#######..",
    ".........###..",
    "........####..",
    ".......##.##..",
    "......##..##..",
    ".....##.......",
    "....##........",
    "...##.........",
    "..##..........",
    "..............",
    "..............",
    "..............",
];

/// A call that rang and was not answered: an arrow that comes in and bounces back
/// out, as phones draw a missed call.
pub const CALL_MISSED: [&str; 14] = [
    "..............",
    ".#####........",
    ".####.........",
    ".####.........",
    ".##.##........",
    ".#...##....##.",
    "......##..##..",
    ".......####...",
    "........##....",
    "..............",
    "..............",
    "..............",
    "..............",
    "..............",
];

/// A conversation with texts not yet read: a closed envelope.
pub const UNREAD: [&str; 14] = [
    "..............",
    "..............",
    "##############",
    "###........###",
    "#.##......##.#",
    "#..##....##..#",
    "#...##..##...#",
    "#....####....#",
    "#.....##.....#",
    "#............#",
    "#............#",
    "##############",
    "..............",
    "..............",
];

/// A conversation read to the end: the envelope open.
pub const READ: [&str; 14] = [
    "......##......",
    "....##..##....",
    "..##......##..",
    "##..........##",
    "###........###",
    "#.##......##.#",
    "#..##....##..#",
    "#...##..##...#",
    "#....####....#",
    "#............#",
    "#............#",
    "##############",
    "..............",
    "..............",
];

#[cfg(test)]
mod tests {
    #[test]
    fn every_icon_is_fourteen_by_fourteen() {
        for icon in [super::CALL_IN, super::CALL_OUT, super::CALL_MISSED, super::UNREAD, super::READ] {
            for line in icon {
                assert_eq!(line.len(), 14, "{line:?}");
                assert!(line.bytes().all(|b| b == b'#' || b == b'.'), "{line:?}");
            }
        }
    }
}
