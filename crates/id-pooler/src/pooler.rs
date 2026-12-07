use crate::AsId;

pub struct IdPooler<T: AsId> {
    next_id: Option<T>,
    free_ids: std::collections::HashSet<T>,
}

impl<T: AsId> IdPooler<T> {
    pub fn new() -> Self {
        Self {
            next_id: Some(T::from_default()),
            free_ids: std::collections::HashSet::new(),
        }
    }
}

impl<T: AsId + std::hash::Hash> IdPooler<T> {
    pub fn acquire(&mut self) -> Option<T> {
        if let Some(id) = self.free_ids.extract_if(|_| true).next() {
            return Some(id);
        }

        let id = self.next_id.take()?;
        self.next_id = id.as_raw_id().next().map(T::from_raw_id);
        Some(id)
    }

    pub fn release(&mut self, id: T) {
        self.free_ids.insert(id);
    }
}

impl<T: AsId> Default for IdPooler<T> {
    fn default() -> Self {
        Self::new()
    }
}
