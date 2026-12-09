use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug)]
struct Lot {
    id: String,
    quantity: i32,
    reserved: i32,
    expiry: String,
    correction: i32,
    correction_ref: Option<String>,
}

#[derive(Clone, Debug)]
struct Order {
    id: String,
    demand: u32,
    due: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Allocation {
    order: String,
    lot: String,
    quantity: u32,
    pinned: bool,
}

#[derive(Debug)]
struct Scenario {
    lots: BTreeMap<String, Lot>,
    orders: Vec<Order>,
    picked: Vec<Allocation>,
}

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    corrections: Vec<(String, i32, i32, String)>,
    pinned: Vec<Allocation>,
    new_allocations: Vec<Allocation>,
    shortages: Vec<(String, u32)>,
}

fn parse_case(input: &str) -> Result<Scenario, String> {
    let mut scenario = Scenario {
        lots: BTreeMap::new(),
        orders: Vec::new(),
        picked: Vec::new(),
    };
    for (line_no, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split_whitespace().collect();
        let invalid = || format!("line {}: invalid record", line_no + 1);
        match fields.as_slice() {
            ["lot", id, quantity, reserved, expiry] => {
                let quantity = quantity.parse::<i32>().map_err(|_| invalid())?;
                let reserved = reserved.parse::<i32>().map_err(|_| invalid())?;
                scenario.lots.insert(
                    (*id).to_string(),
                    Lot {
                        id: (*id).to_string(),
                        quantity,
                        reserved,
                        expiry: (*expiry).to_string(),
                        correction: 0,
                        correction_ref: None,
                    },
                );
            }
            ["correction", id, delta, reference] => {
                let lot = scenario.lots.get_mut(*id).ok_or_else(invalid)?;
                lot.correction = delta.parse::<i32>().map_err(|_| invalid())?;
                lot.correction_ref = Some((*reference).to_string());
            }
            ["order", id, demand, due] => scenario.orders.push(Order {
                id: (*id).to_string(),
                demand: demand.parse::<u32>().map_err(|_| invalid())?,
                due: (*due).to_string(),
            }),
            ["picked", order, lot, quantity] => scenario.picked.push(Allocation {
                order: (*order).to_string(),
                lot: (*lot).to_string(),
                quantity: quantity.parse::<u32>().map_err(|_| invalid())?,
                pinned: true,
            }),
            _ => return Err(invalid()),
        }
    }
    if scenario.lots.is_empty() || scenario.orders.is_empty() {
        return Err("case requires lots and orders".to_string());
    }
    Ok(scenario)
}

fn evaluate(scenario: &Scenario) -> Result<Outcome, String> {
    let mut pinned_by_order: BTreeMap<String, u32> = BTreeMap::new();
    let mut pinned_by_lot: BTreeMap<String, u32> = BTreeMap::new();
    for allocation in &scenario.picked {
        if !scenario
            .orders
            .iter()
            .any(|order| order.id == allocation.order)
        {
            return Err(format!(
                "picked allocation references unknown order {}",
                allocation.order
            ));
        }
        if !scenario.lots.contains_key(&allocation.lot) {
            return Err(format!(
                "picked allocation references unknown lot {}",
                allocation.lot
            ));
        }
        *pinned_by_order.entry(allocation.order.clone()).or_default() += allocation.quantity;
        *pinned_by_lot.entry(allocation.lot.clone()).or_default() += allocation.quantity;
    }
    for (lot_id, picked) in &pinned_by_lot {
        let lot = &scenario.lots[lot_id];
        if *picked as i32 > lot.reserved {
            return Err(format!(
                "picked quantity for {lot_id} exceeds reserved quantity"
            ));
        }
    }

    let mut corrections = Vec::new();
    let mut available = BTreeMap::new();
    for lot in scenario.lots.values() {
        let adjusted = lot.quantity + lot.correction;
        if adjusted < 0 || lot.reserved > adjusted {
            return Err(format!(
                "correction makes {0} quantity lower than reservations",
                lot.id
            ));
        }
        let reference = lot
            .correction_ref
            .clone()
            .unwrap_or_else(|| "none".to_string());
        if lot.correction != 0 {
            corrections.push((lot.id.clone(), lot.quantity, adjusted, reference));
        }
        available.insert(lot.id.clone(), (adjusted - lot.reserved) as u32);
    }

    let mut lots_by_fefo: Vec<&Lot> = scenario.lots.values().collect();
    lots_by_fefo.sort_by(|a, b| a.expiry.cmp(&b.expiry).then(a.id.cmp(&b.id)));
    let mut new_allocations = Vec::new();
    let mut shortages = Vec::new();
    for order in &scenario.orders {
        let pinned = pinned_by_order.get(&order.id).copied().unwrap_or(0);
        if pinned > order.demand {
            return Err(format!("pinned quantity exceeds demand for {}", order.id));
        }
        let mut remaining = order.demand - pinned;
        for lot in &lots_by_fefo {
            if lot.expiry < order.due || remaining == 0 {
                continue;
            }
            let stock = available.get_mut(&lot.id).expect("lot availability");
            let quantity = remaining.min(*stock);
            if quantity > 0 {
                new_allocations.push(Allocation {
                    order: order.id.clone(),
                    lot: lot.id.clone(),
                    quantity,
                    pinned: false,
                });
                *stock -= quantity;
                remaining -= quantity;
            }
        }
        if remaining > 0 {
            shortages.push((order.id.clone(), remaining));
        }
    }

    Ok(Outcome {
        corrections,
        pinned: scenario.picked.clone(),
        new_allocations,
        shortages,
    })
}

fn render(outcome: &Outcome) -> String {
    let mut result = String::from("Stock corrections:\n");
    for (lot, before, after, reference) in &outcome.corrections {
        result.push_str(&format!("  {lot} {before} -> {after} ({reference})\n"));
    }
    result.push_str("Pinned picks (preserved):\n");
    for allocation in &outcome.pinned {
        result.push_str(&format!(
            "  {} {} {}\n",
            allocation.order, allocation.lot, allocation.quantity
        ));
    }
    result.push_str("New allocations:\n");
    for allocation in &outcome.new_allocations {
        result.push_str(&format!(
            "  {} {} {}\n",
            allocation.order, allocation.lot, allocation.quantity
        ));
    }
    result.push_str("Shortages:\n");
    for (order, quantity) in &outcome.shortages {
        result.push_str(&format!("  {order} {quantity}\n"));
    }
    result
}

fn run(path: &Path) -> Result<String, String> {
    let input = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let scenario = parse_case(&input)?;
    Ok(render(&evaluate(&scenario)?))
}

fn main() {
    let fixture = env::args()
        .nth(1)
        .unwrap_or_else(|| "fixtures/case.tsv".to_string());
    match run(Path::new(&fixture)) {
        Ok(output) => print!("{output}"),
        Err(error) => {
            eprintln!("warehouse-allocation-lab: {error}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/case.tsv");
        fs::read_to_string(path).expect("checked-in case fixture")
    }

    #[test]
    fn applies_correction_skips_expired_lot_and_preserves_picked_quantity() {
        let scenario = parse_case(&fixture()).unwrap();
        let outcome = evaluate(&scenario).unwrap();
        assert_eq!(
            outcome.corrections,
            vec![("LOT-B".to_string(), 5, 4, "INV-COR-01".to_string())]
        );
        assert_eq!(
            outcome.pinned,
            vec![Allocation {
                order: "SO-101".to_string(),
                lot: "LOT-A".to_string(),
                quantity: 2,
                pinned: true,
            }]
        );
        assert_eq!(
            outcome
                .new_allocations
                .iter()
                .map(|a| (a.order.as_str(), a.lot.as_str(), a.quantity))
                .collect::<Vec<_>>(),
            vec![
                ("SO-101", "LOT-A", 2),
                ("SO-102", "LOT-A", 3),
                ("SO-103", "LOT-A", 1)
            ]
        );
        assert_eq!(outcome.shortages, vec![("SO-103".to_string(), 3)]);
        assert!(outcome
            .new_allocations
            .iter()
            .all(|allocation| allocation.lot != "LOT-B"));
    }

    #[test]
    fn cli_output_matches_checked_in_expected_output() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR"));
        let actual = run(&base.join("fixtures/case.tsv")).unwrap();
        let expected = fs::read_to_string(base.join("fixtures/expected.txt")).unwrap();
        assert_eq!(actual, expected);
    }

    #[test]
    fn rejects_correction_below_reserved_stock() {
        let input = fixture().replace("correction LOT-B -1", "correction LOT-A -7");
        let scenario = parse_case(&input).unwrap();
        assert!(evaluate(&scenario)
            .unwrap_err()
            .contains("lower than reservations"));
    }
}
