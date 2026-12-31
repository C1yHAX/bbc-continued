//! Own pictures in ports that read the game's files themselves instead of through DirectStorage.

use std::ops::Range;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use bbc_runtime::{detour, memory};

/// `(device, stream, file, place in the unpacked file, to, offset there, bytes)` asks for a part of a file.
const READ: usize = 0x028C_9730;
const ENTRY_READ: [u8; 8] = [0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53];
/// `(device, room, pins, urgency, whether it reads from memory)` makes a stream.
const MAKE: usize = 0x028C_9460;
/// `(device, stream, from, offset there, to, offset there, size, kind of size)` asks for one piece.
const PIECE: usize = 0x028C_9680;
const HAND_IN: usize = 0x000E_88F0;
const WAIT: usize = 0x000E_8960;

/// Where the game's object of a packed file has the words that describe its blocks, and how many.
const BLOCKS: usize = 0x20;
const BLOCK_COUNT: usize = 0x28;

type Read = unsafe extern "win64" fn(usize, usize, usize, u64, usize, usize, u64) -> u64;
type Make = unsafe extern "win64" fn(usize, u32, u8, i32, i32) -> usize;
type Piece = unsafe extern "win64" fn(usize, usize, usize, u64, usize, usize, u64, u8) -> u64;
type OfStream = unsafe extern "win64" fn(usize, usize) -> u64;

/// A block of the archive that gets another content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    /// Its place in the file.
    pub stored: u64,
    /// Its place in the unpacked file.
    pub unpacked: u64,
    pub picture: usize,
}

pub struct Pictures {
    /// Sorted by their places.
    pub blocks: Vec<Block>,
    pub pixels: fn(usize) -> &'static [u8],
    pub enabled: fn() -> bool,
}

struct Streams {
    make: Make,
    piece: Piece,
    hand_in: OfStream,
    wait: OfStream,
}

static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
static STREAMS: OnceLock<Streams> = OnceLock::new();
static PICTURES: OnceLock<Pictures> = OnceLock::new();

/// Whether this port has replaced the function that reads the game's files.
pub fn is_replaced(base: usize) -> bool {
    !memory::starts_with(base + READ, &ENTRY_READ) && detour::is_function(base + READ, &ENTRY_READ)
}

pub fn install(base: usize, pictures: Pictures) -> Result<(), String> {
    let streams = unsafe {
        Streams {
            make: std::mem::transmute::<usize, Make>(base + MAKE),
            piece: std::mem::transmute::<usize, Piece>(base + PIECE),
            hand_in: std::mem::transmute::<usize, OfStream>(base + HAND_IN),
            wait: std::mem::transmute::<usize, OfStream>(base + WAIT),
        }
    };
    if STREAMS.set(streams).is_err() || PICTURES.set(pictures).is_err() {
        return Err("installed already".into());
    }
    unsafe { detour::detour(base + READ, &ENTRY_READ, read_part as *const () as usize, &ORIGINAL) }
}

unsafe extern "win64" fn read_part(
    device: usize,
    stream: usize,
    file: usize,
    from: u64,
    to: usize,
    offset: usize,
    bytes: u64,
) -> u64 {
    let read: Read = unsafe { std::mem::transmute(ORIGINAL.load(Ordering::Acquire)) };
    let stock =
        |part: Range<u64>, to, offset| unsafe { read(device, stream, file, part.start, to, offset, part.end - part.start) };
    let end = from + bytes;
    let pictures = PICTURES.get().filter(|pictures| (pictures.enabled)());
    let own = pictures.map_or(&[][..], |pictures| unsafe { pictures.within(file, from..end) });
    let offset_of = |place: u64| offset + (place - from) as usize;
    let (mut next, mut result) = (from, 1);
    for block in own {
        let pixels = pictures.map_or(&[][..], |pictures| (pictures.pixels)(block.picture));
        if block.unpacked > next {
            result &= stock(next..block.unpacked, to, offset_of(next));
        }
        next = block.unpacked + pixels.len() as u64;
        // The game waits for something from this stream, so what nobody needs is still read.
        result &= stock(block.unpacked..next, unread(), 0);
        unsafe { copy(device, pixels, to, offset_of(block.unpacked)) };
    }
    if own.is_empty() || next < end {
        result &= stock(next..end, to, offset_of(next));
    }
    result
}

impl Pictures {
    /// The own blocks in this part of the unpacked file, if it is the archive with the pictures.
    ///
    /// # Safety
    /// `file` is one of the game's files.
    unsafe fn within(&self, file: usize, part: Range<u64>) -> &[Block] {
        let first = self.blocks.partition_point(|block| block.unpacked < part.start);
        let is_inside = |block: &&Block| block.unpacked + (self.pixels)(block.picture).len() as u64 <= part.end;
        let count = self.blocks[first..].iter().take_while(is_inside).count();
        let found = &self.blocks[first..first + count];
        if found.iter().all(|block| unsafe { has_block(file, block) }) { found } else { &[] }
    }
}

/// Whether the file has a block at these places.
unsafe fn has_block(file: usize, block: &Block) -> bool {
    const STEP: u64 = 256;
    const PART: u64 = 4096;
    let words = unsafe { memory::peek::<usize>(file + BLOCKS) }.filter(|words| memory::is_pointer(*words));
    let count = unsafe { memory::peek::<u32>(file + BLOCK_COUNT) };
    let Some((words, count)) = words.zip(count) else { return false };
    let words = unsafe { std::slice::from_raw_parts(words as *const u64, count as usize) };
    let unpacked = |word: u64| (word >> 30 & 0x3F_FFFF) * PART;
    let at = words.partition_point(|word| unpacked(*word) < block.unpacked);
    words.get(at).is_some_and(|word| unpacked(*word) == block.unpacked && (word & 0x3FF_FFFF) * STEP == block.stored)
}

/// Memory for what the game reads and nobody needs.
fn unread() -> usize {
    static MEMORY: OnceLock<Box<[u8]>> = OnceLock::new();
    MEMORY.get_or_init(|| vec![0; 1 << 20].into()).as_ptr() as usize
}

/// Has the port bring the picture to where the game wants it, which may not be plain memory.
unsafe fn copy(device: usize, pixels: &'static [u8], to: usize, offset: usize) {
    const URGENT: i32 = 2;
    const FROM_MEMORY: i32 = 1;
    const NOT_PACKED: u8 = 4;
    static OWN: Mutex<usize> = Mutex::new(0);
    let Some(streams) = STREAMS.get() else { return };
    let size = pixels.len() as u64;
    let mut stream = OWN.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        if *stream == 0 {
            *stream = (streams.make)(device, 1, 0, URGENT, FROM_MEMORY);
        }
        (streams.piece)(device, *stream, pixels.as_ptr() as usize, 0, to, offset, size << 24 | size, NOT_PACKED);
        (streams.hand_in)(device, *stream);
        (streams.wait)(device, *stream);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PICTURE: [u8; 0x4000] = [7; 0x4000];
    static STOCK: Mutex<Vec<(u64, usize, u64)>> = Mutex::new(Vec::new());
    static OWN: Mutex<Vec<(usize, usize, u64)>> = Mutex::new(Vec::new());

    unsafe extern "win64" fn read(_: usize, _: usize, _: usize, from: u64, to: usize, offset: usize, bytes: u64) -> u64 {
        STOCK.lock().unwrap().push((from, if to == unread() { usize::MAX } else { to + offset }, bytes));
        1
    }
    unsafe extern "win64" fn make(_: usize, _: u32, _: u8, _: i32, memory: i32) -> usize {
        memory as usize * 99
    }
    unsafe extern "win64" fn piece(
        _: usize,
        stream: usize,
        from: usize,
        _: u64,
        to: usize,
        offset: usize,
        size: u64,
        _: u8,
    ) -> u64 {
        assert_eq!((from, stream), (PIXELS.as_ptr() as usize, 99));
        OWN.lock().unwrap().push((to + offset, stream, size & 0xFFF_FFFF));
        1
    }
    unsafe extern "win64" fn of_stream(_: usize, _: usize) -> u64 {
        1
    }
    static PIXELS: [u8; 0x4000] = PICTURE;

    fn word(stored: u64, unpacked: u64) -> u64 {
        stored / 256 | (unpacked / 4096) << 30
    }

    #[test]
    fn only_the_own_blocks_of_the_archive_get_other_contents() {
        let block = |stored, unpacked| Block { stored, unpacked, picture: 0 };
        let blocks = vec![block(0x500, 0x8000), block(0x700, 0x1_0000)];
        let streams = Streams { make, piece, hand_in: of_stream, wait: of_stream };
        assert!(STREAMS.set(streams).is_ok() && PICTURES.set(Pictures { blocks, pixels: |_| &PIXELS, enabled: || true }).is_ok());
        ORIGINAL.store(read as *const () as usize, Ordering::Release);

        let ours = [word(0x100, 0), word(0x500, 0x8000), word(0x600, 0xC000), word(0x700, 0x1_0000), word(0x900, 0x1_4000)];
        let other = [word(0x100, 0), word(0x400, 0x8000), word(0x600, 0xC000), word(0x700, 0x1_0000), word(0x900, 0x1_4000)];
        let file = |words: &[u64]| [0, 0, 0, 0, words.as_ptr() as usize, words.len()];
        let (ours, other, plain) = (file(&ours), file(&other), [0usize; 6]);
        let ask = |file: &[usize; 6], from: u64, bytes: u64| {
            STOCK.lock().unwrap().clear();
            OWN.lock().unwrap().clear();
            assert_eq!(unsafe { read_part(1, 2, file.as_ptr() as usize, from, 0x100_0000, 0x10, bytes) }, 1);
            (STOCK.lock().unwrap().clone(), OWN.lock().unwrap().clone())
        };
        const TO: usize = 0x100_0010;
        const NOWHERE: usize = usize::MAX;
        assert_eq!(ask(&ours, 0x8000, 0x4000), (vec![(0x8000, NOWHERE, 0x4000)], vec![(TO, 99, 0x4000)]));
        let all = vec![(0, TO, 0x8000), (0x8000, NOWHERE, 0x4000), (0xC000, TO + 0xC000, 0x4000), (0x1_0000, NOWHERE, 0x4000)];
        assert_eq!(ask(&ours, 0, 0x1_4000), (all, vec![(TO + 0x8000, 99, 0x4000), (TO + 0x1_0000, 99, 0x4000)]));
        for (file, from, bytes) in [
            (&ours, 0, 0x8000),
            (&ours, 0x8000, 0x1000),
            (&ours, 0xC000, 0x4000),
            (&other, 0x8000, 0x4000),
            (&plain, 0x8000, 0x4000),
        ] {
            assert_eq!(ask(file, from, bytes), (vec![(from, TO, bytes)], vec![]));
        }
    }
}
