//! An implementation of ticket lock
//!
use std::{
    cell::UnsafeCell,
    ops::{Deref, DerefMut},
    sync::atomic::{AtomicUsize, Ordering},
};

#[derive(Default)]
pub struct TicketLock<T> {
    curr: AtomicUsize,
    next: AtomicUsize,
    data: UnsafeCell<T>,
}

unsafe impl<T: Send> Send for TicketLock<T> {}
unsafe impl<T: Send> Sync for TicketLock<T> {}

impl<T> TicketLock<T> {
    #[allow(unused)]
    pub fn new(data: T) -> Self {
        TicketLock {
            curr: AtomicUsize::new(0),
            next: AtomicUsize::new(0),
            data: UnsafeCell::new(data),
        }
    }

    pub fn lock(&self) -> Guard<'_, T> {
        let ticket = self.next.fetch_add(1, Ordering::Relaxed);
        let mut tries = 0;

        while self.curr.load(Ordering::Acquire) != ticket {
            if tries <= 6 {
                for _ in 0..1u32 << tries {
                    std::hint::spin_loop();
                }
                tries += 1;
            } else {
                // it became very important to add this yielding logic, 
                // otherwise ticket locks with thread count > 8 are painfully slow. 
                std::thread::yield_now();
                tries = 0;
            }
        }

        Guard { lock: self, ticket }
    }
}

pub struct Guard<'a, T> {
    lock: &'a TicketLock<T>,
    ticket: usize,
}

impl<T> Drop for Guard<'_, T> {
    fn drop(&mut self) {
        self.lock
            .curr
            .store(self.ticket.wrapping_add(1), Ordering::Release);
    }
}

unsafe impl<T> Sync for Guard<'_, T> where T: Sync {}

impl<T> Deref for Guard<'_, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        unsafe { &*self.lock.data.get() }
    }
}

impl<T> DerefMut for Guard<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe { &mut *self.lock.data.get() }
    }
}
