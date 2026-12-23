# structured token processing lang
While developing retran, I got the idea to make a variant with static-analysis (in the spirit of Typed Lambda Calculus) and some additional primitives. These are the ideas for how it should work (vaguely):
- Each program declares a set of tokens on the 1st line, so that the compiler can forbid token-splitting at runtime
- Cursor is built-in and implicit, and all rule-matching is done from its POV, so replace-{first,last,all} is meaningless
- Program is explicit state-machine. Each section can be labeled by a "mode"/"state" ID, and each rule can (optionally) specify which mode to go-to. This clarifies control-flow for the compiler and user
- Instruction for printing 1 or more tokens selected by the cursor, joined by an arbitrary string (not necessarily declared tokens)
- Debug instruction for mem-dumping the whole list of tokens, optionally including abstract pointers (mode-ID, rule-num, and cursor-position), for restoring the full configuration of the program.
- Instruction for mapping selected (ONLY 1) token by successor or predecessor, according to the order of declaration. Runtime err on "overflow"/"underflow"
- Instruction for quickly-moving cursor left/right until a pattern is found. If pattern isn't found, cursor should stay at start/end of list. This can be "abused" to find the extremes of the memory, without a dedicated/special "anchor pattern", and without explicit markers in the list

