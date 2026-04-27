use ratatui::{layout::Rect, style::Style, widgets::Widget};

pub struct Shortcut {
    pub key: &'static str,
    pub label: &'static str
}

impl Widget for Shortcut {
    fn render(self, area: Rect, buf: &mut ratatui::prelude::Buffer)
        where
            Self: Sized {
        let key_string = " ".to_string() + &self.key + &" ";

        buf.set_string(area.x, area.y, key_string, Style::default().on_white().bold());
        buf.set_string(area.x + self.key.len() as u16 + 3, area.y, self.label, Style::default().bold());
    }
}
