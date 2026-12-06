use crate::constants::NOTIFICATION_DURATION;
use log::error;
use std::{sync::Arc, thread, time::Duration};
use x11rb::{
    connection::Connection,
    protocol::xproto::*,
    rust_connection::RustConnection,
};

pub struct LayoutNotification {
    conn: Arc<RustConnection>,
    screen_num: usize,
}

impl LayoutNotification {
    pub fn new(conn: Arc<RustConnection>, screen_num: usize) -> Self {
        Self { conn, screen_num }
    }

    pub fn show(&self, layout_name: &str) {
        let screen = &self.conn.setup().roots[self.screen_num];
        let screen_w = screen.width_in_pixels as u32;
        let screen_h = screen.height_in_pixels as u32;

        let font_patterns: [&[u8]; 6] = [
            b"-misc-fixed-bold-r-normal--20-*-*-*-*-*-*-*",
            b"-misc-fixed-bold-r-normal--18-*-*-*-*-*-*-*",
            b"-misc-fixed-medium-r-normal--20-*-*-*-*-*-*",
            b"-misc-fixed-medium-r-normal--18-*-*-*-*-*-*",
            b"fixed",
            b"9x15",
        ];

        let mut font_id = None;
        for pattern in font_patterns.iter() {
            if let Ok(id) = self.conn.generate_id() {
                if self.conn.open_font(id, pattern).is_ok() {
                    font_id = Some(id);
                    break;
                }
            }
        }
        let font_id = match font_id {
            Some(id) => id,
            None => {
                error!("Failed to open any font");
                return;
            }
        };

        let win_w = 400u32;
        let win_h = 100u32;
        let win_x = (screen_w - win_w) / 2;
        let win_y = (screen_h - win_h) / 2;

        let window_id = match self.conn.generate_id() {
            Ok(id) => id,
            Err(_) => return,
        };
        let colormap = match self.conn.generate_id() {
            Ok(id) => id,
            Err(_) => {
                self.conn.close_font(font_id).ok();
                return;
            }
        };

        self.conn
            .create_colormap(ColormapAlloc::NONE, colormap, screen.root, screen.root_visual)
            .ok();
        self.conn
            .create_window(
                screen.root_depth,
                window_id,
                screen.root,
                win_x as i16,
                win_y as i16,
                win_w as u16,
                win_h as u16,
                0,
                WindowClass::INPUT_OUTPUT,
                screen.root_visual,
                &CreateWindowAux::new()
                    .background_pixel(0x222222)
                    .border_pixel(0x000000)
                    .colormap(colormap)
                    .override_redirect(1)
                    .event_mask(EventMask::EXPOSURE),
            )
            .ok();

        let gc_id = match self.conn.generate_id() {
            Ok(id) => id,
            Err(_) => {
                self.conn.destroy_window(window_id).ok();
                self.conn.close_font(font_id).ok();
                return;
            }
        };
        self.conn
            .create_gc(
                gc_id,
                window_id,
                &CreateGCAux::new()
                    .foreground(0xFFFFFF)
                    .background(0x222222)
                    .font(font_id),
            )
            .ok();
        self.conn
            .clear_area(false, window_id, 0, 0, win_w as u16, win_h as u16)
            .ok();
        self.conn.map_window(window_id).ok();
        self.conn.flush().ok();
        thread::sleep(Duration::from_millis(50));

        let text = layout_name.to_string();
        let text_bytes = text.as_bytes();
        let char_width = 10i16;
        let total_width = (text_bytes.len() as i16) * char_width;
        let text_x = ((win_w as i16) - total_width) / 2;
        let text_y = (win_h as i16) / 2;

        self.conn
            .image_text8(window_id, gc_id, text_x, text_y, text_bytes)
            .ok();
        self.conn.flush().ok();

        let conn = Arc::clone(&self.conn);
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(NOTIFICATION_DURATION));
            conn.destroy_window(window_id).ok();
            conn.close_font(font_id).ok();
            conn.flush().ok();
        });
    }
}