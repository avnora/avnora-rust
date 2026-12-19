use std::collections::HashMap;

pub type Handler = fn(&Request, &mut Response);
pub type Middleware = fn(&Request, &mut Response) -> bool;

pub struct Request {
    pub method: String,
    pub path: String,
    pub params: Vec<String>,
    pub named_params: HashMap<String, String>,
    pub query: HashMap<String, String>,
    pub headers: HashMap<String, String>,
    pub body: String,
}

impl Request {
    pub fn new(method: &str, path: &str) -> Self {
        Self {
            method: method.to_uppercase(),
            path: path.to_string(),
            params: Vec::new(),
            named_params: HashMap::new(),
            query: HashMap::new(),
            headers: HashMap::new(),
            body: String::new(),
        }
    }

    pub fn param(&self, key: &str) -> Option<&str> {
        self.named_params.get(key).map(|s| s.as_str())
    }

    pub fn query_param(&self, key: &str, default: &str) -> String {
        self.query.get(key).cloned().unwrap_or_else(|| default.to_string())
    }
}

pub struct Response {
    pub status: u16,
    pub body: String,
    pub headers: HashMap<String, String>,
}

impl Response {
    pub fn new() -> Self {
        let mut headers = HashMap::new();
        headers.insert("X-Frame-Options".into(), "DENY".into());
        headers.insert("X-Content-Type-Options".into(), "nosniff".into());
        headers.insert("Referrer-Policy".into(), "strict-origin-when-cross-origin".into());
        Self { status: 200, body: String::new(), headers }
    }

    pub fn status(&mut self, code: u16) -> &mut Self { self.status = code; self }
    pub fn header(&mut self, k: &str, v: &str) -> &mut Self { self.headers.insert(k.into(), v.into()); self }
    pub fn json(&mut self, code: u16, body: &str) { self.status = code; self.header("Content-Type", "application/json"); self.body = body.into(); }
    pub fn text(&mut self, code: u16, body: &str) { self.status = code; self.header("Content-Type", "text/plain"); self.body = body.into(); }
    pub fn html(&mut self, code: u16, body: &str) { self.status = code; self.header("Content-Type", "text/html; charset=utf-8"); self.body = body.into(); }
    pub fn redirect(&mut self, location: &str, code: u16) { self.status = code; self.header("Location", location); }
}

pub struct RouteEntry {
    pub method: String,
    pub pattern: String,
    pub handler: Handler,
    pub middlewares: Vec<Middleware>,
}

pub struct Router {
    pub routes: Vec<RouteEntry>,
    pub named: HashMap<String, String>,
    pub global_middlewares: Vec<Middleware>,
}

impl Router {
    pub fn new() -> Self {
        Self { routes: Vec::new(), named: HashMap::new(), global_middlewares: Vec::new() }
    }

    pub fn use_middleware(&mut self, mw: Middleware) {
        self.global_middlewares.push(mw);
    }

    fn add(&mut self, method: &str, path: &str, handler: Handler) -> &mut Self {
        self.routes.push(RouteEntry { method: method.to_uppercase(), pattern: path.into(), handler, middlewares: Vec::new() });
        self
    }

    pub fn get(&mut self, path: &str, h: Handler) -> &mut Self { self.add("GET", path, h) }
    pub fn post(&mut self, path: &str, h: Handler) -> &mut Self { self.add("POST", path, h) }
    pub fn put(&mut self, path: &str, h: Handler) -> &mut Self { self.add("PUT", path, h) }
    pub fn patch(&mut self, path: &str, h: Handler) -> &mut Self { self.add("PATCH", path, h) }
    pub fn delete(&mut self, path: &str, h: Handler) -> &mut Self { self.add("DELETE", path, h) }

    pub fn name(&mut self, route_name: &str) -> &mut Self {
        if let Some(last) = self.routes.last() {
            self.named.insert(route_name.into(), last.pattern.clone());
        }
        self
    }

    pub fn route(&self, route_name: &str, params: &[(&str, &str)]) -> String {
        let mut p = self.named.get(route_name).cloned().unwrap_or_default();
        for (k, v) in params {
            p = p.replace(&format!("{{{}}}", k), v);
        }
        p
    }

    pub fn resolve(&self, req: &Request) -> Response {
        let mut res = Response::new();
        for entry in &self.routes {
            if entry.method != req.method { continue; }
            if let Some((params, named)) = match_path(&entry.pattern, &req.path) {
                for mw in &self.global_middlewares {
                    if !mw(req, &mut res) { return res; }
                }
                for mw in &entry.middlewares {
                    if !mw(req, &mut res) { return res; }
                }
                let mut cloned = Request::new(&req.method, &req.path);
                cloned.params = params;
                cloned.named_params = named;
                cloned.query = req.query.clone();
                cloned.headers = req.headers.clone();
                cloned.body = req.body.clone();
                (entry.handler)(&cloned, &mut res);
                return res;
            }
        }
        res.json(404, r#"{"message":"Not Found"}"#);
        res
    }
}

fn match_path(pattern: &str, path: &str) -> Option<(Vec<String>, HashMap<String, String>)> {
    if pattern == path { return Some((Vec::new(), HashMap::new())); }
    let p_segs: Vec<&str> = pattern.trim_matches('/').split('/').collect();
    let r_segs: Vec<&str> = path.trim_matches('/').split('/').collect();
    if p_segs.len() != r_segs.len() { return None; }
    let mut params = Vec::new();
    let mut named = HashMap::new();
    for (p, r) in p_segs.iter().zip(r_segs.iter()) {
        if (p.starts_with('{') && p.ends_with('}')) || p.starts_with(':') {
            let key = p.trim_start_matches('{').trim_end_matches('}').trim_start_matches(':');
            params.push((*r).to_string());
            named.insert(key.to_string(), (*r).to_string());
        } else if p != r {
            return None;
        }
    }
    Some((params, named))
}
