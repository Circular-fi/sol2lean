/- The simp set of `read_only` (Sol2Lean.Spec): an attribute is usable only in the files after its own. -/
import Lean.Meta.Tactic.Simp.RegisterCommand

/-- `chk … s = .ok v s' ↔ P s ∧ s' = s`: what a read-only check accepts. -/
register_simp_attr checks
