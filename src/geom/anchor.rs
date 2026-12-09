use kurbo::{Point, Rect};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    Center,
    N,
    S,
    E,
    W,
    Nw,
    Ne,
    Sw,
    Se,
}

impl Anchor {
    pub fn parse(name: &str) -> Result<Self, String> {
        match name.to_ascii_lowercase().as_str() {
            "center" | "c" => Ok(Self::Center),
            "n" | "top" => Ok(Self::N),
            "s" | "bottom" => Ok(Self::S),
            "e" | "right" => Ok(Self::E),
            "w" | "left" => Ok(Self::W),
            "nw" | "top_left" => Ok(Self::Nw),
            "ne" | "top_right" => Ok(Self::Ne),
            "sw" | "bottom_left" => Ok(Self::Sw),
            "se" | "bottom_right" => Ok(Self::Se),
            other => Err(format!(
                "unknown anchor '{other}' (expected center, n, s, e, w, nw, ne, sw, se)"
            )),
        }
    }

    pub fn point_on(self, rect: Rect) -> Point {
        let cx = (rect.x0 + rect.x1) * 0.5;
        let cy = (rect.y0 + rect.y1) * 0.5;
        match self {
            Self::Center => Point::new(cx, cy),
            Self::N => Point::new(cx, rect.y0),
            Self::S => Point::new(cx, rect.y1),
            Self::E => Point::new(rect.x1, cy),
            Self::W => Point::new(rect.x0, cy),
            Self::Nw => Point::new(rect.x0, rect.y0),
            Self::Ne => Point::new(rect.x1, rect.y0),
            Self::Sw => Point::new(rect.x0, rect.y1),
            Self::Se => Point::new(rect.x1, rect.y1),
        }
    }
}
