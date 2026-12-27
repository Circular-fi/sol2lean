/- The simp sets of `read_only` (Sol2Lean.Spec) and `derives` (Sol2Lean.Pda): an attribute is usable only in the files after its own. -/
import Lean.Meta.Tactic.Simp.RegisterCommand

/-- `chk … s = .ok v s' ↔ P s ∧ s' = s`: what a read-only check accepts. -/
register_simp_attr checks

/-- What was written on the stack or in the context, read back. -/
register_simp_attr written
