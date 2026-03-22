/// Returns `true` if `pat` matches at least 1 occurrence in `s`.
///
/// If `pat.is_empty()`, inserts `repl` before each element.
/// This behavior might change, such that it also appends `repl`.
///
/// See [`str::replace`].
fn replace_all<T: Clone + Eq>(s: &mut Vec<T>, pat: &[T], repl: &[T]) -> bool {
	let mut is_match = false;
	if pat.is_empty() {
		is_match = true;
		let mut out = Vec::with_capacity(repl.len().strict_mul(s.len()).strict_add(s.len()));
		for x in &*s {
			out.extend_from_slice(repl);
			out.push(x.clone());
		}
		*s = out;
		return is_match;
	}
	if pat.len() > s.len() {
		return is_match;
	}
	// let caller decide
	let mut out = Vec::with_capacity(s.capacity());
	let mut start = 0;
	let mut end = pat.len();
	while let Some(ss) = s.get(start..end) {
		if ss == pat {
			is_match = true;
			out.extend_from_slice(repl);
			start = end;
			match end.checked_add(pat.len()) {
				Some(e) => end = e,
				_ => break,
			}
		} else {
			out.push(s.get(start).unwrap_or_else(|| unreachable!()).clone());
			start = start.checked_add(1).unwrap_or_else(|| unreachable!());
			end = end.checked_add(1).unwrap_or_else(|| unreachable!());
		}
	}
	// ASK: OOB?
	out.extend_from_slice(&s[start..]);
	*s = out;
	is_match
}

#[derive(Debug, Clone)]
pub struct Machine<'o, 'i, T> {
	/// instruction pointer
	i: usize,
	/// program instructions
	map: &'o [(&'i [T], &'i [T])],
	/// "turing tape"
	s: Vec<T>,
}
impl<'o, 'i, T> Machine<'o, 'i, T> {
	pub const fn new(map: &'o [(&'i [T], &'i [T])], s: Vec<T>) -> Self {
		Self { i: 0, map, s }
	}
}

impl<T: Clone + Eq> Machine<'_, '_, T> {
	/// poor person's lending Iterator
	pub fn next(&mut self) -> Option<&[T]> {
		loop {
			let (pat, repl) = self.map.get(self.i)?;
			if replace_all(&mut self.s, pat, repl) {
				self.i = 0;
				// basic GC
				if self.s.len() < self.s.capacity() / 4 {
					self.s.shrink_to(self.s.capacity().div_ceil(2));
				}
				return Some(&self.s);
			}
			#[expect(
				clippy::arithmetic_side_effects,
				reason = "`get` makes overflow unreachable"
			)]
			{
				self.i += 1;
			}
		}
	}
}
