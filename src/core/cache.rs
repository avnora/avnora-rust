use std::collections::HashMap;
use std::time::{Duration, Instant};

pub struct Cache {
    items: HashMap<String, (String, Option<Instant>)>,
}

impl Cache {
    pub fn new() -> Self { Self { items: HashMap::new() } }
    pub fn put(&mut self, key: &str, val: &str, ttl_secs: u64) {
        let exp = if ttl_secs > 0 { Some(Instant::now() + Duration::from_secs(ttl_secs)) } else { None };
        self.items.insert(key.into(), (val.into(), exp));
    }
    pub fn get(&mut self, key: &str) -> Option<String> {
        if let Some((v, exp)) = self.items.get(key) {
            if let Some(t) = exp {
                if Instant::now() > *t {
                    self.items.remove(key);
                    return None;
                }
            }
            return Some(v.clone());
        }
        None
    }
    pub fn forget(&mut self, key: &str) -> bool { self.items.remove(key).is_some() }
    pub fn clear(&mut self) { self.items.clear(); }
}

pub struct EventBus {
    listeners: HashMap<String, Vec<fn(&str)>>,
}

impl EventBus {
    pub fn new() -> Self { Self { listeners: HashMap::new() } }
    pub fn listen(&mut self, event: &str, cb: fn(&str)) {
        self.listeners.entry(event.into()).or_default().push(cb);
    }
    pub fn dispatch(&self, event: &str, payload: &str) -> usize {
        if let Some(list) = self.listeners.get(event) {
            for cb in list { cb(payload); }
            return list.len();
        }
        0
    }
}

pub struct AuthStore {
    tokens: HashMap<String, String>,
    seq: u64,
}

impl AuthStore {
    pub fn new() -> Self { Self { tokens: HashMap::new(), seq: 0 } }
    pub fn create_token(&mut self, user_id: &str) -> String {
        self.seq += 1;
        let tok = format!("{}|nx_tok_{}", user_id, self.seq);
        self.tokens.insert(tok.clone(), user_id.into());
        tok
    }
    pub fn user_from_token(&self, bearer: &str) -> Option<&str> {
        let raw = bearer.strip_prefix("Bearer ").unwrap_or(bearer);
        self.tokens.get(raw).map(|s| s.as_str())
    }
    pub fn revoke_token(&mut self, bearer: &str) -> bool {
        let raw = bearer.strip_prefix("Bearer ").unwrap_or(bearer);
        self.tokens.remove(raw).is_some()
    }
}

pub struct Gate {
    abilities: HashMap<String, fn(&str) -> bool>,
}

impl Gate {
    pub fn new() -> Self { Self { abilities: HashMap::new() } }
    pub fn define(&mut self, ability: &str, f: fn(&str) -> bool) { self.abilities.insert(ability.into(), f); }
    pub fn allows(&self, ability: &str, user: &str) -> bool {
        self.abilities.get(ability).map(|f| f(user)).unwrap_or(false)
    }
}

pub struct RateLimiter {
    max_attempts: usize,
    hits: HashMap<String, usize>,
}

impl RateLimiter {
    pub fn new(max_attempts: usize) -> Self { Self { max_attempts, hits: HashMap::new() } }
    pub fn allow(&mut self, key: &str) -> bool {
        let count = self.hits.entry(key.into()).or_insert(0);
        *count += 1;
        *count <= self.max_attempts
    }
}
