use crossterm::event;
use ratatui::{layout::{Constraint, Layout, Rect}, style::{Style, Stylize}, text::ToSpan, widgets::Widget};

pub(crate) mod widgets;

fn main() -> std::io::Result<()> {
    ratatui::run(|mut terminal| {
        loop {
            terminal.draw(|frame| {
                use Constraint::{Fill, Length, Min, Percentage};

                let vertical = Layout::vertical([Length(1), Min(0), Length(1)]);
                let [title_area, main_area, status_area] = vertical.areas(frame.area());
                
                frame.render_widget(
                    " Repertoire".bold().into_left_aligned_line().on_light_blue(),
                    title_area
                );

                frame.render_widget(
                    widgets::shortcut::Shortcut { label: "Beenden", key: "^Q" },
                    status_area
                );
            })?;

            if event::read()?.is_key_press() {
                return Ok(());
            }
        }
    })
}