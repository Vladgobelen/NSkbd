use crate::constants::KBD_SOCKET_PATH;
use crate::xkeyboard::XKeyboard;
use log::error;
use std::{
    io::{Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

pub struct KbdSocketServer {
    clients: Arc<Mutex<Vec<UnixStream>>>,
}

impl KbdSocketServer {
    pub fn new() -> Self {
        Self {
            clients: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn broadcast_layout(&self, layout: u8) {
        let name = if layout == 0 { "EN" } else { "RU" };
        let msg = format!(r#"{{"type":"kbd","layout":"{}"}}"#, name);
        let len = msg.len() as u32;
        let mut frame = len.to_be_bytes().to_vec();
        frame.extend_from_slice(msg.as_bytes());
        if let Ok(mut clients) = self.clients.lock() {
            clients.retain_mut(|c| c.write_all(&frame).is_ok());
        }
    }

    pub fn start(&self, xkb: XKeyboard) {
        if std::path::Path::new(KBD_SOCKET_PATH).exists() {
            let _ = std::fs::remove_file(KBD_SOCKET_PATH);
        }
        let listener = match UnixListener::bind(KBD_SOCKET_PATH) {
            Ok(l) => l,
            Err(e) => {
                error!("Failed to bind nskbd socket: {}", e);
                return;
            }
        };
        let _ = listener.set_nonblocking(true);
        let clients = Arc::clone(&self.clients);
        thread::spawn(move || loop {
            if let Ok((stream, _)) = listener.accept() {
                let _ = stream.set_nonblocking(true);
                let layout = xkb.current_layout().unwrap_or(0);
                let name = if layout == 0 { "EN" } else { "RU" };
                let msg = format!(r#"{{"type":"kbd","layout":"{}"}}"#, name);
                let len = msg.len() as u32;
                let mut frame = len.to_be_bytes().to_vec();
                frame.extend_from_slice(msg.as_bytes());
                if let Ok(mut c) = stream.try_clone() {
                    let _ = c.write_all(&frame);
                    if let Ok(mut cl) = clients.lock() {
                        cl.push(c);
                    }
                }
            }
            if let Ok(mut cl) = clients.lock() {
                let mut dead_indices = Vec::new();
                for (i, c) in cl.iter_mut().enumerate() {
                    let mut buf = [0u8; 1024];
                    match c.read(&mut buf) {
                        Ok(0) => dead_indices.push(i),
                        Ok(n) => {
                            if n >= 4 {
                                let data = String::from_utf8_lossy(&buf[..n]);
                                if data.contains(r#""switch""#) {
                                    if data.contains(r#""RU""#) {
                                        let _ = xkb.set_layout(1);
                                    } else if data.contains(r#""EN""#) {
                                        let _ = xkb.set_layout(0);
                                    }
                                }
                            }
                        }
                        Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                        Err(_) => dead_indices.push(i),
                    }
                }
                for i in dead_indices.into_iter().rev() {
                    cl.remove(i);
                }
            }
            thread::sleep(Duration::from_millis(50));
        });
    }
}