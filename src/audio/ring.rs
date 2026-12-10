use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

pub(crate) struct VoiceStatus {
    pub(crate) playing: AtomicBool,
    pub(crate) completed: AtomicBool,
    pub(crate) alive: AtomicBool,
    pub(crate) position_ms: AtomicU32,
}

impl VoiceStatus {
    pub(crate) fn new(playing: bool) -> Self {
        Self {
            playing: AtomicBool::new(playing),
            completed: AtomicBool::new(false),
            alive: AtomicBool::new(true),
            position_ms: AtomicU32::new(0),
        }
    }
}

pub(crate) struct PcmRingBuffer {
    sample_rate: u32,
    channels: u16,
    mask: usize,
    buf: Box<[AtomicU32]>,
    read_pos: AtomicUsize,
    write_pos: AtomicUsize,
    frames_consumed: AtomicU64,
    eof: AtomicBool,
}

impl PcmRingBuffer {
    pub(crate) fn new(sample_rate: u32, channels: u16, min_frames: usize) -> Self {
        let rate = sample_rate.max(4_000);
        let ch = channels.clamp(1, 2);
        let min_samples = min_frames.max(256).saturating_mul(usize::from(ch));
        let cap = min_samples.next_power_of_two();
        let mut buf = Vec::with_capacity(cap);
        for _ in 0..cap {
            buf.push(AtomicU32::new(0));
        }
        Self {
            sample_rate: rate,
            channels: ch,
            mask: cap - 1,
            buf: buf.into_boxed_slice(),
            read_pos: AtomicUsize::new(0),
            write_pos: AtomicUsize::new(0),
            frames_consumed: AtomicU64::new(0),
            eof: AtomicBool::new(false),
        }
    }

    #[inline]
    pub(crate) fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    #[inline]
    pub(crate) fn channels(&self) -> u16 {
        self.channels
    }

    #[inline]
    pub(crate) fn capacity_samples(&self) -> usize {
        self.buf.len()
    }

    #[inline]
    pub(crate) fn available_read(&self) -> usize {
        let w = self.write_pos.load(Ordering::Acquire);
        let r = self.read_pos.load(Ordering::Relaxed);
        w.wrapping_sub(r)
    }

    #[inline]
    pub(crate) fn available_read_frames(&self) -> usize {
        self.available_read() / usize::from(self.channels)
    }

    #[inline]
    pub(crate) fn available_write(&self) -> usize {
        let r = self.read_pos.load(Ordering::Acquire);
        let w = self.write_pos.load(Ordering::Relaxed);
        self.buf.len().saturating_sub(w.wrapping_sub(r))
    }

    #[inline]
    pub(crate) fn frames_consumed(&self) -> u64 {
        self.frames_consumed.load(Ordering::Acquire)
    }

    #[inline]
    pub(crate) fn set_eof(&self, eof: bool) {
        self.eof.store(eof, Ordering::Release);
    }

    #[inline]
    pub(crate) fn is_eof(&self) -> bool {
        self.eof.load(Ordering::Acquire)
    }

    pub(crate) fn push_converted<T: Copy, F: Fn(T) -> f32>(
        &self,
        samples: &[T],
        convert: F,
    ) -> usize {
        let free = self.available_write();
        let ch = usize::from(self.channels);
        let aligned_free = (free / ch) * ch;
        let aligned_len = (samples.len() / ch) * ch;
        let to_write = aligned_len.min(aligned_free);
        if to_write == 0 {
            return 0;
        }
        let mut w = self.write_pos.load(Ordering::Relaxed);
        for &s in &samples[..to_write] {
            self.buf[w & self.mask].store(convert(s).to_bits(), Ordering::Relaxed);
            w = w.wrapping_add(1);
        }
        self.write_pos.store(w, Ordering::Release);
        to_write
    }

    #[inline]
    pub(crate) fn push_f32(&self, samples: &[f32]) -> usize {
        self.push_converted(samples, |s| s)
    }

    #[inline]
    pub(crate) fn push_i16(&self, samples: &[i16]) -> usize {
        self.push_converted(samples, |s| f32::from(s) / 32768.0)
    }

    #[inline]
    pub(crate) fn push_u8(&self, samples: &[u8]) -> usize {
        self.push_converted(samples, |b| (f32::from(b) - 128.0) / 128.0)
    }

    #[inline]
    pub(crate) fn peek_sample(&self, offset: usize) -> f32 {
        let r = self.read_pos.load(Ordering::Relaxed);
        f32::from_bits(self.buf[r.wrapping_add(offset) & self.mask].load(Ordering::Relaxed))
    }

    #[inline]
    pub(crate) fn advance_frames(&self, frames: usize) {
        if frames == 0 {
            return;
        }
        let samples = frames * usize::from(self.channels);
        let r = self.read_pos.load(Ordering::Relaxed);
        self.read_pos
            .store(r.wrapping_add(samples), Ordering::Release);
        self.frames_consumed
            .fetch_add(frames as u64, Ordering::Release);
    }

    pub(crate) fn pop_f32(&self, dst: &mut [f32]) -> usize {
        let ch = usize::from(self.channels);
        let max_frames = dst.len() / ch;
        let avail_frames = self.available_read_frames();
        let frames = max_frames.min(avail_frames);
        if frames == 0 {
            return 0;
        }
        let samples = frames * ch;
        let r = self.read_pos.load(Ordering::Relaxed);
        for (i, slot) in dst[..samples].iter_mut().enumerate() {
            *slot = f32::from_bits(self.buf[r.wrapping_add(i) & self.mask].load(Ordering::Relaxed));
        }
        self.read_pos
            .store(r.wrapping_add(samples), Ordering::Release);
        self.frames_consumed
            .fetch_add(frames as u64, Ordering::Release);
        samples
    }
}

pub(crate) struct CommandQueue<T> {
    mask: usize,
    slots: Box<[UnsafeCell<MaybeUninit<T>>]>,
    head: AtomicUsize,
    tail: AtomicUsize,
    producer_lock: Mutex<()>,
}

unsafe impl<T: Send> Send for CommandQueue<T> {}
unsafe impl<T: Send> Sync for CommandQueue<T> {}

impl<T> CommandQueue<T> {
    pub(crate) fn new(min_capacity: usize) -> Self {
        let cap = min_capacity.max(16).next_power_of_two();
        let mut slots = Vec::with_capacity(cap);
        for _ in 0..cap {
            slots.push(UnsafeCell::new(MaybeUninit::uninit()));
        }
        Self {
            mask: cap - 1,
            slots: slots.into_boxed_slice(),
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            producer_lock: Mutex::new(()),
        }
    }

    pub(crate) fn push(&self, value: T) -> bool {
        let Ok(_guard) = self.producer_lock.lock() else {
            return false;
        };
        let tail = self.tail.load(Ordering::Relaxed);
        let head = self.head.load(Ordering::Acquire);
        if tail.wrapping_sub(head) >= self.slots.len() {
            return false;
        }
        unsafe {
            (*self.slots[tail & self.mask].get()).write(value);
        }
        self.tail.store(tail.wrapping_add(1), Ordering::Release);
        true
    }

    pub(crate) fn pop(&self) -> Option<T> {
        let head = self.head.load(Ordering::Relaxed);
        let tail = self.tail.load(Ordering::Acquire);
        if head == tail {
            return None;
        }
        let value = unsafe { (*self.slots[head & self.mask].get()).assume_init_read() };
        self.head.store(head.wrapping_add(1), Ordering::Release);
        Some(value)
    }
}

impl<T> Drop for CommandQueue<T> {
    fn drop(&mut self) {
        while self.pop().is_some() {}
    }
}
