use crate::capture::is_local_url;
use serde_json::{json, Value};
use std::net::TcpStream;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{connect, Message, WebSocket};

pub struct Session {
    ws: WebSocket<MaybeTlsStream<TcpStream>>,
    next_id: u64,
    block_external: bool,
    documents: Vec<(String, u64)>,
}

impl Session {
    pub fn open(ws_url: &str, block_external: bool) -> Result<Self, String> {
        let (ws, _) = connect(ws_url).map_err(|e| format!("ws: {e}"))?;
        Ok(Self { ws, next_id: 1, block_external, documents: Vec::new() })
    }

    pub fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.send(method, params)?;
        loop {
            let v = self.next()?;
            if v["id"].as_u64() == Some(id) {
                if !v["error"].is_null() { return Err(format!("{method}: {}", v["error"])); }
                return Ok(v["result"].clone());
            }
        }
    }

    pub fn navigate(&mut self, url: &str) -> Result<(), String> {
        let nav = self.call("Page.navigate", json!({"url":url}))?;
        if let Some(e) = nav["errorText"].as_str().filter(|e| !e.is_empty()) {
            return Err(format!("could not load {url}: {e}"));
        }
        while self.next()?["method"].as_str() != Some("Page.loadEventFired") {}
        let frame = nav["frameId"].as_str().unwrap_or("");
        match self.documents.iter().rev().find(|(f, _)| f == frame) {
            Some((_, status)) if *status >= 400 => Err(format!("could not load {url}: HTTP {status}")),
            _ => Ok(()),
        }
    }

    fn send(&mut self, method: &str, params: Value) -> Result<u64, String> {
        let id = self.next_id;
        self.next_id += 1;
        let msg = json!({"id":id,"method":method,"params":params}).to_string();
        self.ws.send(Message::Text(msg)).map_err(|e| format!("{method}: {e}"))?;
        Ok(id)
    }

    fn next(&mut self) -> Result<Value, String> {
        loop {
            let Message::Text(txt) = self.ws.read().map_err(|e| format!("read: {e}"))? else { continue };
            let v: Value = serde_json::from_str(&txt).map_err(|e| format!("json: {e}"))?;
            match v["method"].as_str() {
                Some("Fetch.requestPaused") => self.answer_paused(&v["params"])?,
                Some("Network.responseReceived") => self.note_document(&v["params"]),
                _ => return Ok(v),
            }
        }
    }

    fn answer_paused(&mut self, p: &Value) -> Result<(), String> {
        let rid = &p["requestId"];
        if !self.block_external || is_local_url(p["request"]["url"].as_str().unwrap_or("")) {
            self.send("Fetch.continueRequest", json!({"requestId":rid}))?;
        } else {
            self.send("Fetch.failRequest", json!({"requestId":rid,"errorReason":"BlockedByClient"}))?;
        }
        Ok(())
    }

    fn note_document(&mut self, p: &Value) {
        if p["type"].as_str() != Some("Document") { return; }
        if let (Some(f), Some(s)) = (p["frameId"].as_str(), p["response"]["status"].as_u64()) {
            self.documents.push((f.to_string(), s));
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.send("Browser.close", json!({}));
    }
}
