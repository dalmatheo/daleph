use std::fmt;
use std::ptr;
use std::sync::atomic::{compiler_fence, Ordering};

pub fn zeroize_bytes(bytes: &mut [u8]) {
    for slot in bytes.iter_mut() {
        // SAFETY: `slot` is a valid, aligned, uniquely borrowed `*mut u8`.
        unsafe { ptr::write_volatile(slot, 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

pub fn zeroize_string(s: &mut String) {
    // SAFETY: zeroed bytes are immediately cleared so UTF-8 invariants hold.
    let buf = unsafe { s.as_mut_vec() };
    zeroize_bytes(buf);
    buf.clear();
}

#[derive(Default, PartialEq, Eq)]
pub struct SecretString(String);

impl SecretString {
    pub fn new(value: String) -> Self {
        Self(value)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn replace(&mut self, next: String) {
        zeroize_string(&mut self.0);
        self.0 = next;
    }

    pub fn clear(&mut self) {
        zeroize_string(&mut self.0);
    }

    pub fn take(&mut self) -> Self {
        Self(std::mem::take(&mut self.0))
    }

    pub fn into_inner_copy(&self) -> String {
        self.0.clone()
    }
}

impl Clone for SecretString {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

impl Drop for SecretString {
    fn drop(&mut self) {
        zeroize_string(&mut self.0);
    }
}
