use super::anchor::Anchor;
use kurbo::{BezPath, Rect, Shape as _};

#[derive(Debug, Clone)]
pub struct ShapeNode {
    pub path: BezPath,
    pub fill: Option<String>,
    pub stroke: Option<(String, f64)>,
}

impl ShapeNode {
    pub fn new(path: BezPath) -> Self {
        Self {
            path,
            fill: Some("#000000".to_string()),
            stroke: None,
        }
    }

    pub fn bounding_box(&self) -> Rect {
        self.path.bounding_box()
    }
}

#[derive(Debug, Clone)]
pub struct Scene {
    pub width: f64,
    pub height: f64,
    pub layers: Vec<(String, ShapeNode)>,
}

impl Default for Scene {
    fn default() -> Self {
        Self::new(100.0, 100.0)
    }
}

impl Scene {
    pub fn new(width: f64, height: f64) -> Self {
        Self {
            width,
            height,
            layers: Vec::new(),
        }
    }

    pub fn canvas_rect(&self) -> Rect {
        Rect::new(
            -self.width * 0.5,
            -self.height * 0.5,
            self.width * 0.5,
            self.height * 0.5,
        )
    }

    pub fn get(&self, name: &str) -> Option<&ShapeNode> {
        self.layers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, node)| node)
    }

    /// Insert or update a named layer, preserving its z-order if it already exists.
    pub fn upsert(&mut self, name: String, node: ShapeNode) {
        if let Some((_, existing)) = self.layers.iter_mut().find(|(n, _)| n == &name) {
            *existing = node;
        } else {
            self.layers.push((name, node));
        }
    }

    pub fn delete(&mut self, name: &str) -> bool {
        let len_before = self.layers.len();
        self.layers.retain(|(n, _)| n != name);
        self.layers.len() != len_before
    }

    pub fn clear(&mut self) {
        self.layers.clear();
    }

    pub fn z_front(&mut self, name: &str) -> Result<(), String> {
        let idx = self
            .layers
            .iter()
            .position(|(n, _)| n == name)
            .ok_or_else(|| format!("unknown shape '{name}'"))?;
        let item = self.layers.remove(idx);
        self.layers.push(item);
        Ok(())
    }

    pub fn z_back(&mut self, name: &str) -> Result<(), String> {
        let idx = self
            .layers
            .iter()
            .position(|(n, _)| n == name)
            .ok_or_else(|| format!("unknown shape '{name}'"))?;
        let item = self.layers.remove(idx);
        self.layers.insert(0, item);
        Ok(())
    }

    pub fn resolve_anchor(&self, object: &str, field: &str) -> Result<kurbo::Point, String> {
        let anchor = Anchor::parse(field)?;
        if object == "canvas" {
            return Ok(anchor.point_on(self.canvas_rect()));
        }
        let shape = self
            .get(object)
            .ok_or_else(|| format!("unknown shape '{object}'"))?;
        Ok(anchor.point_on(shape.bounding_box()))
    }
}
