use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Lock-free SPSC ring buffer for audio samples.
/// Producer writes from audio callback thread; consumer reads from async task.
pub struct RingBuffer {
    buf: UnsafeCell<Vec<i16>>,
    capacity: usize,
    write_pos: AtomicUsize,
    read_pos: AtomicUsize,
}

unsafe impl Send for RingBuffer {}
unsafe impl Sync for RingBuffer {}

impl RingBuffer {
    /// Create a new ring buffer that holds `capacity` samples.
    /// Capacity is rounded up to the next power of two.
    pub fn new(capacity: usize) -> Self {
        let capacity = capacity.next_power_of_two();
        Self {
            buf: UnsafeCell::new(vec![0i16; capacity]),
            capacity,
            write_pos: AtomicUsize::new(0),
            read_pos: AtomicUsize::new(0),
        }
    }

    /// Write samples from the producer. Returns number of samples written.
    /// Safe to call from a non-async context (audio callback).
    pub fn write(&self, samples: &[i16]) -> usize {
        let mask = self.capacity - 1;
        let write = self.write_pos.load(Ordering::Relaxed);
        let read = self.read_pos.load(Ordering::Acquire);
        let available = self.capacity - (write - read);
        let to_write = samples.len().min(available);

        let buf = unsafe { &mut *self.buf.get() };
        let ptr = buf.as_mut_ptr();
        for (i, sample) in samples[..to_write].iter().enumerate() {
            let idx = (write + i) & mask;
            unsafe { ptr.add(idx).write(*sample); }
        }

        self.write_pos.store(write + to_write, Ordering::Release);
        to_write
    }

    /// Read samples into the provided buffer. Returns number of samples read.
    pub fn read(&self, dst: &mut [i16]) -> usize {
        let mask = self.capacity - 1;
        let read = self.read_pos.load(Ordering::Relaxed);
        let write = self.write_pos.load(Ordering::Acquire);
        let available = write - read;
        let to_read = dst.len().min(available);

        let buf = unsafe { &*self.buf.get() };
        for (i, slot) in dst[..to_read].iter_mut().enumerate() {
            let idx = (read + i) & mask;
            unsafe {
                *slot = buf.as_ptr().add(idx).read();
            }
        }

        self.read_pos.store(read + to_read, Ordering::Release);
        to_read
    }

    /// Number of samples currently available to read.
    pub fn available(&self) -> usize {
        let read = self.read_pos.load(Ordering::Relaxed);
        let write = self.write_pos.load(Ordering::Acquire);
        write.saturating_sub(read)
    }

    /// Reset buffer to empty.
    pub fn clear(&self) {
        let write = self.write_pos.load(Ordering::Relaxed);
        self.read_pos.store(write, Ordering::Release);
    }
}
