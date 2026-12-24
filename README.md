# ieso-rs

Read Ontario's power prices, demand and generation from Rust with no API key.

![Hourly demand from an invented report](docs/showcase/showcase.png)

*Real output on invented sample data; more in [docs/showcase.md](docs/showcase.md).*

Async Rust client for the public reports site of the
[IESO](https://www.ieso.ca) (Independent Electricity System Operator,
Ontario). No API key. Typed decoders for the price, demand, generation,
intertie and adequacy reports, plus raw file access to every other report.

Ontario moved to a locational marginal price (LMP) market in 2025. The old
`PUB_RealtimeOntarioZonalPrice.csv` is gone (404); the zonal prices are now XML
and the nodal LMPs are CSV. This crate targets the post-LMP layout.

## Installation

Add the private GitLab repository as a dependency in `Cargo.toml`:

```toml
[dependencies]
ieso = { git = "https://github.com/davidawad/ieso-rs" }
```

Cargo uses your configured Git SSH credentials to access the repository.

## Authentication

The IESO public reports used by this crate require no API key or account. Access
to this private source repository requires GitLab SSH access.

## Usage

```rust,no_run
use chrono::NaiveDate;
use ieso::{Client, FileSpec, Report, Stamp, Version};

#[tokio::main]
async fn main() -> ieso::Result<()> {
    let client = Client::new()?;
    let date = NaiveDate::from_ymd_opt(2026, 11, 17).expect("valid date");

    // Day-ahead Ontario zonal price, hour ending 1, CAD/MWh.
    let da = client.da_ontario_zonal_prices(date).await?;
    println!("{:?}", da.body.hour(1).and_then(|h| h.zonal_price)); // Some(<price>)

    // Nodal day-ahead LMP; the Ontario zonal price is the pseudo-node ONTARIO_ZONAL_PRICE.
    let lmp = client.da_lmp(date).await?;
    let zonal = lmp.location(ieso::data::lmp::ONTARIO_ZONAL_PRICE).next();
    println!("{:?}", zonal.map(|r| r.lmp));

    // Five-minute real-time zonal price, newest published hour.
    let rt = client.realtime_ontario_zonal_prices_current().await?;
    for (start_utc, interval) in rt.body.published() {
        println!("{start_utc} {:?}", interval.lmp);
    }

    // Pin the newest immutable snapshot instead of the moving alias file.
    let spec = FileSpec::of(Report::DaHourlyOntarioZonalPrice, Stamp::Day(date))
        .version(Version::HighestListed);
    let fetched = client.fetch(&spec).await?;
    println!("read revision {:?} from {}", fetched.revision, fetched.url);
    Ok(())
}
```

## What is covered

| Client method | Report (`reports-public.ieso.ca/public/<Report>/`) | Format | Stamp |
| --- | --- | --- | --- |
| `da_ontario_zonal_prices(date)` | `DAHourlyOntarioZonalPrice` | XML | `YYYYMMDD` |
| `predispatch_ontario_zonal_prices(date)` | `PredispHourlyOntarioZonalPrice` | XML | `YYYYMMDD` |
| `realtime_ontario_zonal_prices(date, hour)` / `_current()` | `RealtimeOntarioZonalPrice` | XML, 12 x 5 min | `YYYYMMDDHH` |
| `realtime_virtual_zonal_prices(date, hour)` / `_current()` | `RealtimeZonalEnergyPrices` | XML, per virtual zone | `YYYYMMDDHH` |
| `da_lmp(date)` | `DAHourlyEnergyLMP` (about 1,070 nodes) | CSV | `YYYYMMDD` |
| `predispatch_lmp(date)` | `PredispHourlyEnergyLMP` | CSV | `YYYYMMDD` |
| `realtime_lmp(date, hour)` / `_current()` | `RealtimeEnergyLMP` | CSV, 5 min | `YYYYMMDDHH` |
| `demand(year)` | `Demand` (market and Ontario demand, MW) | CSV | `YYYY` |
| `generator_output_capability(date)` | `GenOutputCapability` (188 units: output, capability, available capacity) | XML | `YYYYMMDD` |
| `generation_by_fuel(year)` | `GenOutputbyFuelHourly` | XML | `YYYY` |
| `intertie_schedule_flow(date)` | `IntertieScheduleFlow` (schedules plus 5 min actual flows) | XML | `YYYYMMDD` |
| `adequacy(date)` | `Adequacy3` (supply, demand, reserves outlook; headline series typed) | XML | `YYYYMMDD` |
| `list_reports()` / `list_files(report)` | Apache directory listings | HTML | |
| `fetch(&FileSpec)` | any report, returned as text | any | any |

Every decoder is also a pure function in `ieso::data::*` (text in,
value out), so you can decode files you cached or fetched yourself.

## Behaviour worth knowing

* **Versions.** Each file exists as an alias (`PUB_X_20261117.xml`, always the
  newest content) and as immutable revisions (`PUB_X_20261117_v3.xml`).
  `Version::Newest` (default) reads the alias in one request.
  `Version::HighestListed` parses the directory listing and reads the highest
  `_vN` (numeric order, so `v10` beats `v9`); the five-minute report listings
  are several MB. `Version::Exact(n)` reads one revision. The alias can be
  newer than the highest `_vN`.
* **Time.** IESO stamps everything in Eastern Standard Time all year (UTC-5, no
  daylight saving) and hours are hour-ending. `ieso::time` converts
  `(date, hour[, interval])` to the UTC start instant.
* **Empty cells** (unpublished intervals) decode to `None`, never to zero.
* **Retries.** `429`, `408` and `5xx` plus connect/timeout failures retry with
  exponential backoff and full jitter (default 4 attempts, 0.5 s base, 20 s
  cap), honouring `Retry-After`. `404` is `Error::NotFound` and not retried
  (files appear on a schedule). No global state; a `Client` is cheap to clone.
* **Configuration.** `Client::builder()` sets `base_url`, `user_agent`
  (default `ieso/<version>`), timeouts, retry policy and the default
  `Version`.

## Tests

```sh
cargo test -p ieso                                        # fixtures + scripted local HTTP server
cargo test -p ieso --test live -- --ignored --nocapture   # live, no IESO key needed
```

`tests/fixtures/` are synthetic: the real response shapes, field names and timestamps with invented values (the upstream terms restrict redistributing their data).

## Verified

The crate is verified with synthetic fixture tests and a scripted local HTTP
server. The tests cover the typed decoders, report and version selection,
retries, error handling, request headers, and directory listing parsing. The
ignored live checks are available for a maintainer to run against IESO's
public service; they are not part of the default test suite.

## Gaps

* `Adequacy3` types the headline series and internal resources by fuel; zonal
  imports/exports, area demand, dispatchable load and reserve holdbacks are in
  the file but not modelled (use `Client::fetch` and your own serde types).
* The other ~125 report directories (shadow prices, constraints, uplift,
  capacity auction, ...) are reachable through `FileSpec`/`fetch` and
  `list_files` but have no typed decoder.
* Only data on the public site; no authenticated IESO market-participant APIs.

## Licence

GPL-3.0-or-later. Not affiliated with or endorsed by the IESO. Check IESO's
terms of use for your intended use of the data.

## Related crates

No crate on crates.io covers IESO. Checked on crates.io 2026-12-24.

## Terms, attribution and notices

Copyright © 2004-2026 Independent Electricity System Operator, all rights reserved. This information is subject to the Terms of Use set out in the IESO's website ( www.ieso.ca )

Include the copyright line above on any reproduction of IESO content, including sample output derived from IESO files. The year in the line is the current one in IESO's terms (https://www.ieso.ca/terms-of-use) and changes annually.

Live tests (`tests/live.rs`, and any live example) are `#[ignore]`d and are for your own machine with your own credentials. **Never run them in public CI**: they hit IESO's servers from whatever machine runs them.

ieso is an independent, unofficial client library. It is not affiliated with, endorsed by, or sponsored by the IESO. IESO names and trademarks are used only to identify the service this library talks to. Test fixtures use synthetic values. Users should follow the IESO terms of use.
