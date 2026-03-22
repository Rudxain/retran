use std::{
	fs,
	io::{self, IsTerminal, Write},
};

mod util;
#[allow(clippy::wildcard_imports, reason = "can't expect")]
use util::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let mut out = io::stdout().lock();

	let mut argv = std::env::args_os().skip(1);
	let code = fs::read(if let Some(a) = argv.next() {
		a
	} else {
		return Err("missing path to program code".into());
	})?;
	// TO-DO: handle \n \= \#
	let code: Box<_> = code
		.split(|&c| c == b'\n')
		// comments
		.filter(|&(mut line)| {
			line = line.trim_ascii_start();
			!(line.is_empty() || line.starts_with(b"#"))
		})
		.map(|entry| entry.split_once(|&c| c == b'=').unwrap_or((entry, &[])))
		.collect();

	let mut m = Machine::new(
		&code,
		match argv.next() {
			Some(a) => fs::read(a)?,
			_ => vec![],
		},
	);
	let is_tty = out.is_terminal();
	while let Some(s) = m.next() {
		// "temporary value dropped while borrowed":
		//out.write_all(if is_tty {
		//	String::from_utf8_lossy(s).as_ref().as_bytes()
		//} else {
		//	s
		//})
		if let Err(e) = if is_tty {
			out.write_all(String::from_utf8_lossy(s).as_ref().as_bytes())
		} else {
			out.write_all(s)
		} {
			if e.kind() == std::io::ErrorKind::BrokenPipe {
				break;
			}
			Err(e)?;
		}
	}
	Ok(())
}
