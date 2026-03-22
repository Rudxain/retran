/// Returns `true` if `needle` matches at least 1 occurrence in `s`.
/// If `needle.is_empty() && s.is_empty()` it also matches.
///
/// See [`str::replace`].
fn replace_all<T: Clone + Eq>(s: &mut Vec<T>, needle: &[T], repl: &[T]) -> bool {
	let mut is_match = false;
	if needle.is_empty() {
		if s.is_empty() {
			is_match = true;
			repl.clone_into(s);
		}
		return is_match;
	}
	if needle.len() > s.len() {
		return is_match;
	}
	// let caller decide
	let mut out = Vec::with_capacity(s.capacity());
	let mut start = 0;
	let mut end = needle.len();
	while let Some(ss) = s.get(start..end) {
		if ss == needle {
			is_match = true;
			out.extend_from_slice(repl);
			start = end;
			match end.checked_add(needle.len()) {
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
	/// rule pointer
	i: usize,
	/// in map format
	rules: &'o [(&'i [T], &'i [T])],
	/// "haystack"
	mem: Vec<T>,
}
impl<'o, 'i, T> Machine<'o, 'i, T> {
	pub const fn new(rules: &'o [(&'i [T], &'i [T])], mem: Vec<T>) -> Self {
		Self { i: 0, rules, mem }
	}
}

impl<T: Clone + Eq> Machine<'_, '_, T> {
	/// poor person's lending Iterator
	pub fn next(&mut self) -> Option<&[T]> {
		loop {
			let (needle, repl) = self.rules.get(self.i)?;
			if replace_all(&mut self.mem, needle, repl) {
				self.i = 0;
				// basic GC
				if self.mem.len() < self.mem.capacity() / 4 {
					self.mem.shrink_to(self.mem.capacity().div_ceil(2));
				}
				return Some(&self.mem);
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
