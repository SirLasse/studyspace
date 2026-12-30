use chrono::{Datelike, Duration, Local, NaiveDate};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::sync::Mutex;
use uuid::Uuid;

use crate::config::data_db_path;

pub struct DbState(pub Mutex<Connection>);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subject {
    pub id: String,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Goal {
    pub id: String,
    pub title: String,
    pub subject_id: Option<String>,
    pub completed: bool,
    pub target_date: String,
    pub created_at: String,
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteItem {
    pub id: String,
    pub content: String,
    pub subject_id: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudySession {
    pub id: String,
    pub mode: String, // "pomodoro" | "countdown" | "stopwatch"
    pub subject_id: Option<String>,
    pub subject_name: Option<String>,
    pub goal_id: Option<String>,
    pub duration_seconds: i64,
    pub completed: bool,
    pub started_at: String,
    pub ended_at: String,
    pub local_date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewSessionInput {
    pub mode: String,
    pub subject_id: Option<String>,
    pub goal_id: Option<String>,
    pub duration_seconds: i64,
    pub completed: bool,
    pub started_at: String,
    pub ended_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubjectBreakdown {
    pub subject_id: Option<String>,
    pub subject_name: String,
    pub color: String,
    pub seconds: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DayTotal {
    pub date: String,
    pub seconds: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatsSummary {
    pub today_seconds: i64,
    pub week_seconds: i64,
    pub month_seconds: i64,
    pub total_seconds: i64,
    pub sessions_count: i64,
    pub current_streak_days: i64,
    pub longest_streak_days: i64,
    pub subject_breakdown: Vec<SubjectBreakdown>,
    pub daily_series: Vec<DayTotal>,
    pub heatmap_year: i32,
    pub heatmap: Vec<DayTotal>,
}

pub fn init_db() -> Result<Connection, String> {
    let db_path = data_db_path()?;
    let conn = Connection::open(&db_path).map_err(|e| format!("Failed to open SQLite DB: {e}"))?;

    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA foreign_keys = ON;

        CREATE TABLE IF NOT EXISTS subjects (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL UNIQUE,
            color TEXT NOT NULL,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS goals (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            subject_id TEXT REFERENCES subjects(id) ON DELETE SET NULL,
            completed INTEGER NOT NULL DEFAULT 0,
            target_date TEXT NOT NULL,
            created_at TEXT NOT NULL,
            completed_at TEXT
        );

        CREATE TABLE IF NOT EXISTS sessions (
            id TEXT PRIMARY KEY,
            mode TEXT NOT NULL,
            subject_id TEXT REFERENCES subjects(id) ON DELETE SET NULL,
            goal_id TEXT REFERENCES goals(id) ON DELETE SET NULL,
            duration_seconds INTEGER NOT NULL,
            completed INTEGER NOT NULL DEFAULT 1,
            started_at TEXT NOT NULL,
            ended_at TEXT NOT NULL,
            local_date TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS notes (
            id TEXT PRIMARY KEY,
            content TEXT NOT NULL,
            subject_id TEXT REFERENCES subjects(id) ON DELETE SET NULL,
            created_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_sessions_date ON sessions(local_date);
        CREATE INDEX IF NOT EXISTS idx_goals_completed ON goals(completed, target_date);
        CREATE INDEX IF NOT EXISTS idx_notes_created ON notes(created_at DESC);
        ",
    )
    .map_err(|e| format!("Failed to initialize tables: {e}"))?;

    // Seed default subjects if table is empty
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM subjects", [], |r| r.get(0))
        .unwrap_or(0);
    if count == 0 {
        let now = Local::now().to_rfc3339();
        let defaults = [
            ("General", "#f0a868"),
            ("Deep Work", "#e06c75"),
            ("Coding", "#7ec4cf"),
            ("Reading", "#c9a0dc"),
            ("No Focus", "#8a7c71"),
        ];
        for (name, color) in defaults {
            let _ = conn.execute(
                "INSERT INTO subjects (id, name, color, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![Uuid::new_v4().to_string(), name, color, now],
            );
        }
    }

    Ok(conn)
}

pub fn list_subjects(conn: &Connection) -> Result<Vec<Subject>, String> {
    let mut stmt = conn
        .prepare("SELECT id, name, color FROM subjects ORDER BY created_at ASC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Subject {
                id: r.get(0)?,
                name: r.get(1)?,
                color: r.get(2)?,
            })
        })
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for item in rows {
        out.push(item.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

pub fn create_subject(conn: &Connection, name: String, color: String) -> Result<Subject, String> {
    let trimmed = name.trim().to_string();
    if trimmed.is_empty() {
        return Err("Subject name cannot be empty".into());
    }
    let id = Uuid::new_v4().to_string();
    let now = Local::now().to_rfc3339();
    conn.execute(
        "INSERT INTO subjects (id, name, color, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![id, trimmed, color, now],
    )
    .map_err(|e| format!("Failed to create subject: {e}"))?;
    Ok(Subject {
        id,
        name: trimmed,
        color,
    })
}

pub fn delete_subject(conn: &Connection, id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM subjects WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn list_goals(conn: &Connection, _include_completed_history: bool) -> Result<Vec<Goal>, String> {
    // Persist all goals across sessions/days until manually deleted by the user
    let mut stmt = conn
        .prepare(
            "SELECT id, title, subject_id, completed, target_date, created_at, completed_at
             FROM goals
             ORDER BY completed ASC, created_at DESC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], map_goal_row)
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for g in rows {
        out.push(g.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

fn map_goal_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Goal> {
    Ok(Goal {
        id: r.get(0)?,
        title: r.get(1)?,
        subject_id: r.get(2)?,
        completed: r.get::<_, i64>(3)? != 0,
        target_date: r.get(4)?,
        created_at: r.get(5)?,
        completed_at: r.get(6)?,
    })
}

pub fn create_goal(
    conn: &Connection,
    title: String,
    subject_id: Option<String>,
) -> Result<Goal, String> {
    let trimmed = title.trim().to_string();
    if trimmed.is_empty() {
        return Err("Goal title cannot be empty".into());
    }
    let id = Uuid::new_v4().to_string();
    let now = Local::now();
    let created_at = now.to_rfc3339();
    let target_date = now.format("%Y-%m-%d").to_string();
    conn.execute(
        "INSERT INTO goals (id, title, subject_id, completed, target_date, created_at, completed_at)
         VALUES (?1, ?2, ?3, 0, ?4, ?5, NULL)",
        params![id, trimmed, subject_id, target_date, created_at],
    )
    .map_err(|e| e.to_string())?;
    Ok(Goal {
        id,
        title: trimmed,
        subject_id,
        completed: false,
        target_date,
        created_at,
        completed_at: None,
    })
}

pub fn toggle_goal(conn: &Connection, id: &str) -> Result<Goal, String> {
    let current: i64 = conn
        .query_row("SELECT completed FROM goals WHERE id = ?1", params![id], |r| {
            r.get(0)
        })
        .map_err(|e| e.to_string())?;
    let next = if current == 0 { 1 } else { 0 };
    let completed_at = if next == 1 {
        Some(Local::now().to_rfc3339())
    } else {
        None
    };
    conn.execute(
        "UPDATE goals SET completed = ?1, completed_at = ?2 WHERE id = ?3",
        params![next, completed_at, id],
    )
    .map_err(|e| e.to_string())?;
    conn.query_row(
        "SELECT id, title, subject_id, completed, target_date, created_at, completed_at FROM goals WHERE id = ?1",
        params![id],
        map_goal_row,
    )
    .map_err(|e| e.to_string())
}

pub fn delete_goal(conn: &Connection, id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM goals WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn list_notes(conn: &Connection) -> Result<Vec<NoteItem>, String> {
    let mut stmt = conn
        .prepare("SELECT id, content, subject_id, created_at FROM notes ORDER BY created_at DESC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(NoteItem {
                id: r.get(0)?,
                content: r.get(1)?,
                subject_id: r.get(2)?,
                created_at: r.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for item in rows {
        out.push(item.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

pub fn create_note(
    conn: &Connection,
    content: String,
    subject_id: Option<String>,
) -> Result<NoteItem, String> {
    let trimmed = content.trim().to_string();
    if trimmed.is_empty() {
        return Err("Note cannot be empty".into());
    }
    let id = Uuid::new_v4().to_string();
    let created_at = Local::now().to_rfc3339();
    conn.execute(
        "INSERT INTO notes (id, content, subject_id, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![id, trimmed, subject_id, created_at],
    )
    .map_err(|e| e.to_string())?;
    Ok(NoteItem {
        id,
        content: trimmed,
        subject_id,
        created_at,
    })
}

pub fn delete_note(conn: &Connection, id: &str) -> Result<(), String> {
    conn.execute("DELETE FROM notes WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn export_notes_markdown(conn: &Connection, target_path: &str) -> Result<(), String> {
    let notes = list_notes(conn)?;
    let subjects = list_subjects(conn)?;
    let subj_map: HashMap<String, String> = subjects.into_iter().map(|s| (s.id, s.name)).collect();

    let mut md = format!(
        "# StudySpace Brain-Dump ({})\n\n",
        Local::now().format("%Y-%m-%d %H:%M")
    );
    for n in notes {
        let date_short = n.created_at.get(0..16).unwrap_or(&n.created_at).replace('T', " ");
        let tag = n
            .subject_id
            .as_ref()
            .and_then(|sid| subj_map.get(sid))
            .map(|name| format!(" `#{name}`"))
            .unwrap_or_default();
        md.push_str(&format!("- {}{} *(_{}_)*\n", n.content, tag, date_short));
    }
    fs::write(target_path, md).map_err(|e| format!("Markdown export failed: {e}"))?;
    Ok(())
}

pub fn log_session(conn: &Connection, input: NewSessionInput) -> Result<StudySession, String> {
    let id = Uuid::new_v4().to_string();
    let local_date = Local::now().format("%Y-%m-%d").to_string();
    conn.execute(
        "INSERT INTO sessions (id, mode, subject_id, goal_id, duration_seconds, completed, started_at, ended_at, local_date)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            id,
            input.mode,
            input.subject_id,
            input.goal_id,
            input.duration_seconds,
            if input.completed { 1 } else { 0 },
            input.started_at,
            input.ended_at,
            local_date
        ],
    )
    .map_err(|e| e.to_string())?;

    let subject_name: Option<String> = match &input.subject_id {
        Some(sid) => conn
            .query_row("SELECT name FROM subjects WHERE id = ?1", params![sid], |r| {
                r.get(0)
            })
            .ok(),
        None => None,
    };

    Ok(StudySession {
        id,
        mode: input.mode,
        subject_id: input.subject_id,
        subject_name,
        goal_id: input.goal_id,
        duration_seconds: input.duration_seconds,
        completed: input.completed,
        started_at: input.started_at,
        ended_at: input.ended_at,
        local_date,
    })
}

pub fn list_recent_sessions(conn: &Connection, limit: i64) -> Result<Vec<StudySession>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT s.id, s.mode, s.subject_id, sub.name, s.goal_id, s.duration_seconds,
                    s.completed, s.started_at, s.ended_at, s.local_date
             FROM sessions s
             LEFT JOIN subjects sub ON sub.id = s.subject_id
             ORDER BY s.ended_at DESC
             LIMIT ?1",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![limit], |r| {
            Ok(StudySession {
                id: r.get(0)?,
                mode: r.get(1)?,
                subject_id: r.get(2)?,
                subject_name: r.get(3)?,
                goal_id: r.get(4)?,
                duration_seconds: r.get(5)?,
                completed: r.get::<_, i64>(6)? != 0,
                started_at: r.get(7)?,
                ended_at: r.get(8)?,
                local_date: r.get(9)?,
            })
        })
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for item in rows {
        out.push(item.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

pub fn get_stats(conn: &Connection, range: &str) -> Result<StatsSummary, String> {
    let today = Local::now().date_naive();
    let today_str = today.format("%Y-%m-%d").to_string();
    let week_start = today - Duration::days(today.weekday().num_days_from_monday() as i64);
    let week_start_str = week_start.format("%Y-%m-%d").to_string();
    let month_start = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today);
    let month_start_str = month_start.format("%Y-%m-%d").to_string();

    let today_seconds: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(duration_seconds), 0) FROM sessions WHERE local_date = ?1",
            params![today_str],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let week_seconds: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(duration_seconds), 0) FROM sessions WHERE local_date >= ?1",
            params![week_start_str],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let month_seconds: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(duration_seconds), 0) FROM sessions WHERE local_date >= ?1",
            params![month_start_str],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let (total_seconds, sessions_count): (i64, i64) = conn
        .query_row(
            "SELECT COALESCE(SUM(duration_seconds), 0), COUNT(*) FROM sessions",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap_or((0, 0));

    // Subject breakdown filtered by range
    let cutoff = match range {
        "day" => Some(today_str.clone()),
        "week" => Some(week_start_str.clone()),
        "month" => Some(month_start_str.clone()),
        _ => None,
    };

    let mut subject_breakdown = Vec::new();
    if let Some(c) = cutoff {
        let mut stmt = conn
            .prepare(
                "SELECT s.subject_id, COALESCE(sub.name, 'No Subject'), COALESCE(sub.color, '#a89f96'),
                        COALESCE(SUM(s.duration_seconds), 0) as total
                 FROM sessions s
                 LEFT JOIN subjects sub ON sub.id = s.subject_id
                 WHERE s.local_date >= ?1
                 GROUP BY s.subject_id
                 ORDER BY total DESC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![c], |r| {
                Ok(SubjectBreakdown {
                    subject_id: r.get(0)?,
                    subject_name: r.get(1)?,
                    color: r.get(2)?,
                    seconds: r.get(3)?,
                })
            })
            .map_err(|e| e.to_string())?;
        for r in rows {
            subject_breakdown.push(r.map_err(|e| e.to_string())?);
        }
    } else {
        let mut stmt = conn
            .prepare(
                "SELECT s.subject_id, COALESCE(sub.name, 'No Subject'), COALESCE(sub.color, '#a89f96'),
                        COALESCE(SUM(s.duration_seconds), 0) as total
                 FROM sessions s
                 LEFT JOIN subjects sub ON sub.id = s.subject_id
                 GROUP BY s.subject_id
                 ORDER BY total DESC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(SubjectBreakdown {
                    subject_id: r.get(0)?,
                    subject_name: r.get(1)?,
                    color: r.get(2)?,
                    seconds: r.get(3)?,
                })
            })
            .map_err(|e| e.to_string())?;
        for r in rows {
            subject_breakdown.push(r.map_err(|e| e.to_string())?);
        }
    }

    // Aggregate totals by date
    let mut by_date: HashMap<String, i64> = HashMap::new();
    {
        let mut stmt = conn
            .prepare("SELECT local_date, SUM(duration_seconds) FROM sessions GROUP BY local_date")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
            .map_err(|e| e.to_string())?;
        for row in rows.flatten() {
            by_date.insert(row.0, row.1);
        }
    }

    // Last 14 days series
    let mut daily_series = Vec::with_capacity(14);
    for i in (0..14).rev() {
        let d = today - Duration::days(i);
        let key = d.format("%Y-%m-%d").to_string();
        let secs = *by_date.get(&key).unwrap_or(&0);
        daily_series.push(DayTotal {
            date: key,
            seconds: secs,
        });
    }

    // Full current calendar year heatmap (Jan 1 .. Dec 31)
    let current_year = today.year();
    let year_start = NaiveDate::from_ymd_opt(current_year, 1, 1).unwrap_or(today);
    let year_end = NaiveDate::from_ymd_opt(current_year, 12, 31).unwrap_or(today);
    let mut heatmap = Vec::with_capacity(366);
    let mut day_cursor = year_start;
    while day_cursor <= year_end {
        let key = day_cursor.format("%Y-%m-%d").to_string();
        let secs = *by_date.get(&key).unwrap_or(&0);
        heatmap.push(DayTotal {
            date: key,
            seconds: secs,
        });
        day_cursor += Duration::days(1);
    }

    // Streaks (any day with >= 60s of focus counts)
    let active_dates: HashSet<NaiveDate> = by_date
        .iter()
        .filter(|(_, &secs)| secs >= 60)
        .filter_map(|(k, _)| NaiveDate::parse_from_str(k, "%Y-%m-%d").ok())
        .collect();

    let mut current_streak = 0i64;
    let mut cursor = if active_dates.contains(&today) {
        today
    } else {
        today - Duration::days(1)
    };
    while active_dates.contains(&cursor) {
        current_streak += 1;
        cursor -= Duration::days(1);
    }

    let mut sorted_dates: Vec<NaiveDate> = active_dates.into_iter().collect();
    sorted_dates.sort();
    let mut longest_streak = 0i64;
    let mut run = 0i64;
    let mut prev: Option<NaiveDate> = None;
    for d in sorted_dates {
        if let Some(p) = prev {
            if d == p + Duration::days(1) {
                run += 1;
            } else {
                run = 1;
            }
        } else {
            run = 1;
        }
        if run > longest_streak {
            longest_streak = run;
        }
        prev = Some(d);
    }

    Ok(StatsSummary {
        today_seconds,
        week_seconds,
        month_seconds,
        total_seconds,
        sessions_count,
        current_streak_days: current_streak,
        longest_streak_days: longest_streak,
        subject_breakdown,
        daily_series,
        heatmap_year: current_year,
        heatmap,
    })
}

fn sanitize_csv_cell(raw: &str) -> String {
    let trimmed = raw.replace('"', "\"\"");
    let first = trimmed.chars().next();
    if matches!(first, Some('=' | '+' | '-' | '@' | '\t' | '\r')) {
        format!("'{trimmed}")
    } else {
        trimmed
    }
}

pub fn export_data(conn: &Connection, format: &str, target_path: &str) -> Result<(), String> {
    let sessions = list_recent_sessions(conn, 100_000)?;
    let goals = list_goals(conn, true)?;
    let subjects = list_subjects(conn)?;

    let content = match format {
        "csv" => {
            let mut csv = String::from("id,date,mode,subject,duration_seconds,completed,started_at,ended_at\n");
            for s in sessions {
                let subj = sanitize_csv_cell(&s.subject_name.unwrap_or_default());
                csv.push_str(&format!(
                    "{},{},{},\"{}\",{},{},{},{}\n",
                    s.id,
                    s.local_date,
                    s.mode,
                    subj,
                    s.duration_seconds,
                    s.completed,
                    s.started_at,
                    s.ended_at
                ));
            }
            csv
        }
        _ => {
            let payload = serde_json::json!({
                "exported_at": Local::now().to_rfc3339(),
                "subjects": subjects,
                "goals": goals,
                "sessions": sessions,
            });
            serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?
        }
    };

    fs::write(target_path, content).map_err(|e| format!("Export failed: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "
            PRAGMA foreign_keys = ON;
            CREATE TABLE subjects (id TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE, color TEXT NOT NULL, created_at TEXT NOT NULL);
            CREATE TABLE goals (id TEXT PRIMARY KEY, title TEXT NOT NULL, subject_id TEXT REFERENCES subjects(id) ON DELETE SET NULL, completed INTEGER NOT NULL DEFAULT 0, target_date TEXT NOT NULL, created_at TEXT NOT NULL, completed_at TEXT);
            CREATE TABLE sessions (id TEXT PRIMARY KEY, mode TEXT NOT NULL, subject_id TEXT REFERENCES subjects(id) ON DELETE SET NULL, goal_id TEXT REFERENCES goals(id) ON DELETE SET NULL, duration_seconds INTEGER NOT NULL, completed INTEGER NOT NULL DEFAULT 1, started_at TEXT NOT NULL, ended_at TEXT NOT NULL, local_date TEXT NOT NULL);
            CREATE TABLE notes (id TEXT PRIMARY KEY, content TEXT NOT NULL, subject_id TEXT REFERENCES subjects(id) ON DELETE SET NULL, created_at TEXT NOT NULL);
            ",
        )
        .unwrap();
        conn
    }

    #[test]
    fn crud_stats_exports_and_csv_injection_protection() {
        let conn = test_conn();

        // Subjects CRUD + empty rejection
        assert!(create_subject(&conn, "   ".into(), "#fff".into()).is_err());
        let sub = create_subject(&conn, "=CMD|' /C calc'!A0".into(), "#e06c75".into()).unwrap();
        assert_eq!(list_subjects(&conn).unwrap().len(), 1);

        // Goals persist across toggle
        let g = create_goal(&conn, "Read chapter 1".into(), Some(sub.id.clone())).unwrap();
        let toggled = toggle_goal(&conn, &g.id).unwrap();
        assert!(toggled.completed);
        assert_eq!(list_goals(&conn, false).unwrap().len(), 1);

        // Notes CRUD + Markdown export
        assert!(create_note(&conn, "".into(), None).is_err());
        let n = create_note(&conn, "Remember key insight".into(), Some(sub.id.clone())).unwrap();
        assert_eq!(list_notes(&conn).unwrap().len(), 1);
        let tmp_md = std::env::temp_dir().join("studyspace_test_notes.md");
        export_notes_markdown(&conn, tmp_md.to_str().unwrap()).unwrap();
        let md_out = fs::read_to_string(&tmp_md).unwrap();
        assert!(md_out.contains("Remember key insight"));
        let _ = fs::remove_file(&tmp_md);
        delete_note(&conn, &n.id).unwrap();
        assert_eq!(list_notes(&conn).unwrap().len(), 0);

        // Sessions & Stats (full-year heatmap, streak, CSV sanitization)
        let now = Local::now().to_rfc3339();
        log_session(
            &conn,
            NewSessionInput {
                mode: "pomodoro".into(),
                subject_id: Some(sub.id.clone()),
                goal_id: Some(g.id.clone()),
                duration_seconds: 1500,
                completed: true,
                started_at: now.clone(),
                ended_at: now,
            },
        )
        .unwrap();

        let stats = get_stats(&conn, "week").unwrap();
        assert_eq!(stats.today_seconds, 1500);
        assert_eq!(stats.current_streak_days, 1);
        assert!(stats.heatmap.len() >= 365 && stats.heatmap.len() <= 366);

        let tmp_csv = std::env::temp_dir().join("studyspace_test_export.csv");
        export_data(&conn, "csv", tmp_csv.to_str().unwrap()).unwrap();
        let csv_out = fs::read_to_string(&tmp_csv).unwrap();
        // Verify CSV formula injection is neutralized with leading single quote
        assert!(csv_out.contains("\"'=CMD|' /C calc'!A0\""));
        let _ = fs::remove_file(&tmp_csv);

        let tmp_json = std::env::temp_dir().join("studyspace_test_export.json");
        export_data(&conn, "json", tmp_json.to_str().unwrap()).unwrap();
        let json_out = fs::read_to_string(&tmp_json).unwrap();
        assert!(json_out.contains("\"sessions\""));
        let _ = fs::remove_file(&tmp_json);

        // Subject deletion cascades to SET NULL without failing
        delete_subject(&conn, &sub.id).unwrap();
        assert_eq!(list_subjects(&conn).unwrap().len(), 0);
        delete_goal(&conn, &g.id).unwrap();
        assert_eq!(list_goals(&conn, true).unwrap().len(), 0);
    }
}
