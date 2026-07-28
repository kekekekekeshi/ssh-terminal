use rusqlite::{self as rusqlite_conn, params};
use serde::{Serialize, Deserialize};
use std::sync::Mutex;
use aes::Aes256;
use cbc::cipher::{BlockEncryptMut, BlockDecryptMut, KeyIvInit};
use cbc::cipher::block_padding::Pkcs7;
use rand::RngCore;

type Aes256CbcEnc = cbc::Encryptor<Aes256>;
type Aes256CbcDec = cbc::Decryptor<Aes256>;

const ENCRYPTION_KEY: &[u8; 32] = b"ssh-manager-2024-encryption-key!";

fn encrypt(text: &str) -> String {
    let mut iv = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut iv);
    let cipher = Aes256CbcEnc::new(ENCRYPTION_KEY.into(), &iv.into());
    let mut buf = vec![0u8; text.len() + 16];
    buf[..text.len()].copy_from_slice(text.as_bytes());
    let encrypted = cipher.encrypt_padded_mut::<Pkcs7>(&mut buf, text.len()).unwrap();
    format!("{}:{}", hex::encode(iv), hex::encode(encrypted))
}

fn decrypt(text: &str) -> Result<String, String> {
    let parts: Vec<&str> = text.split(':').collect();
    if parts.len() != 2 {
        return Err("Invalid encrypted format".into());
    }
    let iv = hex::decode(parts[0]).map_err(|e| e.to_string())?;
    let encrypted = hex::decode(parts[1]).map_err(|e| e.to_string())?;
    let cipher = Aes256CbcDec::new(ENCRYPTION_KEY.into(), iv.as_slice().into());
    let mut buf = encrypted.clone();
    let decrypted = cipher.decrypt_padded_mut::<Pkcs7>(&mut buf).map_err(|e| e.to_string())?;
    String::from_utf8(decrypted.to_vec()).map_err(|e| e.to_string())
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub theme: String,
    pub font_family: String,
    pub font_size: i64,
    pub connection_timeout: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Group {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SshConnection {
    #[serde(default)]
    pub id: i64,
    pub name: String,
    pub host: String,
    pub port: i64,
    pub username: String,
    pub password: String,
    pub timeout: i64,
    pub group_id: Option<i64>,
    pub group_name: Option<String>,
    pub created_at: Option<String>,
}

pub struct DatabaseService {
    conn: Mutex<rusqlite_conn::Connection>,
}

impl DatabaseService {
    pub fn new(db_path: &str) -> Result<Self, String> {
        let conn = rusqlite_conn::Connection::open(db_path).map_err(|e| e.to_string())?;
        conn.pragma_update(None, "journal_mode", "WAL").map_err(|e| e.to_string())?;
        Ok(Self { conn: Mutex::new(conn) })
    }

    pub fn init(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS groups (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                description TEXT,
                created_at TEXT DEFAULT (datetime('now', 'localtime'))
            );
            CREATE TABLE IF NOT EXISTS connections (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                host TEXT NOT NULL,
                port INTEGER NOT NULL DEFAULT 22,
                username TEXT NOT NULL,
                password TEXT NOT NULL,
                timeout INTEGER DEFAULT 30,
                group_id INTEGER,
                created_at TEXT DEFAULT (datetime('now', 'localtime')),
                FOREIGN KEY (group_id) REFERENCES groups(id)
            );
            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT
            );"
        ).map_err(|e| e.to_string())?;

        let default_group: Option<i64> = conn
            .query_row("SELECT id FROM groups WHERE name = ?", params!["默认分组"], |row| row.get(0))
            .ok();
        if default_group.is_none() {
            conn.execute(
                "INSERT INTO groups (name, description) VALUES (?, ?)",
                params!["默认分组", "默认连接分组"],
            ).map_err(|e| e.to_string())?;
        }

        let defaults = vec![
            ("theme", "light"),
            ("fontFamily", "仿宋_GB2312"),
            ("fontSize", "14"),
            ("connectionTimeout", "30"),
        ];
        for (key, value) in defaults {
            conn.execute(
                "INSERT OR IGNORE INTO settings (key, value) VALUES (?, ?)",
                params![key, value],
            ).map_err(|e| e.to_string())?;
        }

        Ok(())
    }

    pub fn get_settings(&self) -> Result<AppSettings, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn.prepare("SELECT key, value FROM settings").map_err(|e| e.to_string())?;
        let rows = stmt.query_map([], |row| {
            let key: String = row.get(0)?;
            let value: String = row.get(1)?;
            Ok((key, value))
        }).map_err(|e| e.to_string())?;

        let mut settings = std::collections::HashMap::new();
        for row in rows {
            let (key, value) = row.map_err(|e| e.to_string())?;
            settings.insert(key, value);
        }

        Ok(AppSettings {
            theme: settings.get("theme").cloned().unwrap_or_else(|| "light".into()),
            font_family: settings.get("fontFamily").cloned().unwrap_or_else(|| "仿宋_GB2312".into()),
            font_size: settings.get("fontSize").and_then(|v| v.parse().ok()).unwrap_or(14),
            connection_timeout: settings.get("connectionTimeout").and_then(|v| v.parse().ok()).unwrap_or(30),
        })
    }

    pub fn save_settings(&self, settings: AppSettings) -> Result<AppSettings, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let updates = vec![
            ("theme", settings.theme.clone()),
            ("fontFamily", settings.font_family.clone()),
            ("fontSize", settings.font_size.to_string()),
            ("connectionTimeout", settings.connection_timeout.to_string()),
        ];
        for (key, value) in &updates {
            conn.execute(
                "INSERT OR REPLACE INTO settings (key, value) VALUES (?, ?)",
                params![key, value],
            ).map_err(|e| e.to_string())?;
        }
        drop(conn);
        self.get_settings()
    }

    pub fn get_groups(&self) -> Result<Vec<Group>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn.prepare("SELECT id, name, description, created_at FROM groups ORDER BY id").map_err(|e| e.to_string())?;
        let rows = stmt.query_map([], |row| {
            Ok(Group {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                created_at: row.get(3)?,
            })
        }).map_err(|e| e.to_string())?;

        let mut groups = Vec::new();
        for row in rows {
            groups.push(row.map_err(|e| e.to_string())?);
        }
        Ok(groups)
    }

    pub fn create_group(&self, name: &str, description: Option<&str>) -> Result<Group, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO groups (name, description) VALUES (?, ?)",
            params![name, description],
        ).map_err(|e| e.to_string())?;
        let id = conn.last_insert_rowid();
        Ok(Group {
            id,
            name: name.to_string(),
            description: description.map(|s| s.to_string()),
            created_at: None,
        })
    }

    pub fn delete_group(&self, id: i64) -> Result<bool, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let default_id: Option<i64> = conn
            .query_row("SELECT id FROM groups WHERE name = ?", params!["默认分组"], |row| row.get(0))
            .ok();

        if let Some(default_id) = default_id {
            if id == default_id {
                return Err("不能删除默认分组".to_string());
            }
        }
        conn.execute("DELETE FROM connections WHERE group_id = ?", params![id]).map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM groups WHERE id = ?", params![id]).map_err(|e| e.to_string())?;
        Ok(true)
    }

    pub fn get_connections(&self) -> Result<Vec<SshConnection>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn.prepare(
            "SELECT c.id, c.name, c.host, c.port, c.username, c.password, c.timeout, c.group_id, g.name, c.created_at
             FROM connections c
             LEFT JOIN groups g ON c.group_id = g.id
             ORDER BY c.name"
        ).map_err(|e| e.to_string())?;

        let rows = stmt.query_map([], |row| {
            let password_enc: String = row.get(5)?;
            let password = decrypt(&password_enc).unwrap_or_default();
            Ok(SshConnection {
                id: row.get(0)?,
                name: row.get(1)?,
                host: row.get(2)?,
                port: row.get(3)?,
                username: row.get(4)?,
                password,
                timeout: row.get(6)?,
                group_id: row.get(7)?,
                group_name: row.get(8)?,
                created_at: row.get(9)?,
            })
        }).map_err(|e| e.to_string())?;

        let mut connections = Vec::new();
        for row in rows {
            connections.push(row.map_err(|e| e.to_string())?);
        }
        Ok(connections)
    }

    pub fn get_connection_by_id(&self, id: i64) -> Result<SshConnection, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn.prepare(
            "SELECT id, name, host, port, username, password, timeout, group_id, created_at
             FROM connections WHERE id = ?"
        ).map_err(|e| e.to_string())?;

        let row = stmt.query_row(params![id], |row| {
            let password_enc: String = row.get(5)?;
            let password = decrypt(&password_enc).unwrap_or_default();
            Ok(SshConnection {
                id: row.get(0)?,
                name: row.get(1)?,
                host: row.get(2)?,
                port: row.get(3)?,
                username: row.get(4)?,
                password,
                timeout: row.get(6)?,
                group_id: row.get(7)?,
                group_name: None,
                created_at: row.get(8)?,
            })
        }).map_err(|e| e.to_string())?;

        Ok(row)
    }

    pub fn create_connection(&self, conn: &SshConnection) -> Result<SshConnection, String> {
        let db = self.conn.lock().map_err(|e| e.to_string())?;
        let encrypted_password = encrypt(&conn.password);
        db.execute(
            "INSERT INTO connections (name, host, port, username, password, timeout, group_id)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
            params![
                conn.name, conn.host, conn.port, conn.username,
                encrypted_password, conn.timeout, conn.group_id
            ],
        ).map_err(|e| e.to_string())?;
        let id = db.last_insert_rowid();
        Ok(SshConnection { id, ..conn.clone() })
    }

    pub fn delete_connection(&self, id: i64) -> Result<bool, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM connections WHERE id = ?", params![id]).map_err(|e| e.to_string())?;
        Ok(true)
    }

    pub fn update_connection(&self, id: i64, conn: &SshConnection) -> Result<bool, String> {
        let db = self.conn.lock().map_err(|e| e.to_string())?;
        let encrypted_password = encrypt(&conn.password);
        db.execute(
            "UPDATE connections SET name = ?, host = ?, port = ?, username = ?, password = ?, timeout = ?, group_id = ? WHERE id = ?",
            params![
                conn.name, conn.host, conn.port, conn.username,
                encrypted_password, conn.timeout, conn.group_id, id
            ],
        ).map_err(|e| e.to_string())?;
        Ok(true)
    }
}
