use core::fmt;
use smallvec::SmallVec;
use std::collections::HashMap;
use std::iter::Peekable;
use std::ops::Index;
use std::ops::IndexMut;
use std::slice;
use strum::IntoEnumIterator;

use iced::{Point, Size};

use iced::Rectangle;

use crate::layout::Layout;

#[derive(strum_macros::EnumIter, Debug, Clone, Copy)]
pub enum Direction {
    Left = 0,
    Right,
    Top,
    Bottom,
}

impl Direction {
    pub fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Top => Self::Bottom,
            Self::Bottom => Self::Top,
        }
    }
}

#[derive(Default)]
pub struct Neighbors([SmallVec<[WindowId; 1]>; 4]);
struct NeighborIter<'a> {
    neighbors: &'a Neighbors,
    iter: slice::Iter<'a, WindowId>,
    direction: Peekable<DirectionIter>,
}

impl fmt::Debug for Neighbors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map()
            .entries(
                Direction::iter()
                    .filter(|direction| !self[*direction].is_empty())
                    .map(|direction| (direction, &self[direction])),
            )
            .finish()
    }
}

impl<'a> Iterator for NeighborIter<'a> {
    type Item = (Direction, WindowId);

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(window) = self.iter.next() {
            Some((*self.direction.peek()?, *window))
        } else {
            self.direction.next()?;
            self.iter = self.neighbors[*self.direction.peek()?].iter();
            self.next()
        }
    }
}

impl Neighbors {
    pub fn iter(&self) -> impl Iterator<Item = (Direction, WindowId)> {
        NeighborIter {
            neighbors: self,
            iter: self[Direction::Left].iter(),
            direction: Direction::iter().peekable(),
        }
    }

    pub fn with(mut self, direction: Direction, window: WindowId) -> Self {
        self[direction].push(window);
        self
    }
}

impl Index<Direction> for Neighbors {
    type Output = SmallVec<[WindowId; 1]>;

    fn index(&self, index: Direction) -> &Self::Output {
        &self.0[index as usize]
    }
}

impl IndexMut<Direction> for Neighbors {
    fn index_mut(&mut self, index: Direction) -> &mut Self::Output {
        &mut self.0[index as usize]
    }
}

#[derive(Default, Clone, Copy, Hash, PartialEq, Eq, Debug)]
pub struct WindowId(usize);

#[derive(Debug)]
pub struct Window {
    pub id: WindowId,
    pub neighbors: Neighbors,
    pub rect: Rectangle,
}

#[derive(Debug)]
pub struct WindowCandidate {
    pub overlap: f32,
    pub prepend: bool,
    pub window: Window,
}

impl Window {
    pub fn window_candidates(
        &self,
        windows: &HashMap<WindowId, Window>,
        size: Size,
        id: WindowId,
    ) -> impl Iterator<Item = WindowCandidate> {
        use Direction as D;
        [
            self.neighbors[D::Top]
                .first()
                .filter(|window_right| self.rect.x < windows[window_right].rect.x)
                .map(|window_right| WindowCandidate {
                    overlap: windows[window_right].rect.x - self.rect.x
                        + windows[window_right].rect.height,
                    window: Window {
                        id,
                        neighbors: Neighbors::default()
                            .with(D::Right, *window_right)
                            .with(D::Bottom, self.id),
                        rect: Rectangle::new(
                            Point {
                                x: windows[window_right].rect.x,
                                y: self.rect.y - size.height,
                            },
                            size,
                        ),
                    },
                    prepend: true,
                }),
            self.neighbors[D::Top].is_empty().then(|| WindowCandidate {
                overlap: self.rect.width.min(size.width),
                window: Window {
                    id,
                    neighbors: Neighbors::default().with(D::Bottom, self.id),
                    rect: Rectangle::new(
                        Point {
                            x: self.rect.center_x() - size.width / 2.0,
                            y: self.rect.y - size.height,
                        },
                        size,
                    ),
                },
                prepend: false,
            }),
            self.neighbors[D::Top]
                .last()
                .filter(|window_right| {
                    self.rect.x + self.rect.width
                        < windows[window_right].rect.x + windows[window_right].rect.y
                })
                .map(|window_left| WindowCandidate {
                    overlap: self.rect.x + self.rect.width
                        - windows[window_left].rect.x
                        - windows[window_left].rect.width
                        + windows[window_left].rect.height,
                    window: Window {
                        id,
                        neighbors: Neighbors::default()
                            .with(D::Bottom, self.id)
                            .with(D::Left, *window_left),
                        rect: Rectangle::new(
                            Point {
                                x: windows[window_left].rect.x - size.width,
                                y: self.rect.y - size.height,
                            },
                            size,
                        ),
                    },
                    prepend: false,
                }),
            self.neighbors[D::Left].is_empty().then(|| WindowCandidate {
                overlap: self.rect.height,
                window: Window {
                    id,
                    neighbors: Neighbors::default().with(D::Right, self.id),
                    rect: Rectangle::new(
                        Point {
                            x: self.rect.x - size.width,
                            y: self.rect.center_y() - size.height / 2.0,
                        },
                        size,
                    ),
                },
                prepend: false,
            }),
            self.neighbors[D::Right]
                .is_empty()
                .then(|| WindowCandidate {
                    overlap: self.rect.height,
                    window: Window {
                        id,
                        neighbors: Neighbors::default().with(D::Left, self.id),
                        rect: Rectangle::new(
                            Point {
                                x: self.rect.x + self.rect.width,
                                y: self.rect.center_y() - size.height / 2.0,
                            },
                            size,
                        ),
                    },
                    prepend: false,
                }),
            self.neighbors[D::Bottom]
                .first()
                .filter(|window_right| self.rect.x < windows[window_right].rect.x)
                .map(|window_right| WindowCandidate {
                    overlap: windows[window_right].rect.x - self.rect.x
                        + windows[window_right].rect.height,
                    window: Window {
                        id,
                        neighbors: Neighbors::default()
                            .with(D::Right, *window_right)
                            .with(D::Top, self.id),
                        rect: Rectangle::new(
                            Point {
                                x: windows[window_right].rect.x,
                                y: self.rect.y,
                            },
                            size,
                        ),
                    },
                    prepend: true,
                }),
            self.neighbors[D::Bottom]
                .is_empty()
                .then(|| WindowCandidate {
                    overlap: self.rect.width.min(size.width),
                    window: Window {
                        id,
                        neighbors: Neighbors::default().with(D::Top, self.id),
                        rect: Rectangle::new(
                            Point {
                                x: self.rect.center_x() - size.width / 2.0,
                                y: self.rect.y + self.rect.height,
                            },
                            size,
                        ),
                    },
                    prepend: false,
                }),
            self.neighbors[D::Bottom]
                .last()
                .filter(|window_right| {
                    self.rect.x + self.rect.width
                        < windows[window_right].rect.x + windows[window_right].rect.y
                })
                .map(|window_left| WindowCandidate {
                    overlap: self.rect.x + self.rect.width
                        - windows[window_left].rect.x
                        - windows[window_left].rect.width
                        + windows[window_left].rect.height,
                    window: Window {
                        id,
                        neighbors: Neighbors::default()
                            .with(D::Top, self.id)
                            .with(D::Left, *window_left),
                        rect: Rectangle::new(
                            Point {
                                x: windows[window_left].rect.x - size.width,
                                y: self.rect.y + self.rect.height,
                            },
                            size,
                        ),
                    },
                    prepend: false,
                }),
        ]
        .into_iter()
        .flatten()
    }
}

impl Layout {
    pub fn next_window_id(&mut self) -> WindowId {
        self.last_used_window_id.0 += 1;
        self.last_used_window_id
    }

    pub fn peek_next_window_id(&self) -> WindowId {
        WindowId(self.last_used_window_id.0 + 1)
    }
}
