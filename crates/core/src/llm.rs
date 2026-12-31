//! OpenAI 兼容 LLM 客户端：支持多服务商预设、主备模型回退、指数退避重试、对话、JSON 输出与流式输出。
//! 默认预设 DeepSeek（`deepseek-flash`）；API Key 由用户本地设置提供，不写入源码。

use crate::providers::http::HttpClient;
use serde::{Deserialize, Serialize};
use std::io::BufRead;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LlmConfig {
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    #[serde(default = "default_base")]
    pub base_url: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_model")]
    pub model: String,
    #[serde(default = "default_temp")]
    pub temperature: f64,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,
    /// 可选 HTTP 代理（如 http://127.0.0.1:7890），为空则直连。
    #[serde(default)]
    pub proxy: String,
    /// 服务商预设：deepseek / openai / qwen / openrouter / siliconflow / ollama / custom。
    #[serde(default = "default_provider")]
    pub provider: String,
    /// 可选备用模型：主模型请求失败后自动用该模型重试。
    #[serde(default)]
    pub fallback_model: String,
    /// 单模型失败重试次数（0-5，默认 2）。
    #[serde(default = "default_retries")]
    pub max_retries: u32,
    /// 单次请求超时秒数（10-300，默认 45）。
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct LlmPreset {
    pub id: &'static str,
    pub label: &'static str,
    pub base_url: &'static str,
    pub default_model: &'static str,
}

pub fn presets() -> &'static [LlmPreset] {
    &[
        LlmPreset { id: "deepseek", label: "DeepSeek", base_url: "https://api.deepseek.com", default_model: "deepseek-flash" },
        LlmPreset { id: "openai", label: "OpenAI", base_url: "https://api.openai.com/v1", default_model: "gpt-4o-mini" },
        LlmPreset { id: "qwen", label: "通义千问", base_url: "https://dashscope.aliyuncs.com/compatible-mode/v1", default_model: "qwen-plus" },
        LlmPreset { id: "openrouter", label: "OpenRouter", base_url: "https://openrouter.ai/api/v1", default_model: "deepseek/deepseek-chat" },
        LlmPreset { id: "siliconflow", label: "硅基流动", base_url: "https://api.siliconflow.cn/v1", default_model: "deepseek-ai/DeepSeek-V3" },
        LlmPreset { id: "ollama", label: "Ollama", base_url: "http://127.0.0.1:11434/v1", default_model: "qwen2.5:7b" },
    ]
}

fn default_enabled() -> bool {
    true
}
fn default_base() -> String {
    "https://api.deepseek.com".into()
}
fn default_model() -> String {
    "deepseek-flash".into()
}
fn default_temp() -> f64 {
    0.3
}
fn default_max_tokens() -> u32 {
    1600
}
fn default_provider() -> String {
    "deepseek".into()
}
fn default_retries() -> u32 {
    2
}
fn default_timeout() -> u64 {
    45
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            base_url: default_base(),
            api_key: String::new(),
            model: default_model(),
            temperature: default_temp(),
            max_tokens: default_max_tokens(),
            proxy: String::new(),
            provider: default_provider(),
            fallback_model: String::new(),
            max_retries: default_retries(),
            timeout_secs: default_timeout(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl LlmConfig {
    fn is_local_endpoint(&self) -> bool {
        let b = self.base_url.trim().to_lowercase();
        b.contains("127.0.0.1") || b.contains("localhost")
    }

    pub fn is_ready(&self) -> bool {
        self.enabled
            && !self.model.trim().is_empty()
            && (!self.api_key.trim().is_empty() || self.is_local_endpoint())
    }

    pub fn label(&self) -> String {
        if self.is_ready() {
            format!("已接入 {} · {}（{}）", self.provider, self.model, self.base_url)
        } else {
            "未配置 API Key".into()
        }
    }

    /// 应用服务商预设并覆盖 Base URL 与默认模型。
    pub fn apply_preset(&mut self, id: &str) -> bool {
        if let Some(p) = presets().iter().find(|p| p.id == id) {
            self.provider = p.id.to_string();
            self.base_url = p.base_url.to_string();
            self.model = p.default_model.to_string();
            true
        } else {
            false
        }
    }

    pub fn with_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = key.into();
        self
    }

    pub fn with_proxy(mut self, proxy: &str) -> Self {
        self.proxy = proxy.to_string();
        self
    }

    fn post_for_model(&self, body: &serde_json::Value) -> Result<String, String> {
        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));
        let client = HttpClient::new(Some(self.proxy.as_str()));
        let attempts = (self.max_retries.min(5) + 1) as usize;
        let timeout = self.timeout_secs.clamp(10, 300);
        let mut last_err = String::new();
        for attempt in 0..attempts {
            let mut req = client
                .raw_agent()
                .post(&url)
                .timeout(Duration::from_secs(timeout))
                .set("Content-Type", "application/json")
                .set("Referer", "https://github.com/yaoyue123/vernier");
            let key = self.api_key.trim();
            if !key.is_empty() {
                req = req.set("Authorization", &format!("Bearer {key}"));
            }
            match req.send_string(&body.to_string()) {
                Ok(resp) => {
                    let text = resp.into_string().map_err(|e| format!("LLM 响应读取失败: {e}"))?;
                    return parse_completion(&text);
                }
                Err(e) => {
                    let retryable = match &e {
                        ureq::Error::Status(code, _) => *code == 429 || *code >= 500,
                        ureq::Error::Transport(_) => true,
                    };
                    last_err = match e {
                        ureq::Error::Status(code, resp) => {
                            let body = resp.into_string().unwrap_or_default();
                            format!("HTTP {code}: {}", body.chars().take(200).collect::<String>())
                        }
                        ureq::Error::Transport(t) => format!("网络错误: {t}"),
                    };
                    if !retryable {
                        break;
                    }
                    if attempt + 1 < attempts {
                        let ms = 300u64.saturating_mul(1u64 << attempt.min(4));
                        std::thread::sleep(Duration::from_millis(ms));
                    }
                }
            }
        }
        Err(last_err)
    }

    fn post(&self, body: &serde_json::Value) -> Result<String, String> {
        if !self.is_ready() {
            return Err("LLM 未配置：请在设置中填写 API Key 与模型".into());
        }
        let primary = self.model.trim().to_string();
        let fallback = self.fallback_model.trim().to_string();
        let mut models = vec![primary.clone()];
        if !fallback.is_empty() && fallback != primary {
            models.push(fallback);
        }
        let mut last_err = String::new();
        for model in models {
            let mut payload = body.clone();
            payload["model"] = serde_json::json!(model);
            match self.post_for_model(&payload) {
                Ok(text) => return Ok(text),
                Err(e) => last_err = format!("{model}: {e}"),
            }
        }
        Err(format!("LLM 请求失败: {last_err}"))
    }

    /// 多轮对话（OpenAI `/chat/completions`）。
    pub fn chat(&self, messages: &[ChatMessage]) -> Result<String, String> {
        let body = serde_json::json!({
            "model": self.model,
            "temperature": self.temperature,
            "max_tokens": self.max_tokens,
            "messages": messages.iter().map(|m| serde_json::json!({"role": m.role, "content": m.content})).collect::<Vec<_>>(),
        });
        self.post(&body)
    }

    /// 流式多轮对话：解析 OpenAI 兼容 SSE `data: {...}`，逐段回调 `on_delta`；`cancel` 置位可中止。
    /// 若服务端未返回 SSE 而是普通 JSON，则回退为整段输出。
    pub fn chat_stream(
        &self,
        messages: &[ChatMessage],
        on_delta: &mut dyn FnMut(&str),
        cancel: &AtomicBool,
    ) -> Result<String, String> {
        if !self.is_ready() {
            return Err("LLM 未配置：请在设置中填写 API Key 与模型".into());
        }
        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));
        let client = HttpClient::new(Some(self.proxy.as_str()));
        let timeout = (self.timeout_secs.clamp(10, 300) * 2).max(60);
        let body = serde_json::json!({
            "model": self.model,
            "temperature": self.temperature,
            "max_tokens": self.max_tokens.max(4096),
            "stream": true,
            "messages": messages.iter().map(|m| serde_json::json!({"role": m.role, "content": m.content})).collect::<Vec<_>>(),
        });
        let mut req = client
            .raw_agent()
            .post(&url)
            .timeout(Duration::from_secs(timeout))
            .set("Content-Type", "application/json")
            .set("Accept", "text/event-stream")
            .set("Referer", "https://github.com/yaoyue123/vernier");
        let key = self.api_key.trim();
        if !key.is_empty() {
            req = req.set("Authorization", &format!("Bearer {key}"));
        }
        let resp = req.send_string(&body.to_string()).map_err(|e| match e {
            ureq::Error::Status(code, resp) => {
                let body = resp.into_string().unwrap_or_default();
                format!("HTTP {code}: {}", body.chars().take(200).collect::<String>())
            }
            ureq::Error::Transport(t) => format!("网络错误: {t}"),
        })?;
        let reader = resp.into_reader();
        let mut br = std::io::BufReader::new(reader);
        let mut full = String::new();
        let mut fallback = String::new();
        let mut saw_sse = false;
        let mut line = String::new();
        loop {
            line.clear();
            let n = br.read_line(&mut line).map_err(|e| format!("LLM 流读取失败: {e}"))?;
            if n == 0 {
                break;
            }
            let trimmed = line.trim();
            if let Some(data) = trimmed.strip_prefix("data:") {
                saw_sse = true;
                let data = data.trim();
                if data == "[DONE]" {
                    break;
                }
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(data) {
                    if let Some(err) = v.get("error").and_then(|e| e.get("message")).and_then(|m| m.as_str()) {
                        return Err(format!("LLM API 错误: {err}"));
                    }
                    if let Some(delta) = v.pointer("/choices/0/delta/content").and_then(|v| v.as_str()) {
                        if !delta.is_empty() {
                            full.push_str(delta);
                            on_delta(delta);
                        }
                    }
                }
                if cancel.load(Ordering::Relaxed) {
                    return Ok(full);
                }
            } else if !trimmed.is_empty() && !trimmed.starts_with(':') && !trimmed.starts_with("event:") && !saw_sse {
                fallback.push_str(&line);
            }
        }
        if !saw_sse {
            if fallback.trim().is_empty() {
                return Err("LLM 响应为空".into());
            }
            let text = parse_completion(&fallback)?;
            on_delta(&text);
            return Ok(text);
        }
        if full.trim().is_empty() {
            return Err("LLM 响应缺少内容".into());
        }
        Ok(full)
    }

    /// 单轮 system+user 补全。
    pub fn complete(&self, system: &str, user: &str) -> Result<String, String> {
        let messages = vec![
            ChatMessage { role: "system".into(), content: system.into() },
            ChatMessage { role: "user".into(), content: user.into() },
        ];
        self.chat(&messages)
    }

    /// 要求模型输出 JSON 并解析为强类型。
    pub fn complete_json<T: serde::de::DeserializeOwned>(&self, system: &str, user: &str) -> Result<T, String> {
        let messages = vec![
            ChatMessage { role: "system".into(), content: system.into() },
            ChatMessage { role: "user".into(), content: user.into() },
        ];
        let body = serde_json::json!({
            "model": self.model,
            "temperature": 0.1,
            "max_tokens": self.max_tokens,
            "response_format": {"type": "json_object"},
            "messages": messages.iter().map(|m| serde_json::json!({"role": m.role, "content": m.content})).collect::<Vec<_>>(),
        });
        let text = self.post(&body)?;
        let json_text = extract_json(&text).ok_or_else(|| format!("LLM 未返回有效 JSON: {}", text.chars().take(200).collect::<String>()))?;
        serde_json::from_str(&json_text).map_err(|e| format!("LLM JSON 字段不匹配: {e}；内容: {}", json_text.chars().take(200).collect::<String>()))
    }

    /// 测试连接：返回模型回复与耗时。
    pub fn test_connection(&self) -> Result<String, String> {
        let start = std::time::Instant::now();
        let reply = self.complete("你是一个连接测试助手，只回复 OK。", "请回复 OK")?;
        Ok(format!("{} · {}ms · {}", self.model, start.elapsed().as_millis(), reply.trim().chars().take(40).collect::<String>()))
    }
}

fn parse_completion(text: &str) -> Result<String, String> {
    let json: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("LLM 响应解析失败: {e}"))?;
    if let Some(err) = json.get("error") {
        let msg = err.get("message").and_then(|v| v.as_str()).unwrap_or("未知错误");
        return Err(format!("LLM API 错误: {msg}"));
    }
    let content = json.pointer("/choices/0/message/content").and_then(|v| v.as_str()).unwrap_or("");
    let reasoning = json.pointer("/choices/0/message/reasoning_content").and_then(|v| v.as_str()).unwrap_or("");
    let out = if !content.trim().is_empty() { content.trim() } else { reasoning.trim() };
    if out.is_empty() {
        Err(format!("LLM 响应缺少内容: {}", text.chars().take(160).collect::<String>()))
    } else {
        Ok(out.to_string())
    }
}

/// 从可能带 ```json 围栏或说明文字的回复中提取 JSON 对象/数组。
pub fn extract_json(text: &str) -> Option<String> {
    let t = text.trim();
    if let Some(start) = t.find("```") {
        let after = &t[start + 3..];
        let after = after.strip_prefix("json").or_else(|| after.strip_prefix("JSON")).unwrap_or(after);
        if let Some(end) = after.find("```") {
            let inner = after[..end].trim();
            if inner.starts_with('{') || inner.starts_with('[') {
                return Some(inner.to_string());
            }
        }
    }
    if t.starts_with('{') || t.starts_with('[') {
        return Some(t.to_string());
    }
    let start = t.find(|c| c == '{' || c == '[')?;
    let open = t.as_bytes()[start];
    let close = if open == b'{' { b'}' } else { b']' };
    let end = t.rfind(close as char)?;
    if end > start {
        Some(t[start..=end].to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_extraction_handles_fences_and_prose() {
        assert_eq!(extract_json("```json\n{\"a\":1}\n```").unwrap(), "{\"a\":1}");
        assert_eq!(extract_json("结果如下：{\"a\":1,\"b\":[2]} 以上").unwrap(), "{\"a\":1,\"b\":[2]}");
        assert!(extract_json("没有 JSON").is_none());
    }

    #[test]
    fn defaults_point_to_deepseek_v4_flash() {
        let c = LlmConfig::default();
        assert_eq!(c.model, "deepseek-flash");
        assert_eq!(c.base_url, "https://api.deepseek.com");
        assert_eq!(c.provider, "deepseek");
        assert!(!c.is_ready(), "未填写 Key 时不可用");
        assert!(c.clone().with_key("x").is_ready());
    }

    #[test]
    fn presets_apply_and_local_endpoint_needs_no_key() {
        let mut c = LlmConfig::default();
        assert!(c.apply_preset("ollama"));
        assert_eq!(c.base_url, "http://127.0.0.1:11434/v1");
        assert!(c.is_ready(), "本地 Ollama 无需 Key");
        assert!(c.apply_preset("qwen"));
        assert_eq!(c.model, "qwen-plus");
        assert!(!c.apply_preset("nope"));
    }

    #[test]
    fn parses_reasoning_content_when_content_empty() {
        let raw = r#"{"choices":[{"message":{"content":"","reasoning_content":"OK"}}]}"#;
        assert_eq!(parse_completion(raw).unwrap(), "OK");
    }
}
