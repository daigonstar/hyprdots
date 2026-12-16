//! What every hyprdots Rust window shares, so a fix reaches them all: the Theme page's colours and the theme
//! override's look (`theme`), where things are kept (`paths`), and putting text into the window you were in (`paste`).

pub mod paste;
pub mod paths;
pub mod theme;
