use crate::config::AppConfig;
use crate::constants::{MAX_CHARS, SPELL_SERVER_PORT, SPELL_SERVER_SCRIPT};
use crate::kbd_socket::KbdSocketServer;
use crate::keymap::{char_from_key, char_to_keycode, is_boundary, is_typing_key, str_to_key};
use crate::layout_notification::LayoutNotification;
use crate::modifier::ModifierState;
use crate::spell_checker::SpellChecker;
use crate::uinput::create_virtual_keyboard;
use crate::xkeyboard::XKeyboard;

use anyhow::{anyhow, Context, Result};
use evdev::{EventType, InputEvent, Key};
use log::{error, info};
use rdev::{listen, Event as KbdEvent, EventType as RdevEventType, Key as RdevKey};
use simplelog::{Config as LogConfig, LevelFilter, WriteLogger};
use std::{
    collections::{HashMap, HashSet},
    env,
    fs::{self, File},
    net::TcpStream,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant, SystemTime},
};
use x11rb::{
    connection::Connection,
    protocol::{
        xproto::{AtomEnum, ChangeWindowAttributesAux, ConnectionExt, EventMask},
        Event as X11Event,
    },
    rust_connection::RustConnection,
};

pub struct KeyboardLayoutSwitcher {
    config_path: PathBuf,
    config: Arc<Mutex<AppConfig>>,
    last_window_id: Option<u32>,
    conn: Arc<RustConnection>,
    screen_num: usize,
    xkb: XKeyboard,
    shift_count: Arc<Mutex<u32>>,
    last_shift_time: Arc<Mutex<Instant>>,
    char_buffer: Arc<Mutex<String>>,
    buffer_window_id: Arc<Mutex<Option<u32>>>,
    uinput: Arc<Mutex<evdev::uinput::VirtualDevice>>,
    spell_checker: SpellChecker,
    replacing_text: Arc<Mutex<bool>>,
    server_process: Arc<Mutex<Option<Child>>>,
    replacing_start_time: Arc<Mutex<Option<Instant>>>,
    notification: Arc<Mutex<LayoutNotification>>,
    socket_server: Arc<KbdSocketServer>,
}

impl Clone for KeyboardLayoutSwitcher {
    fn clone(&self) -> Self {
        Self {
            config_path: self.config_path.clone(),
            config: Arc::clone(&self.config),
            last_window_id: self.last_window_id,
            conn: Arc::clone(&self.conn),
            screen_num: self.screen_num,
            xkb: self.xkb.clone(),
            shift_count: Arc::clone(&self.shift_count),
            last_shift_time: Arc::clone(&self.last_shift_time),
            char_buffer: Arc::clone(&self.char_buffer),
            buffer_window_id: Arc::clone(&self.buffer_window_id),
            uinput: Arc::clone(&self.uinput),
            spell_checker: self.spell_checker.clone(),
            replacing_text: Arc::clone(&self.replacing_text),
            server_process: Arc::clone(&self.server_process),
            replacing_start_time: Arc::clone(&self.replacing_start_time),
            notification: Arc::clone(&self.notification),
            socket_server: Arc::clone(&self.socket_server),
        }
    }
}

impl KeyboardLayoutSwitcher {
    pub fn new(config_file: &str, log_file: &str) -> Result<Self> {
        let config_path = PathBuf::from(config_file);
        let log_path = PathBuf::from(log_file);

        if log_path.exists() {
            let _ = fs::remove_file(&log_path);
        }
        if let Some(parent) = log_path.parent() {
            let _ = fs::create_dir_all(parent);
        }

        let log_file_handle = File::create(&log_path)
            .context(format!("Failed to create log file: {}", log_path.display()))?;

        WriteLogger::init(LevelFilter::Info, LogConfig::default(), log_file_handle)
            .context("Failed to initialize logger")?;

        info!("=== NSkbd starting ===");
        info!("Config: {}", config_path.display());
        info!("Log: {}", log_path.display());

        let config = AppConfig::load_from_file(&config_path)?;
        info!(
            "Loaded: {} mappings, spell={}",
            config.window_layout_map.len(),
            config.enable_spell_check
        );
        for (cls, layout) in &config.window_layout_map {
            info!("  '{}' -> {}", cls, layout);
        }

        let (conn, screen_num) =
            x11rb::connect(None).context("Failed to connect to X11 server")?;
        let conn = Arc::new(conn);
        info!("X11 connected, screen={}", screen_num);

        let xkb = XKeyboard::new(Arc::clone(&conn))?;
        let uinput = create_virtual_keyboard()?;
        let spell_checker = SpellChecker::new();
        let server_process = Arc::new(Mutex::new(None));
        let notification = Arc::new(Mutex::new(LayoutNotification::new(
            Arc::clone(&conn),
            screen_num,
        )));
        let socket_server = Arc::new(KbdSocketServer::new());

        let switcher = Self {
            config_path,
            config: Arc::new(Mutex::new(config)),
            last_window_id: None,
            conn,
            screen_num,
            xkb: xkb.clone(),
            shift_count: Arc::new(Mutex::new(0)),
            last_shift_time: Arc::new(Mutex::new(Instant::now())),
            char_buffer: Arc::new(Mutex::new(String::with_capacity(MAX_CHARS + 100))),
            buffer_window_id: Arc::new(Mutex::new(None)),
            uinput: Arc::new(Mutex::new(uinput)),
            spell_checker,
            replacing_text: Arc::new(Mutex::new(false)),
            server_process,
            replacing_start_time: Arc::new(Mutex::new(None)),
            notification,
            socket_server: Arc::clone(&socket_server),
        };

        let enable_spell = switcher
            .config
            .lock()
            .map_err(|e| anyhow!("Config lock: {}", e))?
            .enable_spell_check;
        if enable_spell {
            switcher.spell_checker.set_enabled(true);
            switcher.start_spell_server().ok();
        }

        socket_server.start(xkb);
        info!("=== NSkbd ready ===");
        Ok(switcher)
    }

    pub fn show_notification(&self, layout_name: &str) {
        if let Ok(notification) = self.notification.lock() {
            notification.show(layout_name);
        }
    }

    pub fn switch_layout_with_notification(&self, layout: u8) -> Result<()> {
        info!("switch_layout_with_notification({})", layout);
        self.xkb.set_layout(layout)?;
        let name = if layout == 0 { "EN" } else { "RU" };
        self.show_notification(name);
        self.socket_server.broadcast_layout(layout);
        Ok(())
    }

    fn check_hotkey(
        pressed_keys: &HashSet<RdevKey>,
        modifiers: &ModifierState,
        hotkey_str: &str,
    ) -> bool {
        let parts: Vec<&str> = hotkey_str.split_whitespace().collect();
        let mut required_mods = HashSet::new();
        let mut required_key = None;
        for part in parts {
            match part.to_lowercase().as_str() {
                "shift" => {
                    required_mods.insert("shift");
                }
                "ctrl" => {
                    required_mods.insert("ctrl");
                }
                "alt" => {
                    required_mods.insert("alt");
                }
                "meta" | "super" | "win" => {
                    required_mods.insert("meta");
                }
                key_str => {
                    required_key = str_to_key(key_str);
                }
            };
        }
        modifiers.matches(&required_mods)
            && required_key.map_or(false, |k| pressed_keys.contains(&k))
    }

    fn get_window_class(&self, window_id: u32) -> Option<String> {
        let wm_class_atom = self
            .conn
            .intern_atom(false, b"WM_CLASS")
            .ok()?
            .reply()
            .ok()?
            .atom;
        let reply = self
            .conn
            .get_property::<u32, u32>(
                false,
                window_id,
                wm_class_atom,
                AtomEnum::STRING.into(),
                0,
                1024,
            )
            .ok()?
            .reply()
            .ok()?;
        if reply.format != 8 || reply.value.is_empty() {
            return None;
        }
        let value = String::from_utf8_lossy(&reply.value);
        let parts: Vec<&str> = value.split('\0').collect();
        if parts.len() < 2 {
            return None;
        }
        let class = if !parts[1].is_empty() { parts[1] } else { parts[0] };
        if class.is_empty() {
            return None;
        }
        Some(class.to_lowercase())
    }

    pub fn get_current_layout(&self) -> Option<u8> {
        self.xkb.current_layout().ok()
    }

    pub fn add_current_window(&self) -> Result<()> {
        let window_id = self.get_active_window().context("Failed to get window ID")?;
        if window_id == 0 {
            return Err(anyhow!("Active window id is 0"));
        }
        let window_class = self
            .get_window_class(window_id)
            .context("Failed to detect window class")?;
        let layout = self
            .get_current_layout()
            .context("Failed to detect current layout")?;
        let mut config = self.config.lock().map_err(|e| anyhow!("Config lock: {}", e))?;
        config.window_layout_map.insert(window_class.clone(), layout);
        info!("add_window: '{}' -> {}", window_class, layout);
        config.save_to_file(&self.config_path)?;
        Ok(())
    }

    pub fn toggle_spell_check(&self) -> Result<()> {
        let enabled = self.spell_checker.is_enabled();
        let new_state = !enabled;
        self.spell_checker.set_enabled(new_state);
        let python_cmd = {
            let mut config = self.config.lock().map_err(|e| anyhow!("Config lock: {}", e))?;
            config.enable_spell_check = new_state;
            config.save_to_file(&self.config_path)?;
            config
                .python_interpreter
                .clone()
                .unwrap_or_else(crate::constants::default_python_interpreter)
        };
        if new_state {
            self.start_spell_server_internal(&python_cmd).ok();
        } else {
            self.stop_spell_server().ok();
        }
        Ok(())
    }

    pub fn start_spell_server(&self) -> Result<()> {
        let python_cmd = self
            .config
            .lock()
            .unwrap()
            .python_interpreter
            .clone()
            .unwrap_or_else(crate::constants::default_python_interpreter);
        self.start_spell_server_internal(&python_cmd)
    }

    fn start_spell_server_internal(&self, python_cmd: &str) -> Result<()> {
        let mut proc = match self.server_process.try_lock() {
            Ok(p) => p,
            Err(_) => return Ok(()),
        };
        if let Some(ref mut child) = *proc {
            match child.try_wait() {
                Ok(None) => return Ok(()),
                Ok(Some(_)) => *proc = None,
                Err(_) => *proc = None,
            }
        }
        if TcpStream::connect_timeout(
            &std::net::SocketAddr::from(([127, 0, 0, 1], SPELL_SERVER_PORT)),
            Duration::from_millis(100),
        )
        .is_ok()
        {
            Command::new("fuser").args(["-k", "9876/tcp"]).output().ok();
            for _ in 0..20 {
                thread::sleep(Duration::from_millis(500));
                if TcpStream::connect_timeout(
                    &std::net::SocketAddr::from(([127, 0, 0, 1], SPELL_SERVER_PORT)),
                    Duration::from_millis(100),
                )
                .is_err()
                {
                    break;
                }
            }
        }

        let script_path = match Self::find_spell_server_script() {
            Some(p) => p,
            None => return Ok(()),
        };
        let stderr_file = match File::create("spell_server.log") {
            Ok(f) => f,
            Err(_) => return Ok(()),
        };
        match Command::new(python_cmd)
            .arg(&script_path)
            .stdout(Stdio::null())
            .stderr(stderr_file)
            .spawn()
        {
            Ok(child) => {
                *proc = Some(child);
            }
            Err(e) => error!("Failed to spawn spell server: {}", e),
        }
        Ok(())
    }

    fn find_spell_server_script() -> Option<PathBuf> {
        if let Ok(exe) = env::current_exe() {
            if let Some(parent) = exe.parent() {
                let candidate = parent.join(SPELL_SERVER_SCRIPT);
                if candidate.exists() {
                    return Some(candidate);
                }
            }
        }
        if let Ok(cwd) = env::current_dir() {
            let candidate = cwd.join(SPELL_SERVER_SCRIPT);
            if candidate.exists() {
                return Some(candidate);
            }
        }
        None
    }

    fn stop_spell_server(&self) -> Result<()> {
        let mut proc = match self.server_process.try_lock() {
            Ok(p) => p,
            Err(_) => return Ok(()),
        };
        if let Some(ref mut child) = *proc {
            child.kill().ok();
            child.wait().ok();
            *proc = None;
        }
        Ok(())
    }

    fn switch_layout(&self, layout: u8) -> Result<()> {
        info!("switch_layout({})", layout);
        self.xkb.set_layout(layout)
    }

    fn type_text_uinput(&self, text: &str, layout: u8) -> Result<()> {
        let layout_is_ru = layout == 1;
        let mut dev = self.uinput.lock().unwrap();
        for ch in text.chars() {
            if let Some((code, shift)) = char_to_keycode(ch, layout_is_ru) {
                if shift {
                    dev.emit(&[InputEvent::new(
                        EventType::KEY,
                        Key::KEY_LEFTSHIFT.code(),
                        1,
                    )])?;
                }
                dev.emit(&[InputEvent::new(EventType::KEY, code, 1)])?;
                dev.emit(&[InputEvent::new(EventType::KEY, code, 0)])?;
                if shift {
                    dev.emit(&[InputEvent::new(
                        EventType::KEY,
                        Key::KEY_LEFTSHIFT.code(),
                        0,
                    )])?;
                }
                thread::sleep(Duration::from_millis(5));
            }
        }
        Ok(())
    }

    fn take_last_n_words(buf: &str, n: usize) -> String {
        let words: Vec<&str> = buf.split_whitespace().collect();
        if words.is_empty() || n == 0 {
            return String::new();
        }
        let start = words.len().saturating_sub(n);
        words[start..].join(" ")
    }

    fn convert_layout(&self, text: &str) -> String {
        let eng_to_rus: HashMap<char, char> = [
            ('a', 'ф'), ('b', 'и'), ('c', 'с'), ('d', 'в'), ('e', 'у'),
            ('f', 'а'), ('g', 'п'), ('h', 'р'), ('i', 'ш'), ('j', 'о'),
            ('k', 'л'), ('l', 'д'), ('m', 'ь'), ('n', 'т'), ('o', 'щ'),
            ('p', 'з'), ('q', 'й'), ('r', 'к'), ('s', 'ы'), ('t', 'е'),
            ('u', 'г'), ('v', 'м'), ('w', 'ц'), ('x', 'ч'), ('y', 'н'),
            ('z', 'я'), ('A', 'Ф'), ('B', 'И'), ('C', 'С'), ('D', 'В'),
            ('E', 'У'), ('F', 'А'), ('G', 'П'), ('H', 'Р'), ('I', 'Ш'),
            ('J', 'О'), ('K', 'Л'), ('L', 'Д'), ('M', 'Ь'), ('N', 'Т'),
            ('O', 'Щ'), ('P', 'З'), ('Q', 'Й'), ('R', 'К'), ('S', 'Ы'),
            ('T', 'Е'), ('U', 'Г'), ('V', 'М'), ('W', 'Ц'), ('X', 'Ч'),
            ('Y', 'Н'), ('Z', 'Я'), ('`', 'ё'), ('~', 'Ё'), ('[', 'х'),
            (']', 'ъ'), ('{', 'Х'), ('}', 'Ъ'), (';', 'ж'), (':', 'Ж'),
            ('\'', 'э'), ('"', 'Э'), (',', 'б'), ('<', 'Б'), ('.', 'ю'),
            ('>', 'Ю'), ('/', '.'), ('?', ','), ('\\', '\\'), ('|', '/'),
        ]
        .iter()
        .cloned()
        .collect();

        let rus_to_eng: HashMap<char, char> = [
            ('ф', 'a'), ('и', 'b'), ('с', 'c'), ('в', 'd'), ('у', 'e'),
            ('а', 'f'), ('п', 'g'), ('р', 'h'), ('ш', 'i'), ('о', 'j'),
            ('л', 'k'), ('д', 'l'), ('ь', 'm'), ('т', 'n'), ('щ', 'o'),
            ('з', 'p'), ('й', 'q'), ('к', 'r'), ('ы', 's'), ('е', 't'),
            ('г', 'u'), ('м', 'v'), ('ц', 'w'), ('ч', 'x'), ('н', 'y'),
            ('я', 'z'), ('Ф', 'A'), ('И', 'B'), ('С', 'C'), ('В', 'D'),
            ('У', 'E'), ('А', 'F'), ('П', 'G'), ('Р', 'H'), ('Ш', 'I'),
            ('О', 'J'), ('Л', 'K'), ('Д', 'L'), ('Ь', 'M'), ('Т', 'N'),
            ('Щ', 'O'), ('З', 'P'), ('Й', 'Q'), ('К', 'R'), ('Ы', 'S'),
            ('Е', 'T'), ('Г', 'U'), ('М', 'V'), ('Ц', 'W'), ('Ч', 'X'),
            ('Н', 'Y'), ('Я', 'Z'), ('ё', '`'), ('Ё', '~'), ('х', '['),
            ('ъ', ']'), ('Х', '{'), ('Ъ', '}'), ('ж', ';'), ('Ж', ':'),
            ('э', '\''), ('Э', '"'), ('б', ','), ('Б', '<'), ('ю', '.'),
            ('Ю', '>'), ('.', '/'), (',', '?'), ('\\', '\\'), ('/', '|'),
        ]
        .iter()
        .cloned()
        .collect();

        let current_layout = self.get_current_layout().unwrap_or(0);
        text.chars()
            .map(|c| {
                if current_layout == 0 {
                    *eng_to_rus.get(&c).unwrap_or(&c)
                } else {
                    *rus_to_eng.get(&c).unwrap_or(&c)
                }
            })
            .collect()
    }

    fn is_russian_word(word: &str) -> bool {
        word.chars().any(|c| matches!(c, 'А'..='я' | 'ё' | 'Ё'))
    }

    fn try_correct_last_word(&self, text: &str) -> (String, bool) {
        if self.spell_checker.is_enabled() {
            let words: Vec<&str> = text.split_whitespace().collect();
            let mut corrected_words = Vec::new();
            for word in &words {
                let layout_converted = if Self::is_russian_word(word) {
                    word.to_string()
                } else {
                    self.convert_layout(word)
                };
                if let Some(llm_corrected) = self.spell_checker.check_word(&layout_converted) {
                    corrected_words.push(llm_corrected);
                } else {
                    corrected_words.push(layout_converted);
                }
            }
            let result = corrected_words.join(" ");
            let is_ru = Self::is_russian_word(&result);
            return (result, is_ru);
        }
        let converted = self.convert_layout(text);
        let is_ru = Self::is_russian_word(&converted);
        (converted, is_ru)
    }

    fn handle_shift_count(&self, count: usize) -> Result<()> {
        info!("handle_shift_count({})", count);
        {
            let mut replacing = self.replacing_text.lock().map_err(|e| anyhow!("Lock: {}", e))?;
            if *replacing {
                if let Ok(mut start_time) = self.replacing_start_time.lock() {
                    let force_reset = match *start_time {
                        Some(t) => t.elapsed() > Duration::from_secs(5),
                        None => false,
                    };
                    if force_reset {
                        *replacing = false;
                        *start_time = None;
                    } else {
                        return Ok(());
                    }
                } else {
                    return Ok(());
                }
            }
            *replacing = true;
            if let Ok(mut start_time) = self.replacing_start_time.lock() {
                *start_time = Some(Instant::now());
            }
        }

        struct ReplacingGuard {
            flag: Arc<Mutex<bool>>,
            start_time: Arc<Mutex<Option<Instant>>>,
        }
        impl Drop for ReplacingGuard {
            fn drop(&mut self) {
                if let Ok(mut f) = self.flag.lock() { *f = false; }
                if let Ok(mut t) = self.start_time.lock() { *t = None; }
            }
        }
        let _guard = ReplacingGuard {
            flag: Arc::clone(&self.replacing_text),
            start_time: Arc::clone(&self.replacing_start_time),
        };

        *self.shift_count.lock().map_err(|e| anyhow!("Lock: {}", e))? = 0;

        let words = count.saturating_sub(1);
        let text_to_convert = {
            let buf = self.char_buffer.lock().map_err(|e| anyhow!("Lock: {}", e))?;
            if buf.is_empty() { return Ok(()); }
            let result = Self::take_last_n_words(&buf, words);
            drop(buf);
            self.char_buffer.lock().map_err(|e| anyhow!("Lock: {}", e))?.clear();
            if result.is_empty() { return Ok(()); }
            result
        };

        let actual_words = text_to_convert.split_whitespace().count();
        if actual_words == 0 { return Ok(()); }

        let original_layout = self.get_current_layout().unwrap_or(0);
        let (converted_text, converted_is_ru) = self.try_correct_last_word(&text_to_convert);

        {
            let mut dev = self.uinput.lock().map_err(|e| anyhow!("Lock: {}", e))?;
            let ctrl = Key::KEY_LEFTCTRL.code();
            let bs = Key::KEY_BACKSPACE.code();
            for _ in 0..actual_words {
                dev.emit(&[InputEvent::new(EventType::KEY, ctrl, 1)])?;
                thread::sleep(Duration::from_millis(5));
                dev.emit(&[InputEvent::new(EventType::KEY, bs, 1)])?;
                thread::sleep(Duration::from_millis(5));
                dev.emit(&[InputEvent::new(EventType::KEY, bs, 0)])?;
                thread::sleep(Duration::from_millis(5));
                dev.emit(&[InputEvent::new(EventType::KEY, ctrl, 0)])?;
                thread::sleep(Duration::from_millis(30));
            }
        }

        thread::sleep(Duration::from_millis(200));
        let target_layout = if converted_is_ru { 1 } else { 0 };
        if target_layout != original_layout {
            self.switch_layout(target_layout)?;
            thread::sleep(Duration::from_millis(100));
        }

        self.char_buffer.lock().map_err(|e| anyhow!("Lock: {}", e))?.clear();
        self.type_text_uinput(&converted_text, target_layout)?;
        thread::sleep(Duration::from_millis(150));
        self.char_buffer.lock().map_err(|e| anyhow!("Lock: {}", e))?.clear();
        Ok(())
    }

    pub fn start_keyboard_listener(&self) -> Result<()> {
        let config = Arc::clone(&self.config);
        let switcher = self.clone();
        let shift_count = Arc::clone(&self.shift_count);
        let char_buffer = Arc::clone(&self.char_buffer);
        let buffer_window_id = Arc::clone(&self.buffer_window_id);
        let replacing_text = Arc::clone(&self.replacing_text);

        thread::spawn(move || {
            let mut pressed_keys = HashSet::new();
            let mut modifiers = ModifierState::default();
            let mut last_hotkey = SystemTime::now();
            let mut last_spell_toggle = SystemTime::now();
            let mut current_layout_is_ru = false;
            let mut last_layout_poll = Instant::now();

            let callback = move |event: KbdEvent| match event.event_type {
                RdevEventType::KeyPress(key) => {
                    pressed_keys.insert(key.clone());
                    modifiers.update(&key, true);

                    if key == RdevKey::CapsLock {
                        let switcher_clone = switcher.clone();
                        let char_buf = Arc::clone(&char_buffer);
                        let buf_win = Arc::clone(&buffer_window_id);
                        thread::spawn(move || {
                            info!("CapsLock -> EN");
                            switcher_clone.switch_layout_with_notification(0).ok();
                            char_buf.lock().unwrap().clear();
                            *buf_win.lock().unwrap() = None;
                        });
                    }
                    if key == RdevKey::ShiftRight {
                        let switcher_clone = switcher.clone();
                        let char_buf = Arc::clone(&char_buffer);
                        let buf_win = Arc::clone(&buffer_window_id);
                        thread::spawn(move || {
                            info!("ShiftRight -> RU");
                            switcher_clone.switch_layout_with_notification(1).ok();
                            char_buf.lock().unwrap().clear();
                            *buf_win.lock().unwrap() = None;
                        });
                    }
                    if key == RdevKey::Space {
                        let is_replacing = *replacing_text.lock().unwrap();
                        if !is_replacing {
                            let mut buf = char_buffer.lock().unwrap();
                            buf.push(' ');
                            if buf.chars().count() > MAX_CHARS {
                                let skip = buf.chars().count() - MAX_CHARS;
                                *buf = buf.chars().skip(skip).collect();
                            }
                        }
                    }
                    if key == RdevKey::ShiftLeft {
                        let is_replacing = *replacing_text.lock().unwrap();
                        if !is_replacing {
                            let now = Instant::now();
                            let mut last = switcher.last_shift_time.lock().unwrap();
                            let mut count = shift_count.lock().unwrap();
                            let elapsed = now.duration_since(*last);
                            if *count > 0 && elapsed > Duration::from_millis(300) {
                                *count = 1;
                            } else {
                                *count += 1;
                            }
                            *last = now;
                        }
                    }
                    if key != RdevKey::ShiftLeft && key != RdevKey::ShiftRight {
                        let is_replacing = *replacing_text.lock().unwrap();
                        if !is_replacing {
                            *shift_count.lock().unwrap() = 0;
                        }
                    }
                    if is_typing_key(&key) && last_layout_poll.elapsed() > Duration::from_millis(250) {
                        if let Some(layout) = switcher.get_current_layout() {
                            current_layout_is_ru = layout == 1;
                        }
                        last_layout_poll = Instant::now();
                    }
                    if is_typing_key(&key) {
                        let is_replacing = *replacing_text.lock().unwrap();
                        if !is_replacing {
                            let current_window = switcher.get_active_window();
                            let mut buf_window = buffer_window_id.lock().unwrap();
                            if *buf_window != current_window {
                                char_buffer.lock().unwrap().clear();
                                *buf_window = current_window;
                            }
                            if let Some(c) = char_from_key(&key, modifiers.shift, current_layout_is_ru) {
                                let mut buf = char_buffer.lock().unwrap();
                                buf.push(c);
                                if buf.chars().count() > MAX_CHARS {
                                    let skip = buf.chars().count() - MAX_CHARS;
                                    *buf = buf.chars().skip(skip).collect();
                                }
                            }
                        }
                    }
                    if is_boundary(&key) {
                        let is_replacing = *replacing_text.lock().unwrap();
                        if !is_replacing {
                            char_buffer.lock().unwrap().clear();
                        }
                    }
                    if key == RdevKey::Backspace {
                        let is_replacing = *replacing_text.lock().unwrap();
                        if !is_replacing {
                            let mut buf = char_buffer.lock().unwrap();
                            buf.pop();
                        }
                    }

                    let (add_window_hotkey, spell_toggle_hotkey) = {
                        let config = match config.lock() {
                            Ok(c) => c,
                            Err(_) => return,
                        };
                        (
                            config.hotkeys.get("add_window").cloned(),
                            config.hotkeys.get("toggle_spell").cloned(),
                        )
                    };
                    if let Some(hotkey) = add_window_hotkey {
                        if Self::check_hotkey(&pressed_keys, &modifiers, &hotkey) {
                            let now = SystemTime::now();
                            if let Ok(duration) = now.duration_since(last_hotkey) {
                                if duration > Duration::from_secs(1) {
                                    last_hotkey = now;
                                    let switcher_clone = switcher.clone();
                                    thread::spawn(move || {
                                        info!("add_window hotkey triggered");
                                        if let Err(e) = switcher_clone.add_current_window() {
                                            error!("add_current_window failed: {}", e);
                                        }
                                    });
                                }
                            }
                        }
                    }
                    if let Some(hotkey) = spell_toggle_hotkey {
                        if Self::check_hotkey(&pressed_keys, &modifiers, &hotkey) {
                            let now = SystemTime::now();
                            if let Ok(duration) = now.duration_since(last_spell_toggle) {
                                if duration > Duration::from_secs(1) {
                                    last_spell_toggle = now;
                                    let switcher_clone = switcher.clone();
                                    thread::spawn(move || {
                                        switcher_clone.toggle_spell_check().ok();
                                    });
                                }
                            }
                        }
                    }
                }
                RdevEventType::KeyRelease(key) => {
                    pressed_keys.remove(&key);
                    modifiers.update(&key, false);
                    if key == RdevKey::ShiftLeft {
                        let is_replacing = *replacing_text.lock().unwrap();
                        if !is_replacing {
                            let count = *shift_count.lock().unwrap();
                            if count >= 2 {
                                let switcher_clone = switcher.clone();
                                let shift_check = Arc::clone(&shift_count);
                                let captured_count = count.min(10) as usize;
                                thread::spawn(move || {
                                    thread::sleep(Duration::from_millis(300));
                                    let final_count = *shift_check.lock().unwrap();
                                    if final_count == captured_count as u32 {
                                        *shift_check.lock().unwrap() = 0;
                                        if let Err(e) = switcher_clone.handle_shift_count(captured_count) {
                                            error!("Shift count error: {}", e);
                                        }
                                    }
                                });
                            }
                        }
                    }
                }
                _ => {}
            };
            if let Err(e) = listen(callback) {
                error!("Keyboard listener error: {:?}", e);
            }
        });
        Ok(())
    }

    fn get_active_window(&self) -> Option<u32> {
        let net_active_window = self
            .conn
            .intern_atom(false, b"_NET_ACTIVE_WINDOW")
            .ok()?
            .reply()
            .ok()?
            .atom;
        let reply = self
            .conn
            .get_property::<u32, u32>(
                false,
                self.conn.setup().roots[self.screen_num].root,
                net_active_window,
                AtomEnum::WINDOW.into(),
                0,
                1,
            )
            .ok()?
            .reply()
            .ok()?;
        if reply.format == 32 && !reply.value.is_empty() {
            Some(u32::from_ne_bytes([
                reply.value[0],
                reply.value[1],
                reply.value[2],
                reply.value[3],
            ]))
        } else {
            None
        }
    }

    fn apply_layout_to_window(&self, window_id: u32) {
        if window_id == 0 {
            return;
        }

        let window_class = match self.get_window_class(window_id) {
            Some(wc) => wc,
            None => {
                info!("apply_layout({}): no WM_CLASS", window_id);
                return;
            }
        };

        let target_layout = {
            let config = match self.config.lock() {
                Ok(c) => c,
                Err(_) => return,
            };
            match config.window_layout_map.get(&window_class) {
                Some(&l) => l,
                None => {
                    info!("apply_layout('{}'): not in map", window_class);
                    return;
                }
            }
        };

        let current = self.get_current_layout().unwrap_or(0);
        if current != target_layout {
            info!(
                "apply_layout('{}'): {} -> {}",
                window_class, current, target_layout
            );
            if let Err(e) = self.switch_layout(target_layout) {
                error!("apply_layout: switch failed: {}", e);
            }
        } else {
            info!("apply_layout('{}'): already correct", window_class);
        }
    }

    pub fn handle_window_change(&mut self, window_id: u32) {
        if window_id == 0 {
            return;
        }
        if self.last_window_id == Some(window_id) {
            return;
        }

        let prev = self.last_window_id.unwrap_or(0);
        info!("window_change: {} -> {}", prev, window_id);
        self.last_window_id = Some(window_id);

        if let Ok(mut buf) = self.char_buffer.lock() {
            buf.clear();
        }
        if let Ok(mut buf_win) = self.buffer_window_id.lock() {
            *buf_win = Some(window_id);
        }

        self.apply_layout_to_window(window_id);
    }

    pub fn run(&mut self) -> Result<()> {
        self.start_keyboard_listener()?;

        let screen = &self.conn.setup().roots[self.screen_num];
        let net_active_window = self
            .conn
            .intern_atom(false, b"_NET_ACTIVE_WINDOW")?
            .reply()?
            .atom;

        let mask = ChangeWindowAttributesAux::default().event_mask(EventMask::PROPERTY_CHANGE);
        self.conn.change_window_attributes(screen.root, &mask)?;
        self.conn.flush()?;

        info!("Listening for _NET_ACTIVE_WINDOW (atom={})", net_active_window);

        if let Some(win) = self.get_active_window() {
            info!("Initial active window: {}", win);
            self.handle_window_change(win);
        }

        loop {
            match self.conn.wait_for_event() {
                Ok(event) => {
                    if let X11Event::PropertyNotify(ev) = event {
                        if ev.atom == net_active_window {
                            if let Some(win) = self.get_active_window() {
                                self.handle_window_change(win);
                            }
                        }
                    }
                }
                Err(e) => {
                    error!("X11 event error: {}", e);
                    thread::sleep(Duration::from_millis(100));
                }
            }
        }
    }
}