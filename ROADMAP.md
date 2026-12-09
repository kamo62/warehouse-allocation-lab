# Roadmap (8–15 hour starter)

Build the allocation case into an auditable reservation recommendation tool. Keep already-picked quantities protected and keep each step independently checkable.

1. Add partial orders, multiple locations, units of measure, lot restrictions, and invalid-date handling. Acceptance: FEFO chooses the earliest eligible lot, excludes an expired lot, and leaves an explicit shortage when eligible supply is insufficient.
2. Add a global order-to-lot allocator with an explicit objective: maximize on-time filled quantity, then minimize expiry risk. Acceptance: for a small two-lot/three-order fixture, its result matches exhaustive enumeration and it never changes pinned picks.
3. Reconcile stock.quant reservations against stock.move and stock.move.line. Acceptance: picked lines remain byte-for-byte unchanged in a before/after fixture; unpicked holds can be reconsidered; an inconsistent reserved balance is reported.
4. Model inventory count corrections with approval state, count date, location, and audit reference. Acceptance: an unapproved correction is ignored with a reason; an approved correction updates availability once and preserves the raw source row.
5. Add a read-only Odoo JSON-2 adapter with per-database field discovery. Acceptance: recorded API fixtures pass contract tests for the four required models; missing module-dependent expiration fields return a clear capability warning.
6. Add a browser review flow for allocations and shortages. Acceptance: a reviewer can inspect lot expiry, correction, and pinned picks before exporting a proposed allocation.

These are future acceptance checks and are not implemented by this starter.
