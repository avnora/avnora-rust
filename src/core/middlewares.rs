pub fn auth_middleware(req: &crate::core::router::Request, res: &mut crate::core::router::Response) -> bool {
    if req.headers.get("authorization").map(|v| !v.is_empty()).unwrap_or(false) {
        return true;
    }
    res.status = 401;
    res.body = r#"{"message":"Unauthenticated."}"#.into();
    false
}

pub fn cors_middleware(req: &crate::core::router::Request, res: &mut crate::core::router::Response) -> bool {
    res.header("Access-Control-Allow-Origin", "*");
    res.header("Access-Control-Allow-Methods", "GET, POST, PUT, PATCH, DELETE, OPTIONS");
    if req.method == "OPTIONS" { res.status = 204; return false; }
    true
}

pub fn csrf_middleware(req: &crate::core::router::Request, res: &mut crate::core::router::Response) -> bool {
    if ["GET", "HEAD", "OPTIONS"].contains(&req.method.as_str()) { return true; }
    if req.headers.get("x-csrf-token").map(|v| !v.is_empty()).unwrap_or(false) { return true; }
    res.status = 419;
    res.body = r#"{"message":"CSRF token mismatch."}"#.into();
    false
}

pub fn rate_limit_middleware(_req: &crate::core::router::Request, res: &mut crate::core::router::Response) -> bool {
    res.header("X-RateLimit-Limit", "60");
    true
}

pub fn role_middleware(_req: &crate::core::router::Request, res: &mut crate::core::router::Response) -> bool {
    res.status = 403;
    res.body = r#"{"message":"Forbidden."}"#.into();
    false
}

pub fn idempotency_middleware(_req: &crate::core::router::Request, _res: &mut crate::core::router::Response) -> bool { true }
