use iced::mouse::Button;
use iced::widget::{Action, container, row, text};
use iced::{Alignment, Event};
use iced::{
    Element, Length, Renderer, Size, Theme, color, mouse,
    widget::{
        self, button,
        canvas::{self, Frame, Stroke},
        column, slider,
    },
};

use crate::layout::{Layout, WindowId};

mod layout;

fn main() {
    iced::application(
        || LayoutDemo {
            layout: Layout::new(Size {
                width: 0.0,
                height: 0.0,
            }),
            new_window_size: Size {
                width: 500.0,
                height: 500.0,
            },
        },
        LayoutDemo::update,
        LayoutDemo::view,
    )
    .theme(|_: &LayoutDemo| Theme::CatppuccinMocha)
    .run()
    .unwrap()
}

#[derive(Clone, Copy)]
enum Message {
    WindowWidth(f32),
    WindowHeight(f32),
    CreateWindow,
    FocusWindow(WindowId),
    ChangeLayoutBounds(Size),
}

struct LayoutDemo {
    layout: Layout,
    new_window_size: Size<f32>,
}

impl LayoutDemo {
    fn update(&mut self, msg: Message) {
        match msg {
            Message::WindowWidth(width) => self.new_window_size.width = width,
            Message::WindowHeight(height) => self.new_window_size.height = height,
            Message::CreateWindow => _ = self.layout.spawn_window(self.new_window_size),
            Message::FocusWindow(window_id) => self.layout.focused_window = Some(window_id),
            Message::ChangeLayoutBounds(size) => self.layout.adapt(size),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let controls = container(
            column![
                slider(
                    0.0..=1000.0,
                    self.new_window_size.width,
                    Message::WindowWidth
                ),
                slider(
                    0.0..=1000.0,
                    self.new_window_size.height,
                    Message::WindowHeight
                ),
                button("Create").on_press(Message::CreateWindow),
            ]
            .align_x(Alignment::Center),
        )
        .style(|_| container::background(color!(0x11111b)))
        .center_y(Length::Fill)
        .center_x(Length::Fixed(200.0))
        .padding(5);
        row![
            widget::canvas(WindowGrid {
                layout: &self.layout,
                new_window_size: self.new_window_size
            })
            .width(Length::Fill)
            .height(Length::Fill),
            controls
        ]
        .into()
    }
}

struct WindowGrid<'a> {
    layout: &'a Layout,
    new_window_size: Size,
}

impl<'a> canvas::Program<Message> for WindowGrid<'a> {
    type State = iced::Rectangle;

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &iced::Theme,
        bounds: iced::Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry<Renderer>> {
        let mut frame = Frame::new(renderer, bounds.size());
        let text = canvas::Text {
            size: 12.into(),
            color: color!(0xcdd6f4),
            align_x: text::Alignment::Center,
            align_y: iced::alignment::Vertical::Center,
            ..Default::default()
        };
        for candidate in self.layout.candidates(self.new_window_size, None) {
            frame.stroke_rectangle(
                candidate.window.rect.position(),
                candidate.window.rect.size(),
                Stroke::default().with_color(color!(0xf38ba8)),
            );
            frame.fill_text(canvas::Text {
                content: format!("{:?}", candidate),
                position: candidate.window.rect.center(),
                max_width: candidate.window.rect.width,
                ..text
            });
        }

        for window in self
            .layout
            .windows
            .values()
            .filter(|window| Some(window.id) != self.layout.focused_window)
        {
            frame.stroke_rectangle(
                window.rect.position(),
                window.rect.size(),
                Stroke::default().with_color(color!(0xb4befe)),
            );
            frame.fill_text(canvas::Text {
                content: format!("{:?}", window),
                position: window.rect.center(),
                max_width: window.rect.width,
                ..text
            });
        }

        if let Some(focused) = self.layout.focused_window {
            let window = &self.layout.windows[&focused];
            frame.stroke_rectangle(
                window.rect.position(),
                window.rect.size(),
                Stroke::default().with_color(color!(0xcba6f7)),
            );
            frame.fill_text(canvas::Text {
                content: format!("{:?}", window),
                position: window.rect.center(),
                max_width: window.rect.width,
                ..text
            });
        }
        vec![frame.into_geometry()]
    }

    fn update(
        &self,
        state: &mut Self::State,
        event: &iced::Event,
        bounds: iced::Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<widget::Action<Message>> {
        if let Event::Mouse(mouse::Event::ButtonPressed(Button::Left)) = event {
            for window in self.layout.windows.values() {
                if cursor.is_over(window.rect) {
                    return Some(Action::publish(Message::FocusWindow(window.id)));
                }
            }
        }
        if bounds != *state {
            *state = bounds;
            return Some(Action::publish(Message::ChangeLayoutBounds(bounds.size())));
        }

        None
    }
}
