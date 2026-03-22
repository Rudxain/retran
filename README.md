# retran
Rewrite/replacement automaton that works like this:

The program is an ordered list of rules. Each rule maps a [constant substring](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/grep.html#:~:text=Treat%20each%20pattern%20specified%20as%20a%20string%20instead%20of%20a%20regular%20expression) (search-string, AKA "needle") to a constant literal. The automaton tries matching each rule in order:
- if a rule matches, all non-overlapping occurrences of the search-str in the memory ("haystack") are replaced by the associated literal, then the mem is printed to `stdout`, then the rule-pointer is reset to `0` (`goto` first rule)
- if a rule doesn't match, the automaton tries the next rule
- if no more rules match (rule-pointer is out-of-bounds), the automaton halts

Notice that I said *"match"* not *"change"*. A rule can match even if it doesn't change the mem.

The empty ("") search-str can only match the empty mem.

## Grammar
- "regex" is [POSIX Extended Regular Expression](https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap09.html#tag_09_04)
- each line is either rule or comment, terminated by `\n` (POSIX format)
- comment matches regex `^\s*(#.*)?$` ([blank line](https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap03.html#tag_03_46) or hash prefix)
- rule matches regex `^([^=\n]*?)=(.*)$` where 1st capture-group is search-str and 2nd capture is replacement

This impl allows omitting final "\n", with a warning.

## History
In 2023, I made "[regexTRAN](https://web.archive.org/web/20260410054051/https://github.com/Rudxain/regexTRAN/)", which was like this lang, but the needle was a regex pattern, and only 1 rule was allowed. I'm still wondering what's its computational class 👀. This is where the name comes from, but now "re" means "replacer".

Then I considered allowing multiple rules, and limiting the pattern to a glob, but I abandoned the idea and deleted regexTRAN.

In 2024-2025, I had the idea of retran but with extra parameters:
- "sticky" mode (formerly named "reset"): On match, whether it jumps back to the 1st rule or continues.
- deterministic: When it finds duped search-strs, whether to always try those rules in the "normal" order (1st to last) or jump to a random one

This impl is deterministic and non-sticky. If you want non-determinism, see [Thue](https://esolangs.org/wiki/Thue)

In 2026, I was working on allowing the program to specify which replacements to print, and which occurrences to replace (per-rule basis). `<` to replace-first, `>` to replace-last, `@` to replace-all, `.` (like brainfuck) prefix to print. I abandoned the idea because I want to keep the lang and impl simple. However, I'm considering to bring this back, but on a per-program basis.

I've considered to add a special _"once-rule"_ which can only apply on program start. This would've solved the problem of non-halting programs that set a "default tape" (when "" matched between every byte), which would allow making [quines](https://en.wikipedia.org/wiki/Quine_(computing)) without external inputs. Later I realized I only had to define ""-search as "match empty mem only", which not only makes _once-rule_ obsolete it also makes init-mem (special line that sets default mem) [DOA](https://en.wiktionary.org/wiki/dead_on_arrival)!

As a bonus this preserves the "char-encoding neutrality" of retran: if "" matched between every "char", this would require choosing one of UTF-8 or ASCII definitions; but if "" only matches "", then it's ambiguous if "char" is always 1B or a chain of bytes.

## See also
- [Slashalash](https://esolangs.org/wiki////)
- [Replace](https://esolangs.org/wiki/Replace)
