
use crate::dates::{add_months, fmt_date, parse_date};
use crate::json::{field_num, field_str, inner_objects};
use crate::{Metric, Row, Summary};

pub struct Infraction { pub label: String, pub date: i64, pub points: i64 }
pub struct Input { pub reference: i64, pub validity_months: i64, pub limit: i64, pub infractions: Vec<Infraction> }

pub fn parse_input(raw: &str) -> Result<Input, String> {
    let reference = parse_date(&field_str(raw, "referenceDate").ok_or("missing referenceDate")?)?;
    let validity_months = field_num(raw, "validityMonths").unwrap_or(12.0) as i64;
    let limit = field_num(raw, "limit").unwrap_or(20.0) as i64;
    if validity_months <= 0 || limit <= 0 { return Err("validityMonths and limit must be positive".into()); }
    let mut infractions = Vec::new();
    for obj in inner_objects(raw) {
        if let Some(label) = field_str(&obj, "label") {
            infractions.push(Infraction {
                label,
                date: parse_date(&field_str(&obj, "date").ok_or("missing date")?)?,
                points: field_num(&obj, "points").ok_or("missing points")? as i64,
            });
        }
    }
    if infractions.is_empty() { return Err("no infractions found".into()); }
    Ok(Input { reference, validity_months, limit, infractions })
}

pub fn analyze(input: &Input) -> Result<Summary, String> {
    let mut active: Vec<(&Infraction, i64)> = Vec::new(); // (infraction, expiry)
    let mut expired_points = 0i64;
    let mut rows = Vec::new();
    for inf in &input.infractions {
        if inf.points <= 0 { return Err("points must be positive".into()); }
        let expiry = add_months(inf.date, input.validity_months);
        let is_active = inf.date <= input.reference && expiry > input.reference;
        if is_active { active.push((inf, expiry)); } else { expired_points += inf.points; }
        rows.push((expiry, Row {
            name: inf.label.clone(),
            detail: format!("{} pts · {} · expires {}", inf.points, fmt_date(inf.date), fmt_date(expiry)),
            status: if is_active { "active".into() } else { "expired".into() },
            value: inf.points as f64,
        }));
    }
    rows.sort_by_key(|(expiry, _)| *expiry);
    let active_points: i64 = active.iter().map(|(i, _)| i.points).sum();
    let headroom = input.limit - active_points;
    let status = if active_points >= input.limit { "critical" }
        else if headroom <= 5 { "watch" } else { "ok" };
    // Forecast: when active points drop below the limit / to zero.
    let mut sorted = active.clone();
    sorted.sort_by_key(|(_, expiry)| *expiry);
    let mut remaining = active_points;
    let mut below_limit = if active_points < input.limit { "already below".to_string() } else { "—".to_string() };
    let mut zero_on = "—".to_string();
    for (inf, expiry) in &sorted {
        remaining -= inf.points;
        if below_limit == "—" && remaining < input.limit { below_limit = fmt_date(*expiry); }
        if remaining <= 0 { zero_on = fmt_date(*expiry); }
    }
    let next_expiry = sorted.first().map(|(_, e)| fmt_date(*e)).unwrap_or_else(|| "—".into());
    let mut actions = vec!["check_official".to_string(), "drive_carefully".to_string(), "contest_deadline".to_string()];
    if status != "ok" { actions.push("consider_course".to_string()); }
    Ok(Summary {
        headline: format!("{} pts", active_points),
        status: status.into(),
        metrics: vec![
            Metric { label: "Active points".into(), value: active_points.to_string() },
            Metric { label: "Limit".into(), value: input.limit.to_string() },
            Metric { label: "Headroom".into(), value: headroom.to_string() },
            Metric { label: "Expired points".into(), value: expired_points.to_string() },
            Metric { label: "Next expiry".into(), value: next_expiry },
            Metric { label: "Below limit on".into(), value: below_limit },
            Metric { label: "Zero points on".into(), value: zero_on },
        ],
        rows: rows.into_iter().map(|(_, r)| r).collect(),
        actions,
    })
}
