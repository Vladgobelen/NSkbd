use anyhow::{anyhow, Result};
use std::{sync::Arc, thread, time::Duration};
use x11rb::{
    connection::Connection,
    protocol::xkb::{ConnectionExt as XkbConnectionExt, Group, ID},
    protocol::xproto::ModMask,
    rust_connection::RustConnection,
};

#[derive(Clone)]
pub struct XKeyboard {
    conn: Arc<RustConnection>,
    device_id: u16,
}

impl XKeyboard {
    pub fn new(conn: Arc<RustConnection>) -> Result<Self> {
        conn.xkb_use_extension(1, 0)?.reply()?;
        Ok(Self {
            conn,
            device_id: ID::USE_CORE_KBD.into(),
        })
    }

    pub fn current_layout(&self) -> Result<u8> {
        let state = self.conn.xkb_get_state(self.device_id)?.reply()?;
        Ok(state.group.into())
    }

    pub fn set_layout(&self, group_num: u8) -> Result<()> {
        for _ in 1..=3 {
            self.conn.xkb_latch_lock_state(
                self.device_id,
                ModMask::from(0u8),
                ModMask::from(0u8),
                true,
                Group::from(group_num),
                ModMask::from(0u8),
                false,
                0,
            )?;
            self.conn.flush()?;
            thread::sleep(Duration::from_millis(50));
            if self.current_layout()? == group_num {
                return Ok(());
            }
        }
        Err(anyhow!("Layout switch failed"))
    }
}