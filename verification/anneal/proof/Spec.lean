-- Draft specification for `can_reserve` (verification/anneal/src/lib.rs), written by hand
-- from the fresh-latch `proof/Spec.lean` pattern. It has not been checked by Lean or by Anneal.
module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

/-- `can_reserve(reserved_count, capacity)` returns `reserved_count < capacity` over the
integers. The arguments are signed 32-bit scalars (`i32`, signed flag `true`). -/
def specs : Specs where
  safety := fun _ _ => True
  property := fun program =>
    ∃ body, program.bodies = [body] ∧
      ∀ reserved capacity : BitVec 128,
        truncateBits .i32 reserved = reserved →
        truncateBits .i32 capacity = capacity →
        Behavior (entryProgForBody program 0)
          { args := [.scalar ⟨.i32, true, reserved⟩,
                     .scalar ⟨.i32, true, capacity⟩] }
          (.returned ⟨.bool
            (decide (decodeScalar ⟨.i32, true, reserved⟩ <
                     decodeScalar ⟨.i32, true, capacity⟩)), ⟨[]⟩⟩)

end Spec

end
