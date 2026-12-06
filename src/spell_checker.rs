use crate::constants::SPELL_SERVER_PORT;
use std::{
    io::{Read, Write},
    net::TcpStream,
    sync::{Arc, Mutex},
    time::Duration,
};

#[derive(Clone)]
pub struct SpellChecker {
    enabled: Arc<Mutex<bool>>,
}

impl SpellChecker {
    pub fn new() -> Self {
        Self {
            enabled: Arc::new(Mutex::new(false)),
        }
    }

    pub fn set_enabled(&self, enabled: bool) {
        if let Ok(mut e) = self.enabled.lock() {
            *e = enabled;
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.lock().map(|e| *e).unwrap_or(false)
    }

    pub fn check_word(&self, word: &str) -> Option<String> {
        if !self.is_enabled() || word.len() < 3 {
            return None;
        }
        match TcpStream::connect_timeout(
            &std::net::SocketAddr::from(([127, 0, 0, 1], SPELL_SERVER_PORT)),
            Duration::from_millis(100),
        ) {
            Ok(mut stream) => {
                stream
                    .set_read_timeout(Some(Duration::from_millis(500)))
                    .ok()?;
                stream.write_all(word.as_bytes()).ok()?;
                stream.shutdown(std::net::Shutdown::Write).ok()?;
                let mut response = String::new();
                stream.read_to_string(&mut response).ok()?;
                let corrected = response.trim().to_string();
                if corrected.is_empty() || corrected == word || corrected.len() > word.len() * 3 {
                    None
                } else {
                    Some(corrected)
                }
            }
            Err(_) => None,
        }
    }
}