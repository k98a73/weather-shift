-- Proof of `can_reserve` (verification/anneal/src/lib.rs) against the captured MIR in
-- `Captured.program` and the specification in `Spec.specs`.
--
-- NOT VERIFIED: written on a macOS host without Lean or cargo-anneal. The structure follows the
-- Profile v1 proof of `stock_addition_fits` in fresh-latch (verification/anneal/proof/Proof.lean),
-- which the Anneal CI reported as verified. The statement layout below comes from the built MIR
-- of `can_reserve` (rustc 1.100 `-Zdump-mir` "built"); the captured MIR from Anneal may differ.
-- Check the first CI run before relying on it.
--
-- Restrictions honored here (Anneal's theory tactic allowlist): only the allowed tactics,
-- no extra Init imports. Integer and natural bounds are discharged with explicit core
-- lemmas and `decide` on closed literals.
module
prelude
public import Expected
import Anneal.MirWp
import Anneal.InitLemmas
import Anneal.LinearArith

namespace Proof

open Trusted.MirAst Trusted.MirSemantics Anneal.MirWp Anneal.InitLemmas Anneal.LinearArith

/-! ## Constants and basic bit-vector facts -/

private theorem mod_i32 : intWidthModulus .i32 = 4294967296 := rfl
private theorem half_i32 : intWidthHalfModulus .i32 = 2147483648 := rfl
private theorem mod_i64 : intWidthModulus .i64 = 18446744073709551616 := rfl
private theorem half_i64 : intWidthHalfModulus .i64 = 9223372036854775808 := rfl

/-- `BitVec.ofNat` reads back as its value modulo `2 ^ w`. -/
private theorem toNat_ofNat_eq (w n : Nat) : (BitVec.ofNat w n).toNat = n % 2 ^ w := rfl

/-- A bit pattern fixed by `truncateBits w` lies below the modulus of `w`. -/
private theorem toNat_lt_of_trunc {w : IntWidth} {b : BitVec 128}
    (h : truncateBits w b = b) : b.toNat < intWidthModulus w := by
  have h1 := toNat_truncateBits w b
  rw [h] at h1
  rw [h1]
  exact Nat.mod_lt _ (intWidth_modulus_pos w)

private theorem lt32 {b : BitVec 128} (h : truncateBits .i32 b = b) :
    b.toNat < 4294967296 := by
  have h1 := toNat_lt_of_trunc h
  rw [mod_i32] at h1
  exact h1

/-! ## `i32 as i64` -/

/-- `i32 as i64` on a signed scalar: the value is kept and the encoding is fixed by truncation. -/
private theorem cast_i32_i64 (b : BitVec 128) (hb : b.toNat < 4294967296) :
    ∃ y : BitVec 128,
      evalIntToIntCast (.scalar ⟨.i32, true, b⟩) (.int .i64 true) = .ok (.scalar ⟨.i64, true, y⟩) ∧
      decodeScalar ⟨.i64, true, y⟩ = decodeScalar ⟨.i32, true, b⟩ ∧
      truncateBits .i64 y = y := by
  cases Nat.lt_or_ge b.toNat 2147483648 with
  | inl h =>
    have hH32 : b.toNat < intWidthHalfModulus .i32 := by rw [half_i32]; exact h
    have hT : (truncateBits .i64 b).toNat = b.toNat := by
      rw [toNat_truncateBits, mod_i64]
      exact Nat.mod_eq_of_lt (Nat.lt_of_lt_of_le hb (by decide))
    have hH64 : (truncateBits .i64 b).toNat < intWidthHalfModulus .i64 := by
      rw [hT, half_i64]
      exact Nat.lt_of_lt_of_le h (by decide)
    refine ⟨truncateBits .i64 b, evalIntToIntCast_signed_of_nonneg .i32 .i64 true hH32, ?_,
      truncateBits_idem .i64 b⟩
    rw [decodeScalar_signed_of_lt_half hH64, decodeScalar_signed_of_lt_half hH32, hT]
  | inr h =>
    have hG : intWidthHalfModulus .i32 ≤ b.toNat := by rw [half_i32]; exact h
    have hL : b.toNat < intWidthModulus .i32 := by rw [mod_i32]; exact hb
    have hpos : 1 ≤ 4294967296 - b.toNat := Nat.sub_pos_of_lt hb
    have hmod : Nat.mod (4294967296 - b.toNat - 1) 18446744073709551616
        = 4294967296 - b.toNat - 1 :=
      Nat.mod_eq_of_lt (Nat.lt_of_le_of_lt
        (Nat.le_trans (Nat.sub_le (4294967296 - b.toNat) 1) (Nat.sub_le 4294967296 b.toNat))
        (by decide))
    have hA : 4294967296 - b.toNat ≤ 2147483648 := Nat.sub_le_sub_left h 4294967296
    have hvS : 18446744073709551616 - (4294967296 - b.toNat) < 18446744073709551616 :=
      Nat.sub_lt (by decide) (Nat.sub_pos_of_lt hb)
    have hv63 : 9223372036854775808 ≤ 18446744073709551616 - (4294967296 - b.toNat) :=
      Nat.le_trans (by decide) (Nat.sub_le_sub_left hA 18446744073709551616)
    have hle : 4294967296 - b.toNat ≤ 18446744073709551616 :=
      Nat.le_trans (Nat.sub_le _ _) (by decide)
    have hyN : (BitVec.ofNat 128 (18446744073709551616 - (4294967296 - b.toNat))).toNat
        = 18446744073709551616 - (4294967296 - b.toNat) := by
      rw [toNat_ofNat_eq]
      exact Nat.mod_eq_of_lt (Nat.lt_of_lt_of_le hvS (by decide))
    have hL64 : (BitVec.ofNat 128 (18446744073709551616 - (4294967296 - b.toNat))).toNat
        < intWidthModulus .i64 := by
      rw [hyN, mod_i64]
      exact hvS
    have hG64 : intWidthHalfModulus .i64
        ≤ (BitVec.ofNat 128 (18446744073709551616 - (4294967296 - b.toNat))).toNat := by
      rw [hyN, half_i64]
      exact hv63
    refine ⟨BitVec.ofNat 128 (18446744073709551616 - (4294967296 - b.toNat)), ?_, ?_, ?_⟩
    · rw [evalIntToIntCast_signed_of_neg .i32 .i64 true hG hL, mod_i32, mod_i64, hmod,
        Nat.sub_add_cancel hpos]
    · rw [decodeScalar_signed_of_ge_half hG64 hL64, decodeScalar_signed_of_ge_half hG hL, hyN,
        mod_i64, mod_i32, nat_sub_sub_self hle]
    · exact truncateBits_of_toNat_lt hL64

/-! ## Scalar write helpers -/

private theorem write_int (w : IntWidth) (s : Bool) (ls : List LocalSlot) (idx : LocalId)
    (b : BitVec 128) (hT : truncateBits w b = b) (old : Option Val) (ls' : List LocalSlot)
    (hOld : Trusted.MirSemantics.getElem? ls idx = some (.immediate old))
    (hSet : setElem? ls idx (.immediate (some (.scalar ⟨w, s, b⟩))) = some ls') :
    writePlace ls entryMemory idx (.int w s) (.scalar ⟨w, s, b⟩) = .ok (ls', entryMemory) := by
  have hCheck : checkVal (.scalar ⟨w, s, b⟩) (.int w s) = true :=
    checkVal_int_iff.mpr ⟨b, rfl, hT⟩
  unfold writePlace
  rw [ite_bool_false (by rw [hCheck]; rfl), hOld, hSet]

private theorem write_bool (ls : List LocalSlot) (idx : LocalId) (bv : Bool)
    (ls' : List LocalSlot) (old : Option Val)
    (hOld : Trusted.MirSemantics.getElem? ls idx = some (.immediate old))
    (hSet : setElem? ls idx (.immediate (some (.bool bv))) = some ls') :
    writePlace ls entryMemory idx .bool (.bool bv) = .ok (ls', entryMemory) := by
  have hCheck : checkVal (.bool bv) .bool = true := checkVal_bool_iff.mpr ⟨bv, rfl⟩
  unfold writePlace
  rw [ite_bool_false (by rw [hCheck]; rfl), hOld, hSet]

/-! ## Argument shape -/

private theorem valid_args (a b : BitVec 128)
    (ha : truncateBits .i32 a = a) (hb : truncateBits .i32 b = b) :
    ValidEntryArgs Captured.body_0
      [.scalar ⟨.i32, true, a⟩, .scalar ⟨.i32, true, b⟩] := by
  unfold ValidEntryArgs
  change checkArgsMatch [.scalar ⟨.i32, true, a⟩, .scalar ⟨.i32, true, b⟩]
      [.int .i32 true, .int .i32 true] = true
  rw [checkArgsMatch_cons_iff]
  refine ⟨_, _, rfl, checkVal_int_iff.mpr ⟨a, rfl, ha⟩, ?_⟩
  rw [checkArgsMatch_cons_iff]
  exact ⟨_, _, rfl, checkVal_int_iff.mpr ⟨b, rfl, hb⟩, rfl⟩

/-! ## Slot values and shorthands for the symbolic trace -/

/-- An uninitialized immediate slot. -/
private def sNil : LocalSlot := .immediate none

/-- A dead slot. -/
private def sDead : LocalSlot := .dead

private def sI32 (v : BitVec 128) : LocalSlot := .immediate (some (.scalar ⟨.i32, true, v⟩))

private def sI64 (v : BitVec 128) : LocalSlot := .immediate (some (.scalar ⟨.i64, true, v⟩))

private def sBool (v : Bool) : LocalSlot := .immediate (some (.bool v))

/-- An assignment that succeeds at the statement level: the destination is a plain local, the
rvalue evaluates to `val`, and the write succeeds. -/
private theorem evalStatement_assign_ok (body : Body) (frame : FrameState) (mem : MemoryState)
    (cm : CallerMemory) (dst : Place) (rv : Rvalue) (dstTy : MirTy) (val : Val)
    (ls1 ls2 : List LocalSlot) (mem1 mem2 : MemoryState)
    (hDst : dst.projection = []) (hTy : Trusted.MirSemantics.getElem? body.locals dst.localId = some dstTy)
    (hR : evalRvalue body.locals frame.locals mem dstTy rv = .ok (val, ls1, mem1))
    (hW : writePlace ls1 mem1 dst.localId dstTy val = .ok (ls2, mem2)) :
    evalStatement body frame mem cm (.assign dst rv) =
      .step { frames := [{ frame with stmtIdx := frame.stmtIdx + 1, locals := ls2 }],
              callerMem := cm, mem := mem2 } := by
  have hE : (!dst.projection.isEmpty) = false := by rw [hDst]; rfl
  unfold evalStatement
  dsimp only
  rw [hE, ite_eq_right (show ¬ ((false : Bool) = true) by decide), hTy]
  dsimp only
  rw [hR]
  dsimp only
  rw [hW]

/-! ## Statement steps (each its own declaration, so heartbeats are per step)

Built MIR of `can_reserve` (statement index in brackets):
  [0] StorageLive(_3)      [1] StorageLive(_4)      [2] _4 = copy _1
  [3] _3 = move _4 as i64  [4] StorageDead(_4)      [5] StorageLive(_5)
  [6] StorageLive(_6)      [7] _6 = copy _2         [8] _5 = move _6 as i64
  [9] StorageDead(_6)     [10] _0 = Lt(move _3, move _5)
  [11] StorageDead(_5)    [12] StorageDead(_3)      [13] return -/

/-- Statement 2: `_4 = copy _1`. -/
private theorem st2 (a b : BitVec 128) (ha : truncateBits .i32 a = a) :
    evalStep (bodyProg Captured.body_0) 0
      (mkState 0 2 [sNil, sI32 a, sI32 b, sNil, sNil, sDead, sDead]) =
      .step (mkState 0 3 [sNil, sI32 a, sI32 b, sNil, sI32 a, sDead, sDead]) := by
  have hW := write_int .i32 true [sNil, sI32 a, sI32 b, sNil, sNil, sDead, sDead]
    4 a ha none [sNil, sI32 a, sI32 b, sNil, sI32 a, sDead, sDead] rfl rfl
  change (match writePlace _ entryMemory 4 (.int .i32 true) (.scalar ⟨.i32, true, a⟩) with
    | .error k => StepResult.fault k
    | .ok (ls, m) => StepResult.step ({ frames := [{ defId := 0, blockIdx := 0, stmtIdx := 3, locals := ls }], callerMem := ⟨[]⟩, mem := m } : State)) = _
  rw [hW]
  rfl

/-- Statement 3: `_3 = move _4 as i64`. -/
private theorem st3 (a b x : BitVec 128)
    (hX : evalIntToIntCast (.scalar ⟨.i32, true, a⟩) (.int .i64 true) = .ok (.scalar ⟨.i64, true, x⟩))
    (hXt : truncateBits .i64 x = x) :
    evalStep (bodyProg Captured.body_0) 0
      (mkState 0 3 [sNil, sI32 a, sI32 b, sNil, sI32 a, sDead, sDead]) =
      .step (mkState 0 4 [sNil, sI32 a, sI32 b, sI64 x, sNil, sDead, sDead]) := by
  have hR : evalRvalue Captured.body_0.locals
      [sNil, sI32 a, sI32 b, sNil, sI32 a, sDead, sDead] entryMemory
      (.int .i64 true) (.cast .intToInt (.move ⟨4, []⟩) (.int .i64 true)) =
      .ok (.scalar ⟨.i64, true, x⟩,
        [sNil, sI32 a, sI32 b, sNil, sNil, sDead, sDead], entryMemory) := by
    unfold evalRvalue
    change (match evalIntToIntCast (.scalar ⟨.i32, true, a⟩) (.int .i64 true) with
      | .error k => Except.error k
      | .ok res => Except.ok (res,
          [sNil, sI32 a, sI32 b, sNil, sNil, sDead, sDead], entryMemory)) = _
    rw [hX]
  have hW := write_int .i64 true [sNil, sI32 a, sI32 b, sNil, sNil, sDead, sDead]
    3 x hXt none [sNil, sI32 a, sI32 b, sI64 x, sNil, sDead, sDead] rfl rfl
  have hE := evalStatement_assign_ok Captured.body_0 { defId := 0, blockIdx := 0, stmtIdx := 3, locals := [sNil, sI32 a, sI32 b, sNil, sI32 a, sDead, sDead] } entryMemory ⟨[]⟩
    ⟨3, []⟩ (.cast .intToInt (.move ⟨4, []⟩) (.int .i64 true)) (.int .i64 true) (.scalar ⟨.i64, true, x⟩) [sNil, sI32 a, sI32 b, sNil, sNil, sDead, sDead] [sNil, sI32 a, sI32 b, sI64 x, sNil, sDead, sDead] entryMemory entryMemory rfl rfl hR hW
  change attachCallers [] (evalStatement Captured.body_0 { defId := 0, blockIdx := 0, stmtIdx := 3, locals := [sNil, sI32 a, sI32 b, sNil, sI32 a, sDead, sDead] } entryMemory ⟨[]⟩
    (.assign ⟨3, []⟩ (.cast .intToInt (.move ⟨4, []⟩) (.int .i64 true)))) = _
  rw [hE]
  rfl

/-- Statement 7: `_6 = copy _2`. -/
private theorem st7 (a b x : BitVec 128) (hb : truncateBits .i32 b = b) :
    evalStep (bodyProg Captured.body_0) 0
      (mkState 0 7 [sNil, sI32 a, sI32 b, sI64 x, sDead, sNil, sNil]) =
      .step (mkState 0 8 [sNil, sI32 a, sI32 b, sI64 x, sDead, sNil, sI32 b]) := by
  have hW := write_int .i32 true [sNil, sI32 a, sI32 b, sI64 x, sDead, sNil, sNil]
    6 b hb none [sNil, sI32 a, sI32 b, sI64 x, sDead, sNil, sI32 b] rfl rfl
  change (match writePlace _ entryMemory 6 (.int .i32 true) (.scalar ⟨.i32, true, b⟩) with
    | .error k => StepResult.fault k
    | .ok (ls, m) => StepResult.step ({ frames := [{ defId := 0, blockIdx := 0, stmtIdx := 8, locals := ls }], callerMem := ⟨[]⟩, mem := m } : State)) = _
  rw [hW]
  rfl

/-- Statement 8: `_5 = move _6 as i64`. -/
private theorem st8 (a b x y : BitVec 128)
    (hY : evalIntToIntCast (.scalar ⟨.i32, true, b⟩) (.int .i64 true) = .ok (.scalar ⟨.i64, true, y⟩))
    (hYt : truncateBits .i64 y = y) :
    evalStep (bodyProg Captured.body_0) 0
      (mkState 0 8 [sNil, sI32 a, sI32 b, sI64 x, sDead, sNil, sI32 b]) =
      .step (mkState 0 9 [sNil, sI32 a, sI32 b, sI64 x, sDead, sI64 y, sNil]) := by
  have hR : evalRvalue Captured.body_0.locals
      [sNil, sI32 a, sI32 b, sI64 x, sDead, sNil, sI32 b] entryMemory
      (.int .i64 true) (.cast .intToInt (.move ⟨6, []⟩) (.int .i64 true)) =
      .ok (.scalar ⟨.i64, true, y⟩,
        [sNil, sI32 a, sI32 b, sI64 x, sDead, sNil, sNil], entryMemory) := by
    unfold evalRvalue
    change (match evalIntToIntCast (.scalar ⟨.i32, true, b⟩) (.int .i64 true) with
      | .error k => Except.error k
      | .ok res => Except.ok (res,
          [sNil, sI32 a, sI32 b, sI64 x, sDead, sNil, sNil], entryMemory)) = _
    rw [hY]
  have hW := write_int .i64 true [sNil, sI32 a, sI32 b, sI64 x, sDead, sNil, sNil]
    5 y hYt none [sNil, sI32 a, sI32 b, sI64 x, sDead, sI64 y, sNil] rfl rfl
  have hE := evalStatement_assign_ok Captured.body_0 { defId := 0, blockIdx := 0, stmtIdx := 8, locals := [sNil, sI32 a, sI32 b, sI64 x, sDead, sNil, sI32 b] } entryMemory ⟨[]⟩
    ⟨5, []⟩ (.cast .intToInt (.move ⟨6, []⟩) (.int .i64 true)) (.int .i64 true) (.scalar ⟨.i64, true, y⟩) [sNil, sI32 a, sI32 b, sI64 x, sDead, sNil, sNil] [sNil, sI32 a, sI32 b, sI64 x, sDead, sI64 y, sNil] entryMemory entryMemory rfl rfl hR hW
  change attachCallers [] (evalStatement Captured.body_0 { defId := 0, blockIdx := 0, stmtIdx := 8, locals := [sNil, sI32 a, sI32 b, sI64 x, sDead, sNil, sI32 b] } entryMemory ⟨[]⟩
    (.assign ⟨5, []⟩ (.cast .intToInt (.move ⟨6, []⟩) (.int .i64 true)))) = _
  rw [hE]
  rfl

/-- Statement 10: `_0 = Lt(move _3, move _5)` on `i64`, with the decoded comparison. -/
private theorem st10 (a b x y : BitVec 128)
    (hXd : decodeScalar ⟨.i64, true, x⟩ = decodeScalar ⟨.i32, true, a⟩)
    (hYd : decodeScalar ⟨.i64, true, y⟩ = decodeScalar ⟨.i32, true, b⟩) :
    evalStep (bodyProg Captured.body_0) 0
      (mkState 0 10 [sNil, sI32 a, sI32 b, sI64 x, sDead, sI64 y, sDead]) =
      .step (mkState 0 11 [sBool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)),
        sI32 a, sI32 b, sNil, sDead, sNil, sDead]) := by
  have hR : evalRvalue Captured.body_0.locals
      [sNil, sI32 a, sI32 b, sI64 x, sDead, sI64 y, sDead] entryMemory
      .bool (.binaryOp .lt (.move ⟨3, []⟩) (.move ⟨5, []⟩)) =
      .ok (.bool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)),
        [sNil, sI32 a, sI32 b, sNil, sDead, sNil, sDead], entryMemory) := by
    have hL : evalPrimitiveOperand Captured.body_0.locals
        [sNil, sI32 a, sI32 b, sI64 x, sDead, sI64 y, sDead] entryMemory
        (.move ⟨3, []⟩) = .ok (.scalar ⟨.i64, true, x⟩,
          [sNil, sI32 a, sI32 b, sNil, sDead, sI64 y, sDead], entryMemory) := rfl
    have hR2 : evalPrimitiveOperand Captured.body_0.locals
        [sNil, sI32 a, sI32 b, sNil, sDead, sI64 y, sDead] entryMemory
        (.move ⟨5, []⟩) = .ok (.scalar ⟨.i64, true, y⟩,
          [sNil, sI32 a, sI32 b, sNil, sDead, sNil, sDead], entryMemory) := rfl
    unfold evalRvalue
    dsimp only
    rw [hL]
    dsimp only
    rw [hR2]
    dsimp only
    rw [(evalBinOp_cmp_eq .i64 true x y).2.2.1, hXd, hYd]
  have hW := write_bool [sNil, sI32 a, sI32 b, sNil, sDead, sNil, sDead] 0
    (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩))
    [sBool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)),
      sI32 a, sI32 b, sNil, sDead, sNil, sDead] none rfl rfl
  have hE := evalStatement_assign_ok Captured.body_0 { defId := 0, blockIdx := 0, stmtIdx := 10, locals := [sNil, sI32 a, sI32 b, sI64 x, sDead, sI64 y, sDead] } entryMemory ⟨[]⟩
    ⟨0, []⟩ (.binaryOp .lt (.move ⟨3, []⟩) (.move ⟨5, []⟩)) .bool
    (.bool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)))
    [sNil, sI32 a, sI32 b, sNil, sDead, sNil, sDead]
    [sBool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)),
      sI32 a, sI32 b, sNil, sDead, sNil, sDead] entryMemory entryMemory rfl rfl hR hW
  change attachCallers [] (evalStatement Captured.body_0 { defId := 0, blockIdx := 0, stmtIdx := 10, locals := [sNil, sI32 a, sI32 b, sI64 x, sDead, sI64 y, sDead] } entryMemory ⟨[]⟩
    (.assign ⟨0, []⟩ (.binaryOp .lt (.move ⟨3, []⟩) (.move ⟨5, []⟩)))) = _
  rw [hE]
  rfl

/-! ## Symbolic execution of the captured body -/

/-- The body, given the widened operands x, y of a, b, returns
`decide (a < b)` in the decoded sense. The statement steps are separate declarations; the
StorageLive/StorageDead steps are `rfl` on closed slot lists. -/
private theorem executes_core (a b x y : BitVec 128)
    (ha : truncateBits .i32 a = a) (hb : truncateBits .i32 b = b)
    (hX : evalIntToIntCast (.scalar ⟨.i32, true, a⟩) (.int .i64 true) = .ok (.scalar ⟨.i64, true, x⟩))
    (hXt : truncateBits .i64 x = x) (hXd : decodeScalar ⟨.i64, true, x⟩ = decodeScalar ⟨.i32, true, a⟩)
    (hY : evalIntToIntCast (.scalar ⟨.i32, true, b⟩) (.int .i64 true) = .ok (.scalar ⟨.i64, true, y⟩))
    (hYt : truncateBits .i64 y = y) (hYd : decodeScalar ⟨.i64, true, y⟩ = decodeScalar ⟨.i32, true, b⟩) :
    Executes Captured.body_0
      (mkState 0 0 (initLocalsLoop Captured.body_0
        [.scalar ⟨.i32, true, a⟩, .scalar ⟨.i32, true, b⟩]
        0 Captured.body_0.locals))
      (.bool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩))) := by
  have hInit : initLocalsLoop Captured.body_0
      [.scalar ⟨.i32, true, a⟩, .scalar ⟨.i32, true, b⟩]
      0 Captured.body_0.locals =
      [sNil, sI32 a, sI32 b, sDead, sDead, sDead, sDead] := rfl
  rw [hInit]
  have S0 : evalStep (bodyProg Captured.body_0) 0
      (mkState 0 0 [sNil, sI32 a, sI32 b, sDead, sDead, sDead, sDead]) =
      .step (mkState 0 1 [sNil, sI32 a, sI32 b, sNil, sDead, sDead, sDead]) := rfl
  have S1 : evalStep (bodyProg Captured.body_0) 0
      (mkState 0 1 [sNil, sI32 a, sI32 b, sNil, sDead, sDead, sDead]) =
      .step (mkState 0 2 [sNil, sI32 a, sI32 b, sNil, sNil, sDead, sDead]) := rfl
  have S2 := st2 a b ha
  have S3 := st3 a b x hX hXt
  have S4 : evalStep (bodyProg Captured.body_0) 0
      (mkState 0 4 [sNil, sI32 a, sI32 b, sI64 x, sNil, sDead, sDead]) =
      .step (mkState 0 5 [sNil, sI32 a, sI32 b, sI64 x, sDead, sDead, sDead]) := rfl
  have S5 : evalStep (bodyProg Captured.body_0) 0
      (mkState 0 5 [sNil, sI32 a, sI32 b, sI64 x, sDead, sDead, sDead]) =
      .step (mkState 0 6 [sNil, sI32 a, sI32 b, sI64 x, sDead, sNil, sDead]) := rfl
  have S6 : evalStep (bodyProg Captured.body_0) 0
      (mkState 0 6 [sNil, sI32 a, sI32 b, sI64 x, sDead, sNil, sDead]) =
      .step (mkState 0 7 [sNil, sI32 a, sI32 b, sI64 x, sDead, sNil, sNil]) := rfl
  have S7 := st7 a b x hb
  have S8 := st8 a b x y hY hYt
  have S9 : evalStep (bodyProg Captured.body_0) 0
      (mkState 0 9 [sNil, sI32 a, sI32 b, sI64 x, sDead, sI64 y, sNil]) =
      .step (mkState 0 10 [sNil, sI32 a, sI32 b, sI64 x, sDead, sI64 y, sDead]) := rfl
  have S10 := st10 a b x y hXd hYd
  have S11 : evalStep (bodyProg Captured.body_0) 0
      (mkState 0 11 [sBool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)),
        sI32 a, sI32 b, sNil, sDead, sNil, sDead]) =
      .step (mkState 0 12 [sBool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)),
        sI32 a, sI32 b, sNil, sDead, sDead, sDead]) := rfl
  have S12 : evalStep (bodyProg Captured.body_0) 0
      (mkState 0 12 [sBool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)),
        sI32 a, sI32 b, sNil, sDead, sDead, sDead]) =
      .step (mkState 0 13 [sBool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)),
        sI32 a, sI32 b, sDead, sDead, sDead, sDead]) := rfl
  have SRet : evalStep (bodyProg Captured.body_0) 0
      (mkState 0 13 [sBool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)),
        sI32 a, sI32 b, sDead, sDead, sDead, sDead]) =
      .done (.returned ⟨.bool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)), ⟨[]⟩⟩) := rfl
  exact .next S0 (.next S1 (.next S2 (.next S3 (.next S4 (.next S5 (.next S6 (.next S7
    (.next S8 (.next S9 (.next S10 (.next S11 (.next S12 (.ret SRet)))))))))))))

/-- The wrapper: widen the operands with `i32 as i64` and apply the core trace. -/
private theorem executes_stock (a b : BitVec 128)
    (ha : truncateBits .i32 a = a) (hb : truncateBits .i32 b = b) :
    Executes Captured.body_0
      (mkState 0 0 (initLocalsLoop Captured.body_0
        [.scalar ⟨.i32, true, a⟩, .scalar ⟨.i32, true, b⟩]
        0 Captured.body_0.locals))
      (.bool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩))) := by
  let ⟨x, hX, hXd, hXt⟩ := cast_i32_i64 a (lt32 ha)
  let ⟨y, hY, hYd, hYt⟩ := cast_i32_i64 b (lt32 hb)
  exact executes_core a b x y ha hb hX hXt hXd hY hYt hYd

/-! ## Expected claim -/

public theorem verify : Expected.claim := by
  refine ⟨rfl, rfl, rfl, rfl, rfl, rfl, ?_, ?_⟩
  · intro defId body found
    cases defId with
    | zero =>
      injection found with hEq
      subst hEq
      refine bodyVerified_of_safe rfl rfl (fun args valid _ => ?_)
      unfold ValidEntryArgs at valid
      change checkArgsMatch args [.int .i32 true, .int .i32 true] = true at valid
      rw [checkArgsMatch_cons_iff] at valid
      let ⟨v₁, rest₁, hCons₁, hv₁, hRest₁⟩ := valid
      rw [checkArgsMatch_cons_iff] at hRest₁
      let ⟨v₂, rest₂, hCons₂, hv₂, hNil⟩ := hRest₁
      rw [checkArgsMatch_nil_iff] at hNil
      subst hCons₁; subst hCons₂; subst hNil
      rw [checkVal_int_iff] at hv₁ hv₂
      let ⟨a, hEqA, hA⟩ := hv₁
      let ⟨b, hEqB, hB⟩ := hv₂
      subst hEqA; subst hEqB
      exact executes_safe (executes_stock a b hA hB)
    | succ id => cases found
  · refine ⟨Captured.body_0, rfl, fun a b ha hb => ?_⟩
    exact behavior_of_returns rfl rfl (valid_args a b ha hb)
      (executes_returns (executes_stock a b ha hb))

end Proof
