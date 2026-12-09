use crate::db::helpers;
use rusqlite::{Transaction, params};
use uuid::Uuid;

pub mod credits {
    use super::*;
    pub fn insert(
        transaction: &Transaction<'_>,
        title_id: &str,
        credit_type: &str,
        names: &str,
    ) -> rusqlite::Result<()> {
        for (position, name) in helpers::comma_values(names).enumerate() {
            let person_id = Uuid::new_v4().to_string();
            transaction.execute(
                "INSERT INTO people (id, name) VALUES (?1, ?2) ON CONFLICT(name) DO NOTHING",
                params![person_id, name],
            )?;
            let existing_id: String = transaction.query_row(
                "SELECT id FROM people WHERE name = ?1",
                params![name],
                |row| row.get(0),
            )?;
            transaction.execute(
                "INSERT INTO title_credits (title_id, person_id, credit_type, position) VALUES (?1, ?2, ?3, ?4)",
                params![title_id, existing_id, credit_type, position as i64],
            )?;
        }
        Ok(())
    }
}

pub mod genres {
    use super::*;
    pub fn insert(
        transaction: &Transaction<'_>,
        title_id: &str,
        genres: &str,
    ) -> rusqlite::Result<()> {
        for (position, genre) in helpers::comma_values(genres).enumerate() {
            let genre_id = Uuid::new_v4().to_string();
            transaction.execute(
                "INSERT INTO genres (id, name) VALUES (?1, ?2) ON CONFLICT(name) DO NOTHING",
                params![genre_id, genre],
            )?;
            let existing_id: String = transaction.query_row(
                "SELECT id FROM genres WHERE name = ?1",
                params![genre],
                |row| row.get(0),
            )?;
            transaction.execute(
                "INSERT INTO title_genres (title_id, genre_id, position) VALUES (?1, ?2, ?3)",
                params![title_id, existing_id, position as i64],
            )?;
        }
        Ok(())
    }
}
