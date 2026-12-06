pub const MAX_CHARS: usize = 500;
pub const SPELL_SERVER_HOST: &str = "127.0.0.1";
pub const SPELL_SERVER_PORT: u16 = 9876;
pub const SPELL_SERVER_SCRIPT: &str = "spell_server.py";
pub const NOTIFICATION_DURATION: u64 = 1500;
pub const KBD_SOCKET_PATH: &str = "/tmp/nskbd.sock";

pub fn default_python_interpreter() -> String {
    "python3".to_string()
}