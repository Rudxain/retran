use std::{
	fs,
	io::{self, IsTerminal, Write},
};

mod util;
#[allow(clippy::wildcard_imports, reason = "can't expect")]
use util::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let mut out = io::stdout().lock();
	let mut err = io::stderr().lock();

	let mut argv = std::env::args_os().skip(1);
	let code = fs::read(if let Some(a) = argv.next() {
		a
	} else {
		return Err("missing path to program code".into());
	})?;
	let mut rm = ReplaceMode::default();
	let mut delim: &[u8] = b"=";
	let mut may_head = true;
	let mut rules = vec![];
	for line in code.split(|&c| c == b'\n') {
		let l = line.trim_ascii_start();
		// comments
		if l.is_empty() || l.starts_with(b"#") {
			continue;
		}
		if may_head {
			may_head = false;
			if let Ok(r) = (*line.first().unwrap_or_else(|| unreachable!())).try_into() {
				rm = r;
				match line.get(1..) {
					Some(d) => delim = d,
					_ => return Err("empty delimiter in header".into()),
				}
				continue;
			}
		}
		match split_once(line, delim) {
			Some(rule) => rules.push(rule),
			_ => return Err("rule has no delimiter".into()),
		}
	}
	let rules = rules.into_boxed_slice();
	if !code.ends_with(b"\n") {
		err.write_all(b"missing final line-break\n")?;
	}

	let mut m = Machine::new(
		rm,
		&rules,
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
		if let Err(e) = out.write_all(b"\n") {
			if e.kind() == std::io::ErrorKind::BrokenPipe {
				break;
			}
			Err(e)?;
		}
	}
	Ok(())
}
