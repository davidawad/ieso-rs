//! Hourly demand, decoded from an invented yearly report. Offline: `cargo run --example showcase`.

use ieso::data::demand::parse_demand;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let report = parse_demand(include_str!("../tests/fixtures/demand_2026.csv"))?;
    println!("IESO hourly demand, MW");
    println!(
        "{:<12} {:>4} {:>14} {:>15}",
        "date", "hour", "market demand", "Ontario demand"
    );
    for row in report.rows.iter().take(8) {
        println!(
            "{:<12} {:>4} {:>14.0} {:>15.0}",
            row.date.to_string(),
            row.hour,
            row.market_demand.unwrap_or_default(),
            row.ontario_demand.unwrap_or_default(),
        );
    }
    Ok(())
}
