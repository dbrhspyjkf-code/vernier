//! 统一 HTTP 客户端：UA、超时、可选代理、GBK 解码、JSON 解析。
//! 所有真实数据源共用同一个 ureq Agent，避免重复建连与超时配置分散。

use encoding_rs::GBK;
use serde_json::Value;
use std::io::Read;
use std::time::Duration;

const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

#[derive(Clone)]
pub struct HttpClient {
    agent: ureq::Agent,
}

impl Default for HttpClient {
    fn default() -> Self {
        Self::new(None)
    }
}

impl HttpClient {
    pub fn new(proxy: Option<&str>) -> Self {
        let mut builder = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(5))
            .timeout(Duration::from_secs(10))
            .user_agent(UA);
        if let Some(p) = proxy.map(str::trim).filter(|p| !p.is_empty()) {
            if let Ok(proxy) = ureq::Proxy::new(p) {
                builder = builder.proxy(proxy);
            }
        }
        Self { agent: builder.build() }
    }

    fn call(&self, req: ureq::Request, referer: Option<&str>) -> Result<ureq::Response, String> {
        let mut last_err = String::new();
        for attempt in 0..3 {
            let r = match referer {
                Some(r) if !r.is_empty() => req.clone().set("Referer", r),
                _ => req.clone(),
            };
            match r
                .set("Accept", "application/json,text/plain,*/*")
                .set("Accept-Language", "zh-CN,zh;q=0.9")
                .call()
            {
                Ok(resp) => return Ok(resp),
                Err(ureq::Error::Status(code, _)) => {
                    last_err = format!("HTTP {code}");
                    if code < 500 {
                        return Err(last_err);
                    }
                }
                Err(ureq::Error::Transport(t)) => {
                    last_err = format!("网络错误: {t}");
                }
            }
            if attempt < 2 {
                std::thread::sleep(Duration::from_millis(120 + attempt as u64 * 180));
            }
        }
        Err(last_err)
    }

    fn read_body(resp: ureq::Response) -> Result<Vec<u8>, String> {
        let mut buf = Vec::new();
        resp.into_reader()
            .take(16 * 1024 * 1024)
            .read_to_end(&mut buf)
            .map_err(|e| format!("读取响应失败: {e}"))?;
        Ok(buf)
    }

    /// 底层 Agent（供 LLM 等需要自定义请求头的场景使用）。
    pub fn raw_agent(&self) -> &ureq::Agent {
        &self.agent
    }

    pub fn get_text(&self, url: &str, referer: Option<&str>) -> Result<String, String> {
        let resp = self.call(self.agent.get(url), referer)?;
        let buf = Self::read_body(resp)?;
        Ok(String::from_utf8_lossy(&buf).into_owned())
    }

    pub fn get_gbk(&self, url: &str, referer: Option<&str>) -> Result<String, String> {
        let resp = self.call(self.agent.get(url), referer)?;
        let buf = Self::read_body(resp)?;
        let (cow, _, _) = GBK.decode(&buf);
        Ok(cow.into_owned())
    }

    pub fn get_json(&self, url: &str, referer: Option<&str>) -> Result<Value, String> {
        let text = self.get_text(url, referer)?;
        parse_json_maybe_jsonp(&text)
    }

    pub fn post_json(&self, url: &str, referer: Option<&str>, body: &Value) -> Result<Value, String> {
        let req = self
            .agent
            .post(url)
            .set("Content-Type", "application/json");
        let req = match referer {
            Some(r) if !r.is_empty() => req.set("Referer", r),
            _ => req,
        };
        let resp = req.send_string(&body.to_string()).map_err(|e| match e {
            ureq::Error::Status(code, _) => format!("HTTP {code}"),
            ureq::Error::Transport(t) => format!("网络错误: {t}"),
        })?;
        let buf = Self::read_body(resp)?;
        parse_json_maybe_jsonp(&String::from_utf8_lossy(&buf))
    }
}

/// 兼容 JSONP（如 `cb({...});`）与纯 JSON。
pub fn parse_json_maybe_jsonp(text: &str) -> Result<Value, String> {
    let t = text.trim();
    if t.starts_with('{') || t.starts_with('[') {
        return serde_json::from_str(t).map_err(|e| format!("JSON 解析失败: {e}"));
    }
    let start = t.find('(').map(|i| i + 1).unwrap_or(0);
    let end = t.rfind(')').unwrap_or(t.len());
    if start < end {
        let inner = &t[start..end];
        serde_json::from_str(inner).map_err(|e| format!("JSONP 解析失败: {e}"))
    } else {
        serde_json::from_str(t).map_err(|e| format!("JSON 解析失败: {e}"))
    }
}

/// URL 编码（查询参数）。
pub fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*b as char),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

pub fn num(v: &Value, key: &str) -> f64 {
    match v.get(key) {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(s)) => s.trim().parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    }
}

pub fn num_at(v: &Value, idx: usize) -> f64 {
    v.get(idx)
        .and_then(|x| match x {
            Value::Number(n) => n.as_f64(),
            Value::String(s) => s.trim().parse::<f64>().ok(),
            _ => None,
        })
        .unwrap_or(0.0)
}

pub fn text(v: &Value, key: &str) -> String {
    match v.get(key) {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(|x| x.as_str().or_else(|| x.get("name").and_then(|v| v.as_str())))
            .collect::<Vec<_>>()
            .join(","),
        _ => String::new(),
    }
}

pub fn opt_f64(v: &Value, key: &str) -> Option<f64> {
    match v.get(key) {
        Some(Value::Number(n)) => n.as_f64(),
        Some(Value::String(s)) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jsonp_and_encoding() {
        let v = parse_json_maybe_jsonp("cb({\"a\":1});").unwrap();
        assert_eq!(v["a"], 1);
        assert_eq!(url_encode("贵州茅台"), "%E8%B4%B5%E5%B7%9E%E8%8C%85%E5%8F%B0");
        let v = serde_json::json!({"x":"12.5","y":"-","z":3});
        assert_eq!(num(&v, "x"), 12.5);
        assert_eq!(num(&v, "y"), 0.0);
        assert_eq!(text(&v, "z"), "3");
    }
}
