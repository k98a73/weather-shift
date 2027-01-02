"""Bounded explicit-state checker for Events::update and Events::delete."""
from __future__ import annotations

from collections import deque
from pathlib import Path
import sys
from typing import NamedTuple


def locks_on_read():
    source = Path("src/infrastructure/database/events.rs").read_text()
    body = source.split("pub async fn lock_event(", 1)[1].split("pub async fn", 1)[0]
    sql = " ".join(body.split('"')[1].split())
    clause = sql.partition(" FROM events WHERE id = $1")[1:]
    if not clause[0] or clause[1] not in ("", " FOR NO KEY UPDATE", " FOR UPDATE"):
        raise SystemExit("lock_event の SQL とモデルの対応を確認してください")
    return bool(clause[1])


# A row is the set of changed columns. None means the event was deleted.
class State(NamedTuple):
    row: frozenset | None
    owner: int | None
    phases: tuple
    snapshots: tuple
    expected: frozenset | None


def step(state, i, action, locking):
    row, owner, phases, snapshots, expected = state
    phases, snapshots = list(phases), list(snapshots)
    phase = phases[i]
    if phase == "done":
        return
    if phase == "read":
        if locking and owner is not None:
            return
        if row is None:
            phases[i] = "done"
        else:
            if locking:
                owner = i
            snapshots[i] = row
            phases[i] = "write"
    elif phase == "write":
        if owner is not None and owner != i:
            return
        if row is not None:
            owner = i
            snapshots[i] = None if action == "delete" else snapshots[i] | {action}
        phases[i] = "commit"
    else:
        # A zero-row UPDATE/DELETE also returns Ok. Only a writer holding
        # the row lock has a pending change to publish.
        if owner == i:
            row = snapshots[i]
            owner = None
        if expected is not None and action != "delete":
            expected = expected | {action}
        else:
            expected = None
        phases[i] = "done"
    return State(row, owner, tuple(phases), tuple(snapshots), expected)


def check(actions, locking):
    n = len(actions)
    start = State(frozenset(), None, ("read",) * n, (None,) * n, frozenset())
    queue = deque([(start, [])])
    seen = {start}
    while queue:
        state, trace = queue.popleft()
        enabled = False
        for i, action in enumerate(actions):
            following = step(state, i, action, locking)
            if following is None:
                continue
            enabled = True
            phase = state.phases[i]
            path = trace + [f"{i + 1}.{action} {phase}"]
            if phase == "commit" and state.expected is None:
                return "削除済みのイベントで成功: " + " → ".join(path)
            if following.row != following.expected:
                missing = sorted(following.expected - following.row)
                return f"更新消失 {missing}: " + " → ".join(path)
            if following not in seen:
                seen.add(following)
                queue.append((following, path))
        if not enabled and state.phases != ("done",) * n:
            raise SystemExit(f"モデルが途中で停止: {trace}")
    print(f"OK {actions}: {len(seen)} states")


if __name__ == "__main__":
    lock = locks_on_read()
    failed = False
    for operations in [
        ("name", "description"),
        ("name", "delete"),
        ("delete", "delete"),
        ("name", "description", "latitude"),
        ("name", "description", "delete"),
        ("name", "delete", "delete"),
        ("delete", "delete", "delete"),
    ]:
        error = check(operations, lock)
        if error:
            print(operations, error, file=sys.stderr)
            failed = True
    sys.exit(int(failed))
