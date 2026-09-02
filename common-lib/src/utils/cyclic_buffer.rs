
#[derive(Debug, Clone)]
pub struct CyclicBuffer<T> {
    buffer: Vec<Option<T>>,
    capacity: usize,
    head: usize,
    tail: usize,
    size: usize,
}

impl<T> CyclicBuffer<T> {
    /// Creates a new cyclical buffer with a fixed capacity
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "Capacity must be greater than 0");

        // Pre-allocate the vector with None values
        let mut buffer = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            buffer.push(None);
        }

        Self {
            buffer,
            capacity,
            head: 0,
            tail: 0,
            size: 0,
        }
    }

    /// Returns true if the buffer is empty
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    /// Returns true if the buffer is full
    pub fn is_full(&self) -> bool {
        self.size == self.capacity
    }

    /// Returns the number of elements currently in the buffer
    pub fn len(&self) -> usize {
        self.size
    }

    /// Pushes an item into the buffer.
    /// If the buffer is full, it overwrites the oldest data and advances the head.
    pub fn push(&mut self, item: T) {
        if self.is_full() {
            // Overwriting oldest data, so we must advance the head
            self.head = (self.head + 1) % self.capacity;
            self.size -= 1;
        }

        self.buffer[self.tail] = Some(item);
        self.tail = (self.tail + 1) % self.capacity;
        self.size += 1;
    }

    /// Pops the oldest item out of the buffer.
    /// Returns None if the buffer is empty.
    pub fn pop(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }

        // take() leaves a None in its place and moves the value out
        let item = self.buffer[self.head].take();
        self.head = (self.head + 1) % self.capacity;
        self.size -= 1;

        item
    }
}