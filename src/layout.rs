mod window;

use std::collections::HashMap;

use iced::{Point, Rectangle, Size};

pub use window::{Neighbors, Window, WindowId};

use crate::layout::window::WindowCandidate;

#[derive(Debug)]
pub struct Layout {
    pub windows: HashMap<WindowId, Window>,
    pub last_used_window_id: WindowId,
    pub size: Size,
    pub current_rect: Rectangle,
    pub focused_window: Option<WindowId>,
}

impl Layout {
    pub fn new(size: Size) -> Self {
        Layout {
            windows: HashMap::new(),
            last_used_window_id: WindowId::default(),
            size,
            current_rect: Rectangle::default(),
            focused_window: None,
        }
    }

    pub fn adapt(&mut self, size: Size) {
        self.size = size;
        let current_center = self.current_rect.center();
        let new_center = Rectangle::new(Point { x: 0.0, y: 0.0 }, self.size).center();
        let transformation = dbg!(new_center - current_center);
        for window in self.windows.values_mut() {
            window.rect = window.rect + transformation;
        }

        self.current_rect = self.current_rect + transformation;
    }

    pub fn spawn_window(&mut self, size: Size) -> Option<WindowId> {
        let window_id = self.next_window_id();
        if self.windows.is_empty() {
            let top_left = Point {
                x: (self.size.width - size.width) / 2.0,
                y: (self.size.height - size.height) / 2.0,
            };

            let win = Window {
                id: window_id,
                rect: Rectangle::new(top_left, size),
                neighbors: Neighbors::default(),
            };

            self.current_rect = win.rect;
            self.windows.insert(window_id, win);
            self.focused_window = Some(window_id);
            return Some(window_id);
        }

        let candidate = self
            .candidates(size, Some(window_id))
            .max_by_key(|candidate| {
                let mut priority = candidate.overlap;
                if candidate
                    .window
                    .neighbors
                    .iter()
                    .any(|(_, window)| Some(window) == self.focused_window)
                {
                    priority *= 1.5;
                }

                if candidate.window.neighbors.iter().count() > 1 {
                    priority *= 1.5;
                }

                OrdFloat(priority)
            })?;

        for (direction, neighbor) in candidate.window.neighbors.iter() {
            let window =
                &mut self.windows.get_mut(&neighbor).unwrap().neighbors[direction.opposite()];
            if candidate.prepend {
                window.insert(0, candidate.window.id);
            } else {
                window.push(candidate.window.id);
            }
        }

        self.current_rect = candidate.window.rect.union(&self.current_rect);
        self.windows.insert(candidate.window.id, candidate.window);
        self.adapt(self.size);
        self.focused_window = Some(window_id);
        Some(window_id)
    }

    pub fn candidates(
        &self,
        size: Size,
        id: Option<WindowId>,
    ) -> impl Iterator<Item = WindowCandidate> {
        self.windows
            .values()
            .flat_map(move |window| {
                window.window_candidates(
                    &self.windows,
                    size,
                    id.unwrap_or(self.peek_next_window_id()),
                )
            })
            .filter(|candidate| {
                let union = candidate.window.rect.union(&self.current_rect);
                union.size().width <= self.size.width
                    && union.size().height <= self.size.height
                    && !self
                        .windows
                        .values()
                        .any(|window| window.rect.intersects(&candidate.window.rect))
            })
    }
}

#[allow(clippy::derive_ord_xor_partial_ord)]
#[derive(PartialEq, PartialOrd)]
struct OrdFloat(f32);
impl Eq for OrdFloat {}
impl Ord for OrdFloat {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.partial_cmp(other).unwrap()
    }
}
