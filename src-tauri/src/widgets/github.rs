use crate::util::cmd;
use chrono::{Local, NaiveDate, TimeZone};
use serde_json::{json, Value};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

const DAYS: &str = "contributionCalendar { totalContributions weeks { contributionDays { date weekday contributionCount contributionLevel } } }";

#[derive(Clone, Debug)]
pub struct Day {
    pub date: String,
    pub weekday: i64,
    pub count: i64,
    pub level: i64,
}

/// Runs `gh api graphql`; gh owns the login, so there is no token handling here.
fn graphql(query: &str, vars: &[(&str, &str)]) -> Result<Value, String> {
    let mut c = cmd("gh");
    c.args(["api", "graphql", "-f", &format!("query={query}")]);
    for (k, v) in vars {
        c.args(["-f", &format!("{k}={v}")]);
    }
    let out = c.output().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => "GitHub CLI (gh) not found. Install it, then run `gh auth login`.".to_string(),
        _ => e.to_string(),
    })?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(err.lines().next().unwrap_or("gh failed").trim().to_string());
    }
    let v: Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    Ok(v["data"]["viewer"].clone())
}

// Shared by the GitHub and Contributions widgets: one gh call per minute, not two.
static CACHE: LazyLock<Mutex<Option<(Instant, Value)>>> = LazyLock::new(|| Mutex::new(None));

fn viewer() -> Result<Value, String> {
    if let Some((at, v)) = CACHE.lock().unwrap().as_ref() {
        if at.elapsed() < Duration::from_secs(60) {
            return Ok(v.clone());
        }
    }
    let q = format!(
        "{{ viewer {{ login contributionsCollection {{ contributionYears {DAYS} \
         commitContributionsByRepository(maxRepositories: 5) {{ repository {{ name }} contributions {{ totalCount }} }} }} }} }}"
    );
    let v = graphql(&q, &[])?;
    *CACHE.lock().unwrap() = Some((Instant::now(), v.clone()));
    Ok(v)
}

pub fn profile_url() -> String {
    let login = CACHE.lock().unwrap().as_ref().and_then(|(_, v)| v["login"].as_str().map(String::from));
    match login {
        Some(l) => format!("https://github.com/{l}"),
        None => "https://github.com".into(),
    }
}

fn days(calendar: &Value) -> Vec<Day> {
    let level = |s: &str| match s {
        "FIRST_QUARTILE" => 1,
        "SECOND_QUARTILE" => 2,
        "THIRD_QUARTILE" => 3,
        "FOURTH_QUARTILE" => 4,
        _ => 0,
    };
    calendar["weeks"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|w| w["contributionDays"].as_array().cloned().unwrap_or_default())
        .map(|d| Day {
            date: d["date"].as_str().unwrap_or_default().to_string(),
            weekday: d["weekday"].as_i64().unwrap_or(0),
            count: d["contributionCount"].as_i64().unwrap_or(0),
            level: level(d["contributionLevel"].as_str().unwrap_or("")),
        })
        .collect()
}

/// days are ordered oldest -> newest; the last entry is today. Returns the current streak in days.
pub fn compute_streak(days: &[Day]) -> u32 {
    // TODO(you): implement the streak rule. Decide: should a day with 0 contributions *today*
    // break the streak, or only count as broken once today is over (so a morning check
    // doesn't show 0)? 5-10 lines. The `streak_counts_back_from_today` test is waiting for you.
    let _ = days;
    0
}

pub fn fetch_summary() -> Result<Value, String> {
    let v = viewer()?;
    let cc = &v["contributionsCollection"];
    let ds = days(&cc["contributionCalendar"]);
    let today = ds.last().map_or(0, |d| d.count);
    let week: i64 = ds.iter().rev().take(7).map(|d| d.count).sum();
    let streak = compute_streak(&ds);
    let plural = |n: i64| if n == 1 { "" } else { "s" };
    let mut panel = vec![
        json!({ "label": "Today", "sub": format!("{today} contribution{}", plural(today)) }),
        json!({ "label": "Last 7 days", "sub": format!("{week} contribution{}", plural(week)) }),
        json!({ "label": "Streak", "sub": format!("{streak} days") }),
    ];
    for r in cc["commitContributionsByRepository"].as_array().into_iter().flatten() {
        let n = r["contributions"]["totalCount"].as_i64().unwrap_or(0);
        panel.push(json!({ "label": r["repository"]["name"], "sub": format!("{n} commit{} this year", plural(n)) }));
    }
    Ok(json!({ "strip": format!("{today} today · {streak}d streak"), "panel": panel }))
}

const WEEKDAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

pub fn stats(ds: &[Day]) -> Value {
    let (mut longest, mut run) = (0, 0);
    for d in ds {
        run = if d.count > 0 { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let busiest = ds.iter().filter(|d| d.count > 0).max_by_key(|d| d.count);
    let mut per_weekday = [0i64; 7];
    for d in ds {
        per_weekday[d.weekday.clamp(0, 6) as usize] += d.count;
    }
    let best = per_weekday.iter().enumerate().filter(|(_, n)| **n > 0).max_by_key(|(_, n)| **n);
    json!({
        "longestStreak": longest,
        "busiestDay": busiest.map(|d| json!({ "date": d.date, "count": d.count })),
        "bestWeekday": best.map(|(i, n)| json!({ "name": WEEKDAYS[i], "count": n })),
        "activeDays": ds.iter().filter(|d| d.count > 0).count(),
    })
}

fn calendar_value(v: &Value, year: Option<i32>) -> Value {
    let cc = &v["contributionsCollection"];
    let ds = days(&cc["contributionCalendar"]);
    let mut weeks: Vec<Vec<Value>> = vec![];
    for d in &ds {
        if d.weekday == 0 || weeks.is_empty() {
            weeks.push(vec![]);
        }
        weeks.last_mut().unwrap().push(json!({ "date": d.date, "weekday": d.weekday, "count": d.count, "level": d.level }));
    }
    json!({ "panel": [{
        "heatmap": weeks,
        "total": cc["contributionCalendar"]["totalContributions"],
        "year": year,
        "years": cc["contributionYears"],
        "login": v["login"],
        "stats": stats(&ds),
    }] })
}

/// None = the rolling last year (what the profile shows); Some(y) = that calendar year.
pub fn calendar(year: Option<i32>) -> Result<Value, String> {
    let Some(y) = year else { return Ok(calendar_value(&viewer()?, None)) };
    let q = format!(
        "query($from: DateTime!, $to: DateTime!) {{ viewer {{ login \
         contributionsCollection(from: $from, to: $to) {{ contributionYears {DAYS} }} }} }}"
    );
    let v = graphql(&q, &[("from", &format!("{y}-01-01T00:00:00Z")), ("to", &format!("{y}-12-31T23:59:59Z"))])?;
    Ok(calendar_value(&v, Some(y)))
}

/// What happened on one day, in the user's local time.
pub fn day(date: &str) -> Result<Value, String> {
    let d = NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|_| "Bad date".to_string())?;
    let local = |n: NaiveDate| Local.from_local_datetime(&n.and_hms_opt(0, 0, 0).unwrap()).earliest().map(|t| t.to_utc().to_rfc3339());
    let (from, to) = (local(d).ok_or("Bad date")?, local(d.succ_opt().ok_or("Bad date")?).ok_or("Bad date")?);
    let q = "query($from: DateTime!, $to: DateTime!) { viewer { login contributionsCollection(from: $from, to: $to) { \
             totalCommitContributions totalPullRequestReviewContributions \
             commitContributionsByRepository(maxRepositories: 10) { repository { nameWithOwner url } contributions { totalCount } } \
             pullRequestContributions(first: 10) { nodes { pullRequest { title url } } } \
             issueContributions(first: 10) { nodes { issue { title url } } } } } }";
    let v = graphql(q, &[("from", &from), ("to", &to)])?;
    let cc = &v["contributionsCollection"];
    let list = |key: &str, inner: &str| -> Vec<Value> {
        cc[key]["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|n| json!({ "title": n[inner]["title"], "url": n[inner]["url"] }))
            .collect()
    };
    let login = v["login"].as_str().unwrap_or_default();
    Ok(json!({
        "date": date,
        "commits": cc["totalCommitContributions"],
        "reviews": cc["totalPullRequestReviewContributions"],
        "repos": cc["commitContributionsByRepository"].as_array().into_iter().flatten().map(|r| json!({
            "name": r["repository"]["nameWithOwner"], "url": r["repository"]["url"], "count": r["contributions"]["totalCount"],
        })).collect::<Vec<_>>(),
        "prs": list("pullRequestContributions", "pullRequest"),
        "issues": list("issueContributions", "issue"),
        "url": format!("https://github.com/{login}?tab=overview&from={date}&to={date}"),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk(counts: &[i64]) -> Vec<Day> {
        counts
            .iter()
            .enumerate()
            .map(|(i, &c)| Day { date: format!("2026-11-{:02}", i + 1), weekday: (i % 7) as i64, count: c, level: 0 })
            .collect()
    }

    #[test]
    fn streak_counts_back_from_today() {
        assert_eq!(compute_streak(&mk(&[1, 0, 2, 3, 1])), 3);
        assert_eq!(compute_streak(&mk(&[0, 0, 0])), 0);
    }

    #[test]
    fn stats_longest_busiest_weekday() {
        let s = stats(&mk(&[1, 1, 0, 5, 1, 1, 1]));
        assert_eq!(s["longestStreak"], 4);
        assert_eq!(s["busiestDay"]["count"], 5);
        assert_eq!(s["bestWeekday"]["name"], "Wednesday");
        assert_eq!(s["activeDays"], 6);
    }

    #[test]
    fn calendar_groups_weeks_from_sunday() {
        let v = json!({ "login": "me", "contributionsCollection": { "contributionYears": [2026],
            "contributionCalendar": { "totalContributions": 3, "weeks": [
                { "contributionDays": [
                    { "date": "2026-11-13", "weekday": 5, "contributionCount": 1, "contributionLevel": "FIRST_QUARTILE" },
                    { "date": "2026-11-14", "weekday": 6, "contributionCount": 0, "contributionLevel": "NONE" } ] },
                { "contributionDays": [
                    { "date": "2026-11-15", "weekday": 0, "contributionCount": 2, "contributionLevel": "FOURTH_QUARTILE" } ] }
            ] } } });
        let row = &calendar_value(&v, None)["panel"][0];
        assert_eq!(row["heatmap"].as_array().unwrap().len(), 2);
        assert_eq!(row["heatmap"][1][0]["level"], 4);
        assert_eq!(row["total"], 3);
    }
}
