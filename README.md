# retran
Rewrite/replacement automaton that works like this:

The program is an ordered list of rules. Each rule maps a constant substring (the "pattern") to a constant literal. The automaton tries matching each rule in order:
- if a rule matches, all non-overlapping occurrences of the pattern in the tape are replaced by the associated literal, then the tape is printed to `stdout`, then the rule-pointer is reset to `0` (`goto` first rule)
- if a rule doesn't match, the automaton tries the next rule
- if no more rules match (rule-pointer is out-of-bounds), the automaton halts

Notice that I said *"match"* not *"change"*. A rule can match even if it doesn't change the tape.

Notice that *duplicate patterns can change the behavior* of a machine, so they are not "keys" in a map. However, if 2 or more consecutive rules match the same pattern, only the 1st one in that chain can have an effect, all further dupes in the chain are effectively unreachable.

The semantics of the empty ("") pattern are undefined, for now, as I haven't yet decided. This impl [matches "" between every byte](examples/mem-leak), but this is API-unstable, so don't rely on it.

## Grammar
- "regex" is [POSIX Extended Regular Expression](https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap09.html#tag_09_04)
- each line is either rule or comment, terminated by `\n` (POSIX format)
- comment matches regex `^\s*(#.*)?$` ([blank line](https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap03.html#tag_03_46) or hash prefix)
- rule matches regex `^([^=\n]*?)=(.*)$` where 1st capture-group is pattern and 2nd capture is replacement
- despite what the name suggests, "pattern" is a [fixed string](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/grep.html#:~:text=Treat%20each%20pattern%20specified%20as%20a%20string%20instead%20of%20a%20regular%20expression), not regex or glob or anything like those

This impl allows omitting "=" and final "\n", but I may change this in the future.

## History
In 2023, I made "[regexTRAN](https://web.archive.org/web/20260410054051/https://github.com/Rudxain/regexTRAN/)", which was like this lang, but the pattern was a regex, and only 1 rule was allowed. I'm still wondering what's its computational class 👀. This is where the name comes from, but now "re" means "replacer".

Then I considered allowing multiple rules, and limiting the pattern to a glob, but I abandoned the idea and deleted regexTRAN.

In 2024-2025, I had the idea of retran but with extra parameters:
- "sticky" mode (formerly named "reset"): On match, whether it jumps back to the 1st rule or continues.
- deterministic: When it finds duped patterns, whether to always try the rules in the "normal" order (1st to last) or jump to a random one

This impl is deterministic and non-sticky. If you want non-determinism, see [Thue](https://esolangs.org/wiki/Thue)

In 2026, I was working on allowing the program to specify which replacements to print, and which occurrences to replace (per-rule basis). `<` to replace-first, `>` to replace-last, `@` to replace-all, `.` (like brainfuck) prefix to print. I abandoned the idea because I want to keep the lang and impl simple. However, I'm considering to bring this back, but on a per-program basis.

I'm considering to add a special "once-rule" which can only apply on program start. This solves the problem of non-halting programs that set a "default tape", which would allow making [quines](https://en.wikipedia.org/wiki/Quine_(computing)) without placeholder inputs

## Research
Since [Rule 110](examples/rule-110) and [BB4](examples/bb4/main) are both implemented, it's proven that:
- retran is Turing-{Complete,Equivalent}
- there's an [injection](https://en.wikipedia.org/wiki/Injective_function) from Turing-Machine computational-steps to retran replacements!

In fact, I've realized that most (every?) retran program is just a radix-`B` TM in a trenchcoat! where `B` is the number of unique _tokens_ in all patterns minus the non-tape tokens (head and state-trackers). In this context, I define "token" as "a minimal substring that is used as a symbol", i.e. tokens are "atoms"/units of data.

For instance, in the BB4 example, there are 6 tokens:
- The state-tracking heads/cursors (4)
- "0" and "1" (2)

"H" _looks_ like a token (and it would be!), but because no patterns reference it, it doesn't count.

There are 2 kinds of tokens:
- those that can be recognized by [static analysis](https://en.wikipedia.org/wiki/Static_program_analysis)
- those that need runtime info to [determine reachability](https://en.wikipedia.org/wiki/Reachability_problem)

In general, the count of reachable tokens is uncomputable, because the reachability of patterns is [undecidable](https://en.wikipedia.org/wiki/Undecidable_problem).

A token, by definition, is the smallest substring used for computation, so at runtime a static-token can only shrink (by breaking into sub-tokens) or stay intact. However, technically, a retran program can _concatenate multiple tokens and treat them as 1_, which I call "composite tokens". I'm unsure if it's fair to dismiss composite-tokens as "just smaller tokens pretending to be 1", as it might be meaningful to consider composites as unique tokens on their own.

A "pseudo-token" can only be found to break at runtime, i.e. static-analysis fails to break it into sub-tokens.

## See also
- [Slashalash](https://esolangs.org/wiki////)
- [Replace](https://esolangs.org/wiki/Replace)

## LICENSE
[File at root](LICENSE) applies to whole repo (as usual), except [the (WIP) Collatz example](./examples/collatz-radix11) which is licensed under `GPL-3.0-or-later`
