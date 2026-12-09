# Warehouse Allocation Lab

An 8–15 hour offline Rust starter for a small lot-aware order allocation case. It applies one inventory correction, skips a lot that expires before the order need date, protects an existing picked allocation, and reports the remaining shortage.

## Run offline

    cargo test --offline --locked
    cargo run --offline --locked
    cargo run --offline --locked -- fixtures/case.tsv

The CLI reads the checked-in case. The project uses only the Rust standard library; it makes no network calls and needs no service or key.

## Case and contract

The fixture has two lots, three orders, a one-unit count correction, and one already-picked allocation. New allocations use expiry date then lot ID as a simple FEFO order. A lot is eligible only when its expiry date is on or after an order's need date.

fixtures/expected.txt records the expected output. fixtures/odoo19_vendor_sample.json shows an Odoo JSON-2 read shape with synthetic records. CONTRACT.md documents the boundary between exact documented Odoo field names and illustrative data. All names, IDs, quantities, and dates are synthetic.

The sample covers stock.quant, stock.lot, stock.move, and stock.move.line. It does not connect to Odoo.

## Starter limits

This case uses integer units and ISO calendar dates. A correction is applied to the lot quantity before allocation; this is a scenario rule, not a complete Odoo inventory-adjustment workflow. Reserved quantities are treated as unavailable, and existing picked quantities are treated as fixed. See ROADMAP.md for future reservation reconciliation, adjustment evidence, and adapter work.

## License

MIT. See LICENSE.
