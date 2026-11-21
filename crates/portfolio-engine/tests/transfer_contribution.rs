//! A cash transfer between two of the user's accounts in different
//! currencies moves money, it does not add or remove any: both legs book one
//! base value, so the portfolio's net contribution is unchanged whatever rate
//! the transfer was made at.
#![allow(clippy::unwrap_used, clippy::panic, reason = "test code")]

mod support;

use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use support::{Pipeline, Scenario};
use wealthfolio_portfolio_engine::model::AccountId;

/// One leg of the transfer: account, amount and currency.
type Leg<'a> = (&'a str, &'a str, &'a str);

/// A THB base portfolio funds one account from another at a rate other than
/// the day's market rate (33.942 THB per USD).
fn scenario(out: Leg, tin: Leg, linked: bool) -> Scenario {
    let group = if linked { ", source_group_id: g" } else { "" };
    let leg = |id: &str, kind: &str, (account, amount, currency): Leg| {
        format!(
            "  - {{ id: {id}, account: {account}, type: {kind}, date: 2026-11-21T00:00:00Z, \
             amount: {amount}, currency: {currency}{group}, \
             metadata: {{ flow: {{ is_external: false }} }} }}\n"
        )
    };
    let yaml = format!(
        r#"
id: TRANSFER-CONTRIBUTION
policy: {{ base_currency: THB, timezone: UTC, as_of: 2026-11-22 }}
accounts:
  - {{ id: acc-thb, currency: THB }}
  - {{ id: acc-usd, currency: USD }}
activities:
  - {{ id: dep-thb, account: acc-thb, type: DEPOSIT, date: 2026-11-20T10:00:00Z, amount: 100000, currency: THB }}
  - {{ id: dep-usd, account: acc-usd, type: DEPOSIT, date: 2026-11-20T10:00:00Z, amount: 1000, currency: USD }}
{}{}fx_rates:
  - {{ from: USD, to: THB, day: 2026-11-19, rate: 33.942 }}
"#,
        leg("out", "TRANSFER_OUT", out),
        leg("tin", "TRANSFER_IN", tin),
    );
    serde_yaml::from_str(&yaml).unwrap()
}

fn net_contribution_base(pipeline: &Pipeline, account: &str) -> Decimal {
    pipeline.series[&AccountId::new(account)]
        .days
        .last()
        .unwrap()
        .net_contribution_base
}

/// Deposits: 100,000 THB and 1,000 USD at 33.942 = 33,942 THB.
const DEPOSITED_BASE: Decimal = dec!(133942);

#[test]
fn transfer_into_another_currency_keeps_portfolio_net_contribution() {
    let scenario = scenario(
        ("acc-thb", "34070", "THB"),
        ("acc-usd", "1000", "USD"),
        true,
    );
    let pipeline = Pipeline::from_scenario(&scenario);
    let thb = net_contribution_base(&pipeline, "acc-thb");
    let usd = net_contribution_base(&pipeline, "acc-usd");
    assert_eq!(thb, dec!(65930));
    // The USD account was funded with what left the THB account.
    assert_eq!(usd, dec!(33942) + dec!(34070));
    assert_eq!(thb + usd, DEPOSITED_BASE);
    // Its account-currency contribution stays in dollars.
    let usd_days = &pipeline.series[&AccountId::new("acc-usd")].days;
    assert_eq!(usd_days.last().unwrap().net_contribution, dec!(2000));
}

#[test]
fn transfer_back_into_the_base_currency_keeps_portfolio_net_contribution() {
    let scenario = scenario(("acc-usd", "500", "USD"), ("acc-thb", "17100", "THB"), true);
    let pipeline = Pipeline::from_scenario(&scenario);
    let thb = net_contribution_base(&pipeline, "acc-thb");
    let usd = net_contribution_base(&pipeline, "acc-usd");
    // The base-currency leg is the amount that arrived, exactly.
    assert_eq!(thb, dec!(117100));
    assert_eq!(usd, dec!(33942) - dec!(17100));
    assert_eq!(thb + usd, DEPOSITED_BASE);
}

#[test]
fn unpaired_transfer_legs_keep_the_day_rate() {
    let scenario = scenario(
        ("acc-thb", "34070", "THB"),
        ("acc-usd", "1000", "USD"),
        false,
    );
    let pipeline = Pipeline::from_scenario(&scenario);
    assert_eq!(net_contribution_base(&pipeline, "acc-usd"), dec!(67884));
}
