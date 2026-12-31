//! 告警 Webhook 推送：飞书 / 企业微信 / 钉钉 / 自定义 JSON。
//! 仅由用户配置的地址发起请求，不内置任何第三方地址或密钥。

use serde_json::Value;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebhookKind {
    Feishu,
    Wecom,
    Dingtalk,
    Custom,
}

impl WebhookKind {
    pub fn from_key(key: &str) -> Self {
        match key.trim().to_lowercase().as_str() {
            "wecom" | "wechat" | "企业微信" => WebhookKind::Wecom,
            "dingtalk" | "ding" | "钉钉" => WebhookKind::Dingtalk,
            "custom" | "自定义" => WebhookKind::Custom,
            _ => WebhookKind::Feishu,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            WebhookKind::Feishu => "feishu",
            WebhookKind::Wecom => "wecom",
            WebhookKind::Dingtalk => "dingtalk",
            WebhookKind::Custom => "custom",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            WebhookKind::Feishu => "飞书",
            WebhookKind::Wecom => "企业微信",
            WebhookKind::Dingtalk => "钉钉",
            WebhookKind::Custom => "自定义",
        }
    }

    pub fn payload(self, title: &str, text: &str) -> Value {
        match self {
            WebhookKind::Feishu => serde_json::json!({
                "msg_type": "text",
                "content": { "text": format!("{title}\n{text}") }
            }),
            WebhookKind::Wecom | WebhookKind::Dingtalk => serde_json::json!({
                "msgtype": "text",
                "text": { "content": format!("{title}\n{text}") }
            }),
            WebhookKind::Custom => serde_json::json!({
                "title": title,
                "text": text
            }),
        }
    }
}

/// 发送 Webhook；返回服务端响应的前 160 字符用于设置页测试反馈。
pub fn send_webhook(url: &str, kind: &str, title: &str, text: &str, proxy: &str) -> Result<String, String> {
    let url = url.trim();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Webhook URL 需以 http:// 或 https:// 开头".into());
    }
    let kind = WebhookKind::from_key(kind);
    let payload = kind.payload(title, text);
    let ua = format!("Vernier/{}", env!("CARGO_PKG_VERSION"));
    let mut builder = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout(Duration::from_secs(12))
        .user_agent(&ua);
    if let Some(p) = Some(proxy.trim()).filter(|p| !p.is_empty()) {
        if let Ok(proxy) = ureq::Proxy::new(p) {
            builder = builder.proxy(proxy);
        }
    }
    let resp = builder
        .build()
        .post(url)
        .set("Content-Type", "application/json")
        .send_string(&payload.to_string())
        .map_err(|e| match e {
            ureq::Error::Status(code, resp) => {
                let body = resp.into_string().unwrap_or_default();
                format!("HTTP {code}: {}", body.chars().take(160).collect::<String>())
            }
            ureq::Error::Transport(t) => format!("网络错误: {t}"),
        })?;
    let status = resp.status();
    let body = resp.into_string().unwrap_or_default();
    if !(200..300).contains(&status) {
        return Err(format!("HTTP {status}: {}", body.chars().take(160).collect::<String>()));
    }
    if let Ok(v) = serde_json::from_str::<Value>(&body) {
        let code = v
            .get("errcode")
            .or_else(|| v.get("code"))
            .or_else(|| v.get("StatusCode"))
            .and_then(|x| x.as_i64())
            .unwrap_or(0);
        if code != 0 {
            return Err(format!("{} 返回错误码 {code}: {}", kind.label(), body.chars().take(140).collect::<String>()));
        }
    }
    if body.trim().is_empty() {
        Ok("已发送".into())
    } else {
        Ok(body.chars().take(160).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_matches_each_provider_contract() {
        let f = WebhookKind::Feishu.payload("标题", "正文");
        assert_eq!(f["msg_type"], "text");
        assert_eq!(f["content"]["text"], "标题\n正文");
        let w = WebhookKind::Wecom.payload("标题", "正文");
        assert_eq!(w["msgtype"], "text");
        assert_eq!(w["text"]["content"], "标题\n正文");
        let d = WebhookKind::Dingtalk.payload("标题", "正文");
        assert_eq!(d["text"]["content"], "标题\n正文");
        let c = WebhookKind::Custom.payload("标题", "正文");
        assert_eq!(c["title"], "标题");
        assert_eq!(c["text"], "正文");
    }

    #[test]
    fn rejects_non_http_urls_before_network() {
        assert!(send_webhook("file:///tmp/x", "feishu", "t", "x", "").is_err());
        assert!(send_webhook("", "custom", "t", "x", "").is_err());
    }
}
