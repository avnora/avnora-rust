use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct User {
    pub id: Option<i64>,
    pub uuid: String,
    pub email: String,
    pub username: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
    pub status: i32,
    pub role: String,
    pub created_at: String,
}

impl User {
    pub fn table_name() -> &'static str { "users" }
    pub fn display_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name).trim().to_string()
    }
    pub fn to_map(&self) -> HashMap<String, String> {
        let mut m = HashMap::new();
        m.insert("uuid".into(), self.uuid.clone());
        m.insert("email".into(), self.email.clone());
        m.insert("username".into(), self.username.clone());
        m.insert("password".into(), self.password.clone());
        m.insert("first_name".into(), self.first_name.clone());
        m.insert("last_name".into(), self.last_name.clone());
        m.insert("status".into(), self.status.to_string());
        m.insert("role".into(), self.role.clone());
        m
    }
}

#[derive(Clone, Debug, Default)]
pub struct EmailLog {
    pub id: Option<i64>,
    pub recipient: String,
    pub subject: String,
    pub body: String,
    pub status: String,
    pub error_message: Option<String>,
}

impl EmailLog { pub fn table_name() -> &'static str { "email_logs" } }

#[derive(Clone, Debug, Default)]
pub struct SystemSetting {
    pub id: Option<i64>,
    pub key_name: String,
    pub key_value: String,
}

impl SystemSetting { pub fn table_name() -> &'static str { "system_settings" } }
