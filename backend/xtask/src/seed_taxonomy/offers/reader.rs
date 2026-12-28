use std::path::Path;

use crate::seed_taxonomy::offers::{Offer, OffersError, html::html_to_text};

pub fn read_offers(db_path: &Path) -> Result<Vec<Offer>, OffersError> {
    let connection =
        rusqlite::Connection::open_with_flags(db_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(OffersError::connection(db_path))?;
    query_offers(&connection)
}

fn query_offers(connection: &rusqlite::Connection) -> Result<Vec<Offer>, OffersError> {
    let mut stmt = connection
        .prepare("SELECT title, description, fingerprint FROM offers ORDER BY first_seen")?;
    stmt.query_map([], |row| {
        let title: String = row.get(0)?;
        let description: String = row.get(1)?;
        Ok(Offer {
            title: html_to_text(&title),
            description: html_to_text(&description),
            fingerprint: row.get(2)?,
        })
    })?
    .collect::<Result<Vec<_>, _>>()
    .map_err(OffersError::from)
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use rstest::{fixture, rstest};

    use super::*;

    const SCHEMA: &str = "
        CREATE TABLE IF NOT EXISTS offers (
            fingerprint TEXT PRIMARY KEY NOT NULL,
            title TEXT NOT NULL,
            description TEXT NOT NULL,
            first_seen TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );";

    const OFFERS: [(&str, &str, &str, &str); 4] = [
        ("fp-1", "Backend dev", "Rust & SQL", "2026-12-01 10:00:00"),
        (
            "fp-2",
            "Frontend dev",
            "React & TanStack query",
            "2026-12-15 12:30:00",
        ),
        ("fp-3", "Data engineer", "Pipelines", "2026-11-15 09:00:00"),
        (
            "fp-4",
            "DevOps engineer",
            "AWS · EKS · RDS",
            "2026-11-08 16:00:00",
        ),
    ];

    #[fixture]
    fn connection() -> rusqlite::Connection {
        let conn =
            rusqlite::Connection::open_in_memory().expect("Connection::open_in_memory to work.");
        conn.execute_batch(SCHEMA)
            .expect("In-Memory DB seeding to work.");
        for offer in OFFERS {
            conn.execute(
                "
                INSERT INTO offers (fingerprint, title, description, first_seen)
                VALUES (?1, ?2, ?3, ?4);
            ",
                offer,
            )
            .expect("Insert to work");
        }
        conn
    }

    #[rstest]
    fn query_offers_should_return_all_ordered(connection: rusqlite::Connection) -> Result<()> {
        let offers = query_offers(&connection)?;
        let fingerprints: Vec<_> = offers.iter().map(|o| o.fingerprint.as_str()).collect();
        assert_eq!(fingerprints, ["fp-4", "fp-3", "fp-1", "fp-2"]);
        Ok(())
    }

    #[rstest]
    fn read_offers_with_nonexisting_path_does_not_create_file() -> Result<()> {
        let tmpdir = tempfile::tempdir()?;
        let db_path = tmpdir.path().join("test.sqlite3");
        let result = read_offers(&db_path);
        assert!(matches!(result, Err(OffersError::Connection { .. })));
        Ok(())
    }
}
