// Итоговые оценки: официальные оценки за периоды и за год.

use serde::{Deserialize, Serialize};

use crate::api::{ApiRequest, API_BASE};
use crate::crypto::ahh_encrypt;
use crate::model::{
    FinalCellData, FinalMarkView, SubjectFinalsData, SubjectFinalsView, UserSession,
};

const TIMEOUT_SECS: u64 = 8;

// Порядок и синонимы периодов → подпись ячейки.
const PERIOD_ORDER: &[(&str, &[&str])] = &[
    (
        "1",
        &[
            "первая четверть",
            "1 четверть",
            "i четверть",
            "первое полугодие",
            "1 полугодие",
            "i полугодие",
            "первый триместр",
            "1 триместр",
            "i триместр",
        ],
    ),
    (
        "2",
        &[
            "вторая четверть",
            "2 четверть",
            "ii четверть",
            "второе полугодие",
            "2 полугодие",
            "ii полугодие",
            "второй триместр",
            "2 триместр",
            "ii триместр",
        ],
    ),
    (
        "3",
        &[
            "третья четверть",
            "3 четверть",
            "iii четверть",
            "третий триместр",
            "3 триместр",
            "iii триместр",
        ],
    ),
    (
        "4",
        &[
            "четвертая четверть",
            "четвёртая четверть",
            "4 четверть",
            "iv четверть",
        ],
    ),
    ("Год", &["годовая", "год", "итоговая", "годовая оценка"]),
];

#[derive(Serialize)]
struct PeriodMarksPayload {
    guid: String,
    apikey: String,
    pdakey: String,
    sid: String,
}

#[derive(Deserialize, Default)]
struct PeriodMarksResponse {
    success: bool,
    data: Vec<RawSubjectFinals>,
}

#[derive(Deserialize)]
struct RawSubjectFinals {
    // В ответе есть ОБА ключа — NAME и SUBJECT_NAME. Нельзя мапить оба
    // alias'ом на одно поле: serde ругается «duplicate field».
    #[serde(rename = "NAME", default)]
    name: String,
    #[serde(rename = "SUBJECT_NAME", default)]
    subject_name: String,
    #[serde(rename = "PERIODS", default)]
    periods: Vec<RawPeriodMark>,
}

#[derive(Deserialize)]
struct RawPeriodMark {
    #[serde(rename = "NAME", default)]
    name: String,
    #[serde(rename = "MARK", default)]
    mark: Option<RawFinalMark>,
}

#[derive(Deserialize)]
struct RawFinalMark {
    #[serde(rename = "VALUE", default)]
    value: f64,
    #[serde(rename = "SHORT_NAME", default)]
    short_name: String,
}

pub fn request(session: &UserSession) -> ApiRequest {
    let body = PeriodMarksPayload {
        guid: session.user_guid.clone(),
        apikey: ahh_encrypt(&session.apikey),
        pdakey: crate::api::PDA_KEY.to_string(),
        sid: session.sid.clone(),
    };
    ApiRequest::post_json(
        &format!("{}/journals/periodmarks", API_BASE),
        &body,
        TIMEOUT_SECS,
    )
}

pub fn parse_finals(raw: &str) -> Vec<SubjectFinalsData> {
    parse_finals_checked(raw).unwrap_or_default()
}

pub fn parse_finals_checked(raw: &str) -> Result<Vec<SubjectFinalsData>, crate::api::FetchError> {
    let resp: PeriodMarksResponse =
        serde_json::from_str(raw).map_err(|_| crate::api::FetchError::BadData)?;
    if !resp.success {
        return Err(crate::api::FetchError::BadData);
    }
    Ok(resp.data.into_iter().map(build_subject).collect())
}

fn build_subject(raw: RawSubjectFinals) -> SubjectFinalsData {
    let subject = if !raw.name.trim().is_empty() {
        raw.name
    } else {
        raw.subject_name
    };

    let mut cells = Vec::with_capacity(PERIOD_ORDER.len());
    for &(label, aliases) in PERIOD_ORDER {
        let period = raw.periods.iter().find(|p| {
            let pn = p.name.trim().to_lowercase();
            aliases.iter().any(|a| pn == *a)
        });
        let mark = period.and_then(|p| p.mark.as_ref());
        let (display, color_val) = cell_from_mark(mark);
        cells.push(FinalCellData {
            label: label.to_string(),
            display,
            color_val,
        });
    }
    SubjectFinalsData {
        subject,
        marks: cells,
    }
}

fn cell_from_mark(mark: Option<&RawFinalMark>) -> (String, f64) {
    let Some(mark) = mark else {
        return ("—".to_string(), 0.0);
    };
    let short_name = mark.short_name.trim();
    if !short_name.is_empty() {
        return (short_name.to_string(), mark.value.max(0.0));
    }
    if mark.value > 0.0 {
        return (format!("{:.0}", mark.value), mark.value);
    }
    ("—".to_string(), 0.0)
}

pub fn finals_views(subjects: Vec<SubjectFinalsData>) -> Vec<SubjectFinalsView> {
    subjects
        .into_iter()
        .map(|s| SubjectFinalsView {
            subject: s.subject,
            marks: s
                .marks
                .into_iter()
                .map(|c| FinalMarkView {
                    label: c.label,
                    average: c.display,
                    average_val: c.color_val as f32,
                })
                .collect(),
        })
        .collect()
}

pub fn demo_finals() -> Vec<SubjectFinalsData> {
    let c = |label: &str, disp: &str, cv: f64| FinalCellData {
        label: label.into(),
        display: disp.into(),
        color_val: cv,
    };
    let row = |name: &str, q: [(&str, f64); 5]| SubjectFinalsData {
        subject: name.into(),
        marks: vec![
            c("1", q[0].0, q[0].1),
            c("2", q[1].0, q[1].1),
            c("3", q[2].0, q[2].1),
            c("4", q[3].0, q[3].1),
            c("Год", q[4].0, q[4].1),
        ],
    };
    vec![
        row(
            "Алгебра",
            [("5", 5.0), ("4", 4.0), ("5", 5.0), ("—", 0.0), ("—", 0.0)],
        ),
        row(
            "Русский язык",
            [("4", 4.0), ("4", 4.0), ("4", 4.0), ("—", 0.0), ("—", 0.0)],
        ),
        row(
            "Физика",
            [("4", 4.0), ("3", 3.0), ("4", 4.0), ("—", 0.0), ("—", 0.0)],
        ),
        row(
            "История",
            [("5", 5.0), ("5", 5.0), ("5", 5.0), ("—", 0.0), ("—", 0.0)],
        ),
        row(
            "Английский язык",
            [("5", 5.0), ("4", 4.0), ("5", 5.0), ("—", 0.0), ("—", 0.0)],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_official_marks_are_displayed() {
        let raw = r#"{"success":true,"data":[{"NAME":"Алгебра","SUBJECT_NAME":"Алгебра","PERIODS":[
            {"NAME":"1 четверть","MARK":{"VALUE":5,"SHORT_NAME":"5"},"AVERAGE":4.2},
            {"NAME":"2 четверть","MARK":null,"AVERAGE":"4,64"},
            {"NAME":"3 четверть","MARK":{},"AVERAGE":4.5},
            {"NAME":"4 четверть","MARK":{"SHORT_NAME":"зачёт"},"AVERAGE":4.8},
            {"NAME":"Годовая","MARK":{"VALUE":4},"AVERAGE":4.8}
        ]}]}"#;
        let subjects = parse_finals(raw);
        let cells = &subjects[0].marks;
        assert_eq!(cells[0].display, "5");
        assert_eq!(cells[0].color_val, 5.0);
        assert_eq!(cells[1].display, "—");
        assert_eq!(cells[1].color_val, 0.0);
        assert_eq!(cells[2].display, "—");
        assert_eq!(cells[3].display, "зачёт");
        assert_eq!(cells[3].color_val, 0.0);
        assert_eq!(cells[4].display, "4");
        assert_eq!(cells[4].color_val, 4.0);
    }

    #[test]
    fn year_has_no_average_fallback() {
        let raw = r#"{"success":true,"data":[{"NAME":"Физика","PERIODS":[
            {"NAME":"Годовая","MARK":null,"AVERAGE":4.8}
        ]}]}"#;
        let subjects = parse_finals(raw);
        assert_eq!(subjects[0].marks[4].display, "—");
    }

    #[test]
    fn views_keep_subjects_without_official_marks() {
        let raw = r#"{"success":true,"data":[{"NAME":"Физика","PERIODS":[
            {"NAME":"1 четверть","AVERAGE":4.8}
        ]}]}"#;
        let view = finals_views(parse_finals(raw));
        assert_eq!(view.len(), 1);
        assert_eq!(view[0].subject, "Физика");
        assert!(view[0].marks.iter().all(|mark| mark.average == "—"));
    }
}
