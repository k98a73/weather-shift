-- Proof of `can_reserve` (verification/anneal/src/lib.rs) against the captured MIR in
-- `Captured.program` and the specification in `Spec.specs`.
--
-- The structure follows the Profile v1 proof of `stock_addition_fits` in fresh-latch
-- (verification/anneal/proof/Proof.lean).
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
  [0] StorageLive(_3)      [1] _3 = copy _1         [2] StorageLive(_4)
  [3] _4 = copy _2         [4] _0 = Lt(move _3, move _4)
  [5] StorageDead(_4)      [6] StorageDead(_3)      [7] return -/

/-- Statement 1: `_3 = copy _1`. -/
private theorem st1 (a b : BitVec 128) (ha : truncateBits .i32 a = a) :
    evalStep (bodyProg Captured.body_0) 0
      (mkState 0 1 [sNil, sI32 a, sI32 b, sNil, sDead]) =
      .step (mkState 0 2 [sNil, sI32 a, sI32 b, sI32 a, sDead]) := by
  have hW := write_int .i32 true [sNil, sI32 a, sI32 b, sNil, sDead]
    3 a ha none [sNil, sI32 a, sI32 b, sI32 a, sDead] rfl rfl
  change (match writePlace _ entryMemory 3 (.int .i32 true) (.scalar ⟨.i32, true, a⟩) with
    | .error k => StepResult.fault k
    | .ok (ls, m) => StepResult.step ({ frames := [{ defId := 0, blockIdx := 0, stmtIdx := 2, locals := ls }], callerMem := ⟨[]⟩, mem := m } : State)) = _
  rw [hW]
  rfl

/-- Statement 3: `_4 = copy _2`. -/
private theorem st3 (a b : BitVec 128) (hb : truncateBits .i32 b = b) :
    evalStep (bodyProg Captured.body_0) 0
      (mkState 0 3 [sNil, sI32 a, sI32 b, sI32 a, sNil]) =
      .step (mkState 0 4 [sNil, sI32 a, sI32 b, sI32 a, sI32 b]) := by
  have hW := write_int .i32 true [sNil, sI32 a, sI32 b, sI32 a, sNil]
    4 b hb none [sNil, sI32 a, sI32 b, sI32 a, sI32 b] rfl rfl
  change (match writePlace _ entryMemory 4 (.int .i32 true) (.scalar ⟨.i32, true, b⟩) with
    | .error k => StepResult.fault k
    | .ok (ls, m) => StepResult.step ({ frames := [{ defId := 0, blockIdx := 0, stmtIdx := 4, locals := ls }], callerMem := ⟨[]⟩, mem := m } : State)) = _
  rw [hW]
  rfl

/-- Statement 4: `_0 = Lt(move _3, move _4)` on `i32`, with the decoded comparison. -/
private theorem st4 (a b : BitVec 128) :
    evalStep (bodyProg Captured.body_0) 0
      (mkState 0 4 [sNil, sI32 a, sI32 b, sI32 a, sI32 b]) =
      .step (mkState 0 5 [sBool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)), sI32 a, sI32 b, sNil, sNil]) := by
  have hR : evalRvalue Captured.body_0.locals
      [sNil, sI32 a, sI32 b, sI32 a, sI32 b] entryMemory
      .bool (.binaryOp .lt (.move ⟨3, []⟩) (.move ⟨4, []⟩)) =
      .ok (.bool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)),
        [sNil, sI32 a, sI32 b, sNil, sNil], entryMemory) := by
    have hL : evalPrimitiveOperand Captured.body_0.locals
        [sNil, sI32 a, sI32 b, sI32 a, sI32 b] entryMemory
        (.move ⟨3, []⟩) = .ok (.scalar ⟨.i32, true, a⟩,
          [sNil, sI32 a, sI32 b, sNil, sI32 b], entryMemory) := rfl
    have hR2 : evalPrimitiveOperand Captured.body_0.locals
        [sNil, sI32 a, sI32 b, sNil, sI32 b] entryMemory
        (.move ⟨4, []⟩) = .ok (.scalar ⟨.i32, true, b⟩,
          [sNil, sI32 a, sI32 b, sNil, sNil], entryMemory) := rfl
    unfold evalRvalue
    dsimp only
    rw [hL]
    dsimp only
    rw [hR2]
    dsimp only
    rw [(evalBinOp_cmp_eq .i32 true a b).2.2.1]
  have hW := write_bool [sNil, sI32 a, sI32 b, sNil, sNil] 0
    (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩))
    [sBool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)), sI32 a, sI32 b, sNil, sNil] none rfl rfl
  have hE := evalStatement_assign_ok Captured.body_0 { defId := 0, blockIdx := 0, stmtIdx := 4, locals := [sNil, sI32 a, sI32 b, sI32 a, sI32 b] } entryMemory ⟨[]⟩
    ⟨0, []⟩ (.binaryOp .lt (.move ⟨3, []⟩) (.move ⟨4, []⟩)) .bool
    (.bool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)))
    [sNil, sI32 a, sI32 b, sNil, sNil]
    [sBool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)), sI32 a, sI32 b, sNil, sNil] entryMemory entryMemory rfl rfl hR hW
  change attachCallers [] (evalStatement Captured.body_0 { defId := 0, blockIdx := 0, stmtIdx := 4, locals := [sNil, sI32 a, sI32 b, sI32 a, sI32 b] } entryMemory ⟨[]⟩
    (.assign ⟨0, []⟩ (.binaryOp .lt (.move ⟨3, []⟩) (.move ⟨4, []⟩)))) = _
  rw [hE]
  rfl

/-! ## Symbolic execution of the captured body -/

/-- The body returns `decide (a < b)` in the decoded sense. The statement steps are separate
declarations; the StorageLive/StorageDead steps are `rfl` on closed slot lists. -/
private theorem executes_stock (a b : BitVec 128)
    (ha : truncateBits .i32 a = a) (hb : truncateBits .i32 b = b) :
    Executes Captured.body_0
      (mkState 0 0 (initLocalsLoop Captured.body_0
        [.scalar ⟨.i32, true, a⟩, .scalar ⟨.i32, true, b⟩]
        0 Captured.body_0.locals))
      (.bool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩))) := by
  have hInit : initLocalsLoop Captured.body_0
      [.scalar ⟨.i32, true, a⟩, .scalar ⟨.i32, true, b⟩]
      0 Captured.body_0.locals =
      [sNil, sI32 a, sI32 b, sDead, sDead] := rfl
  rw [hInit]
  have S0 : evalStep (bodyProg Captured.body_0) 0
      (mkState 0 0 [sNil, sI32 a, sI32 b, sDead, sDead]) =
      .step (mkState 0 1 [sNil, sI32 a, sI32 b, sNil, sDead]) := rfl
  have S1 := st1 a b ha
  have S2 : evalStep (bodyProg Captured.body_0) 0
      (mkState 0 2 [sNil, sI32 a, sI32 b, sI32 a, sDead]) =
      .step (mkState 0 3 [sNil, sI32 a, sI32 b, sI32 a, sNil]) := rfl
  have S3 := st3 a b hb
  have S4 := st4 a b
  have S5 : evalStep (bodyProg Captured.body_0) 0
      (mkState 0 5 [sBool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)), sI32 a, sI32 b, sNil, sNil]) =
      .step (mkState 0 6 [sBool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)), sI32 a, sI32 b, sNil, sDead]) := rfl
  have S6 : evalStep (bodyProg Captured.body_0) 0
      (mkState 0 6 [sBool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)), sI32 a, sI32 b, sNil, sDead]) =
      .step (mkState 0 7 [sBool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)), sI32 a, sI32 b, sDead, sDead]) := rfl
  have SRet : evalStep (bodyProg Captured.body_0) 0
      (mkState 0 7 [sBool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)), sI32 a, sI32 b, sDead, sDead]) =
      .done (.returned ⟨.bool (decide (decodeScalar ⟨.i32, true, a⟩ < decodeScalar ⟨.i32, true, b⟩)), ⟨[]⟩⟩) := rfl
  exact .next S0 (.next S1 (.next S2 (.next S3 (.next S4 (.next S5 (.next S6 (.ret SRet)))))))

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
