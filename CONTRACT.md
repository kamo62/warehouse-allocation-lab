# Vendor contract and fixture boundary

## Contract coverage

The vendor-shaped file demonstrates the Odoo 19 JSON-2 route/body pattern described by [Odoo's External JSON-2 API documentation](https://www.odoo.com/documentation/19.0/developer/reference/external_api.html). Odoo's dynamic model docs are specific to the target database, so discover and validate the live contract at that instance's /doc page before writing an adapter.

The documented model fields are from the official Odoo 19 Community source:

- stock.quant in [stock_quant.py](https://github.com/odoo/odoo/blob/19.0/addons/stock/models/stock_quant.py)
- stock.lot in [stock_lot.py](https://github.com/odoo/odoo/blob/19.0/addons/stock/models/stock_lot.py)
- stock.move in [stock_move.py](https://github.com/odoo/odoo/blob/19.0/addons/stock/models/stock_move.py)
- stock.move.line in [stock_move_line.py](https://github.com/odoo/odoo/blob/19.0/addons/stock/models/stock_move_line.py)

Shown field names include product_id, location_id, lot_id, quantity, reserved_quantity, inventory_quantity, expiration_date, product_uom_qty, location_dest_id, move_id, and picked. expiration_date is supplied by Odoo's product-expiry feature in [production_lot.py](https://github.com/odoo/odoo/blob/19.0/addons/product_expiry/models/production_lot.py), so it is module-dependent rather than guaranteed in every database.

## Exact documented versus illustrative

The file labels documented vendor field names separately from teaching-only envelope keys. The lot names, stock counts, order records, correction record, due dates, and allocation outcomes are synthetic lab inputs. The fixture's correction row is not an Odoo model and does not claim to reproduce Odoo's count application workflow.

The tab-separated fixtures/case.tsv file is the small offline CLI contract, not a vendor export. The CLI intentionally consumes this contract instead of implying full JSON or ORM compatibility.
