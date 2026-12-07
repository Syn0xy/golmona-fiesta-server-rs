use crate::{AsId, RawId};

const DEFAULT_CHUNKS: usize = 16;

type ChunkType = u64;
const CHUNK_SIZE: u32 = ChunkType::BITS;

pub struct BitIdPooler<T: AsId, const CHUNKS: usize = DEFAULT_CHUNKS> {
    used: [ChunkType; CHUNKS],
    _marker: std::marker::PhantomData<T>,
}

impl<T: AsId, const CHUNKS: usize> BitIdPooler<T, CHUNKS> {
    pub const fn new() -> Self {
        Self {
            used: [0; CHUNKS],
            _marker: std::marker::PhantomData,
        }
    }

    pub fn acquire(&mut self) -> Option<T> {
        for (chunk_index, chunk) in self.used.iter_mut().enumerate() {
            if *chunk != ChunkType::MAX {
                let bit = (!*chunk).trailing_zeros();
                let id = chunk_index as u32 * CHUNK_SIZE + bit;
                *chunk |= 1 << bit;
                return Some(T::from_raw_id(RawId::new(id)));
            }
        }

        None
    }

    pub fn release(&mut self, id: T) {
        let id = id.as_raw_id().inner();
        let chunk_index = id / CHUNK_SIZE;
        let bit = id % CHUNK_SIZE;
        self.used[chunk_index as usize] &= !(1 << bit);
    }
}

impl<T: AsId, const CHUNKS: usize> Default for BitIdPooler<T, CHUNKS> {
    fn default() -> Self {
        Self::new()
    }
}
