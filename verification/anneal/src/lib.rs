//! Pure model of the reservation capacity check described in `docs/design/concurrency-control.md`.
//!
//! The design accepts a reservation only when `reserved_count < capacity`, which it checks in
//! SQL as part of `UPDATE event_slots SET reserved_count = reserved_count + 1 WHERE ... AND
//! reserved_count < capacity`. This function states the same predicate.
//!
//! This is not linked to the SQL or to the application code. Anneal checks only this function.

/// Returns whether one more reservation fits: `reserved_count < capacity`.
pub fn can_reserve(reserved_count: i32, capacity: i32) -> bool {
    reserved_count < capacity
}

#[cfg(test)]
mod tests {
    use super::can_reserve;

    #[test]
    fn rejects_when_no_slot_is_left() {
        assert!(!can_reserve(0, 0));
        assert!(!can_reserve(1, 1));
        assert!(!can_reserve(100, 100));
    }

    #[test]
    fn accepts_when_one_slot_is_left() {
        assert!(can_reserve(0, 1));
        assert!(can_reserve(99, 100));
    }

    #[test]
    fn rejects_when_over_capacity() {
        assert!(!can_reserve(3, 2));
        assert!(!can_reserve(1, 0));
    }

    #[test]
    fn follows_the_sql_comparison_for_negative_values() {
        assert!(can_reserve(-1, 0));
        assert!(!can_reserve(0, -1));
        assert!(!can_reserve(-1, -1));
    }

    #[test]
    fn does_not_overflow_at_the_i32_limits() {
        assert!(can_reserve(i32::MAX - 1, i32::MAX));
        assert!(!can_reserve(i32::MAX, i32::MAX));
        assert!(!can_reserve(i32::MAX, i32::MIN));
        assert!(can_reserve(i32::MIN, i32::MAX));
    }

    #[test]
    fn matches_the_remaining_capacity_across_boundaries() {
        for capacity in [i32::MIN, -1, 0, 1, 100, i32::MAX] {
            for offset in -128..=128 {
                let reserved = capacity.saturating_add(offset);
                let remaining = i64::from(capacity) - i64::from(reserved);
                assert_eq!(can_reserve(reserved, capacity), remaining >= 1);
            }
        }
    }

    #[test]
    fn true_result_leaves_count_within_capacity() {
        for reserved in -3..=3 {
            for capacity in -3..=3 {
                if can_reserve(reserved, capacity) {
                    // Over the integers, `reserved + 1 <= capacity` is `reserved < capacity`.
                    assert!(
                        reserved < capacity,
                        "reserved={reserved} capacity={capacity}"
                    );
                }
            }
        }
    }
}
