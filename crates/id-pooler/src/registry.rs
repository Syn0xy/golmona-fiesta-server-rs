use crate::{AsId, BitIdPooler};

pub struct Registry<Id: AsId, T> {
    ids: BitIdPooler<Id>,
    inner: std::collections::HashMap<Id, T>,
}

impl<Id: AsId, T> Registry<Id, T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&Id, &T)> {
        self.inner.iter()
    }
}

impl<Id: AsId + std::hash::Hash, T> Registry<Id, T> {
    pub fn get(&self, id: &Id) -> Option<&T> {
        self.inner.get(id)
    }

    pub fn get_mut(&mut self, id: &Id) -> Option<&mut T> {
        self.inner.get_mut(id)
    }

    pub fn remove(&mut self, id: Id) -> Option<T> {
        let value = self.inner.remove(&id)?;
        self.ids.release(id);
        Some(value)
    }
}

impl<Id: AsId + std::hash::Hash + Copy, T> Registry<Id, T> {
    pub fn insert(&mut self, value: T) -> Option<Id> {
        let id = self.ids.acquire()?;
        self.inner.insert(id, value);
        Some(id)
    }
}

impl<Id: AsId, T> Default for Registry<Id, T> {
    fn default() -> Self {
        Self {
            ids: Default::default(),
            inner: Default::default(),
        }
    }
}
