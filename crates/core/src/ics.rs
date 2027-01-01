//! Study schedule as an iCalendar (RFC 5545) file.

use crate::date::Date;
use crate::engine::{Plan, StepKind, hours};
use crate::model::Catalog;
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Schedule {
    /// First day of study, `YYYY-MM-DD`.
    pub start: String,
    /// Study days, 0 = Monday ... 6 = Sunday.
    pub weekdays: Vec<u8>,
    /// Local start time of each session, in minutes after midnight.
    pub start_minute: u32,
    pub minutes_per_week: u32,
    /// UTC creation stamp, `YYYYMMDDTHHMMSSZ`. Supplied by the caller because
    /// this crate has no clock.
    pub stamp: String,
}

const MAX_EVENTS: usize = 1500;

/// Splits the plan into sessions on the chosen weekdays. Times are floating
/// local time, so they stay put when the learner travels.
pub fn calendar(catalog: &Catalog, plan: &Plan, s: &Schedule) -> Result<String, String> {
    let start = Date::parse(&s.start).ok_or("Choose a valid start date.")?;
    let mut days = s.weekdays.clone();
    days.sort_unstable();
    days.dedup();
    if days.is_empty() || days.iter().any(|d| *d > 6) {
        return Err("Choose at least one study day.".into());
    }
    let stamp_ok = s.stamp.len() == 16
        && s.stamp.bytes().enumerate().all(|(i, b)| match i {
            8 => b == b'T',
            15 => b == b'Z',
            _ => b.is_ascii_digit(),
        });
    if s.start_minute >= 24 * 60 || !stamp_ok {
        return Err("The start time is not valid.".into());
    }
    let per_session = s.minutes_per_week.div_ceil(days.len() as u32).max(15);
    if s.start_minute + per_session > 24 * 60 {
        return Err(format!(
            "Each session would be {}, which runs past midnight. Add study days or start earlier.",
            hours(per_session)
        ));
    }

    let mut out = String::new();
    for l in [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//Stepwise//Study plan//EN",
        "CALSCALE:GREGORIAN",
        "METHOD:PUBLISH",
    ] {
        line(&mut out, l);
    }
    let mut day = start.days();
    let mut next_session = || {
        while !days.contains(&Date::from_days(day).weekday()) {
            day += 1;
        }
        day += 1;
        Date::from_days(day - 1)
    };
    let mut steps = plan.steps.iter().filter(|x| x.minutes > 0).peekable();
    let mut left = steps.peek().map_or(0, |x| x.minutes);
    let mut n = 0;
    while steps.peek().is_some() {
        if n == MAX_EVENTS {
            return Err(
                "This plan needs too many sessions for one calendar. Study more each week or pick a smaller goal."
                    .into(),
            );
        }
        let date = next_session();
        let mut room = per_session;
        let mut titles: Vec<&str> = Vec::new();
        let mut notes: Vec<String> = Vec::new();
        while room > 0 {
            let Some(step) = steps.peek() else { break };
            let used = room.min(left);
            titles.push(&step.title);
            let what = match step.kind {
                StepKind::Project => "Project",
                StepKind::Check => "Self-check",
                _ => "Learn",
            };
            let mut note = format!("{what}: {} ({})", step.title, hours(used));
            if let Some(r) = catalog.resources.get(&step.item) {
                note.push('\n');
                note.push_str(&r.url);
            }
            notes.push(note);
            room -= used;
            left -= used;
            if left == 0 {
                steps.next();
                left = steps.peek().map_or(0, |x| x.minutes);
            }
        }
        let end = s.start_minute + per_session - room;
        let summary = match titles.as_slice() {
            [one] => format!("Study: {one}"),
            [one, rest @ ..] => format!("Study: {one} + {} more", rest.len()),
            [] => break,
        };
        line(&mut out, "BEGIN:VEVENT");
        line(&mut out, &format!("UID:{}-{n}@stepwise.invalid", s.stamp));
        line(&mut out, &format!("DTSTAMP:{}", s.stamp));
        line(&mut out, &format!("DTSTART:{}", at(date, s.start_minute)));
        line(&mut out, &format!("DTEND:{}", at(date, end)));
        line(&mut out, &format!("SUMMARY:{}", escape(&summary)));
        line(&mut out, &format!("DESCRIPTION:{}", escape(&notes.join("\n\n"))));
        line(&mut out, "END:VEVENT");
        n += 1;
    }
    line(&mut out, "END:VCALENDAR");
    Ok(out)
}

fn at(date: Date, minute: u32) -> String {
    let date = Date::from_days(date.days() + i64::from(minute / 1440));
    let minute = minute % 1440;
    format!("{}T{:02}{:02}00", date.compact(), minute / 60, minute % 60)
}

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' | ';' | ',' => {
                out.push('\\');
                out.push(c);
            }
            '\n' => out.push_str("\\n"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// Lines are folded at 75 octets without splitting a character.
fn line(out: &mut String, s: &str) {
    let mut width = 0;
    for c in s.chars() {
        if width + c.len_utf8() > 75 {
            out.push_str("\r\n ");
            width = 1;
        }
        out.push(c);
        width += c.len_utf8();
    }
    out.push_str("\r\n");
}
