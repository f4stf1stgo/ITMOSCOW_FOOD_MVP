use gloo_net::http::Request;
use serde_json::Value;

fn token() -> String {
    web_sys::window().unwrap()
        .local_storage().unwrap().unwrap()
        .get_item("jwt").unwrap().unwrap_or_default()
}

fn auth(req: gloo_net::http::RequestBuilder) -> gloo_net::http::RequestBuilder {
    req.header("Authorization", &format!("Bearer {}", token()))
}

pub async fn get_menu(date: &str) -> Result<Value, String> {
    auth(Request::get(&format!("/api/admin/menu?date={date}")))
        .send().await.map_err(|e| e.to_string())?
        .json().await.map_err(|e| e.to_string())
}

pub async fn publish_menu(body: &Value) -> Result<(), String> {
    let r = auth(Request::post("/api/admin/menu/publish"))
        .json(body).map_err(|e| e.to_string())?
        .send().await.map_err(|e| e.to_string())?;
    if r.ok() { Ok(()) } else { Err(format!("HTTP {}", r.status())) }
}

pub async fn set_rules(body: &Value) -> Result<(), String> {
    let r = auth(Request::post("/api/admin/distribution-rules"))
        .json(body).map_err(|e| e.to_string())?
        .send().await.map_err(|e| e.to_string())?;
    if r.ok() { Ok(()) } else { Err(format!("HTTP {}", r.status())) }
}

pub async fn run_distribution(body: &Value) -> Result<Value, String> {
    auth(Request::post("/api/admin/distribution/run"))
        .json(body).map_err(|e| e.to_string())?
        .send().await.map_err(|e| e.to_string())?
        .json().await.map_err(|e| e.to_string())
}

pub async fn stats(from: &str, to: &str) -> Result<Value, String> {
    auth(Request::get(&format!("/api/admin/stats?from={from}&to={to}")))
        .send().await.map_err(|e| e.to_string())?
        .json().await.map_err(|e| e.to_string())
}

pub async fn containers(date: &str) -> Result<Value, String> {
    auth(Request::get(&format!("/api/admin/containers?date={date}")))
        .send().await.map_err(|e| e.to_string())?
        .json().await.map_err(|e| e.to_string())
}

pub async fn container_logs(id: &str) -> Result<Value, String> {
    auth(Request::get(&format!("/api/admin/containers/{id}/logs")))
        .send().await.map_err(|e| e.to_string())?
        .json().await.map_err(|e| e.to_string())
}

pub async fn get_rules() -> Result<Value, String> {
    auth(Request::get("/api/admin/distribution-rules"))
        .send().await.map_err(|e| e.to_string())?
        .json().await.map_err(|e| e.to_string())
}
