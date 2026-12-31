# fs-operator-formula

The formula engine of the data program (working name; the repo name waits for the user): one OpenFormula text, calculated over a read-only cell source, to one value or one named refusal. Budgets (formula length, depth, cells read counted before a range is read, time) come from the caller; the foreign engine `formualizer-eval` is used only through its `Interpreter` over our own context, pinned exactly, no features.

Written with AI help (Claude Sonnet 5.5).
