//! 0.5.3: the crafting recipes (`minecraft:crafting`) read across client ticks. In a large
//! pack their reply is big enough that decoding every `Recipe` at once stalls a tick, so the
//! reply is copied once and its recipes are decoded a slice at a time (thanks @allenplay7, #2).
//!
//! The call is the pinned SDK's own import for `Host::recipes_of_type` (b7fad5b: the same
//! named, signature-checked import the SDK's generated call links, as read from the 0.5.2
//! build's `mod.wasm`), with the SDK transport's reply contract: the game writes the answer
//! into `out` when it fits, otherwise keeps it for `host_reply` to copy into a buffer grown to
//! the length it returned. The SDK keeps its `host_via` private, so this mirrors it. The
//! decoding is the SDK's: a `u32` count, then each `Recipe` (`Reader::take`), nothing after.
use mod_api::wire::{Reader, Wire, WireError, Writer};
use mod_api::{ClientHost, Recipe};
use std::sync::Arc;

#[link(wasm_import_module = "horizon")]
unsafe extern "C" {
    #[link_name = "Host::recipes_of_type#06a126ed8dfbaa69"]
    fn recipes_of_type_import(input: *const u8, len: u32, out: *mut u8, cap: u32) -> u32;
    #[link_name = "host_reply"]
    fn host_reply(out: *mut u8);
}

/// The encoded answer of `recipes_of_type(kind)`, not yet decoded.
fn read_encoded(kind: &str) -> Vec<u8> {
    let mut args = Writer::new();
    args.put(kind);
    let input = args.bytes();
    let mut out: Vec<u8> = Vec::with_capacity(64 * 1024);
    let cap = out.capacity();
    // SAFETY: input and out are disjoint and live for the call; the import initializes exactly
    // `len` bytes of `out` when they fit, or else `host_reply` initializes `len` bytes of the
    // grown buffer (the SDK transport's contract). No pointer is kept after the call.
    unsafe {
        let len = recipes_of_type_import(input.as_ptr(), input.len() as u32, out.as_mut_ptr(), cap as u32) as usize;
        if len > cap {
            out.reserve(len);
            host_reply(out.as_mut_ptr());
        }
        out.set_len(len);
    }
    out
}

/// A crafting list being decoded.
pub struct Pending {
    buf: Vec<u8>,
    offset: usize,
    count: usize,
    list: Vec<Recipe>,
    max_slice: u64,
    slices: usize,
}

impl Pending {
    /// Reads the game's list of `kind` (one host call) without decoding its recipes yet.
    pub fn start(host: &dyn ClientHost, kind: &str) -> Result<Self, WireError> {
        let begin = host.millis();
        let buf = read_encoded(kind);
        let mut r = Reader::new(&buf);
        let count = r.take_len(Recipe::MIN)?;
        let offset = buf.len() - r.rest().len();
        log::info!("JEI crafting read: {} recipes, {} bytes, {} ms", count, buf.len(), host.millis().saturating_sub(begin));
        Ok(Self { buf, offset, count, list: Vec::with_capacity(count), max_slice: 0, slices: 0 })
    }

    /// Decodes the next slice (up to 256 recipes, about 4 ms); the whole list once done.
    pub fn advance(&mut self, host: &dyn ClientHost) -> Result<Option<Arc<[Recipe]>>, WireError> {
        let begin = host.millis();
        let mut r = Reader::new(&self.buf[self.offset..]);
        for n in 0..(self.count - self.list.len()).min(256) {
            if n > 0 && n % 8 == 0 && host.millis().saturating_sub(begin) >= 4 {
                break;
            }
            self.list.push(r.take::<Recipe>()?);
        }
        self.offset = self.buf.len() - r.rest().len();
        self.slices += 1;
        self.max_slice = self.max_slice.max(host.millis().saturating_sub(begin));
        if self.list.len() < self.count {
            return Ok(None);
        }
        if !r.rest().is_empty() {
            return Err(WireError::Trailing);
        }
        let items: Arc<[Recipe]> = std::mem::take(&mut self.list).into();
        self.buf = Vec::new();
        log::info!("JEI crafting ready: {} recipes, {} slices, longest {} ms", items.len(), self.slices, self.max_slice);
        Ok(Some(items))
    }
}
