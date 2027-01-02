//! `print!` and `println!` for a reader that may stop early, as `sgf details save.sav 0 | head`
//! does. The standard ones panic then. These drop the rest, so a command still does its work and
//! ends with its own exit code.

use std::fmt::Arguments;
use std::io::{ErrorKind, Write};

macro_rules! print {
    ($($text:tt)*) => {
        $crate::stdout::write(format_args!($($text)*))
    };
}

macro_rules! println {
    () => {
        print!("\n")
    };
    ($($text:tt)*) => {
        $crate::stdout::write(format_args!("{}\n", format_args!($($text)*)))
    };
}

pub fn write(text: Arguments<'_>) {
    if let Err(e) = std::io::stdout().write_fmt(text)
        && e.kind() != ErrorKind::BrokenPipe
    {
        panic!("failed printing to stdout: {e}");
    }
}
