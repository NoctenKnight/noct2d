use crate::geom::{eval_script, Scene};

#[derive(Debug, Default)]
pub struct TxManager {
    scene: Scene,
    snapshots: Vec<Scene>,
}

impl TxManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    pub fn depth(&self) -> usize {
        self.snapshots.len()
    }

    /// Evaluate a pipe DSL script atomically against the active scene.
    /// If any statement fails, the scene remains unchanged.
    pub fn eval(&mut self, script: &str) -> Result<(), String> {
        let mut candidate = self.scene.clone();
        eval_script(&mut candidate, script)?;
        self.scene = candidate;
        Ok(())
    }

    pub fn begin(&mut self) -> usize {
        self.snapshots.push(self.scene.clone());
        self.snapshots.len()
    }

    pub fn commit(&mut self) -> Result<usize, String> {
        if self.snapshots.pop().is_none() {
            return Err("no active transaction to commit".into());
        }
        Ok(self.snapshots.len())
    }

    pub fn rollback(&mut self) -> Result<usize, String> {
        let prev = self
            .snapshots
            .pop()
            .ok_or_else(|| "no active transaction to rollback".to_string())?;
        self.scene = prev;
        Ok(self.snapshots.len())
    }
}
