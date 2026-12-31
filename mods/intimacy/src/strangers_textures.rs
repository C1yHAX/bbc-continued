use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use bbc_runtime::memory;

use crate::strangers::{self, CAPACITY, SLOT_TEX};
use crate::{starter, strangers_reads};

const ICON: u64 = 0x7F76_BAFA_77B6_7264;
const PHOTO_BYTES: usize = 512 * 1024 / 2;
const ICON_BYTES: usize = 128 * 128;
const EMPTY: &[u8; PHOTO_BYTES] = include_bytes!("../assets/strangers/empty-card.bc1");
const APP: &[u8; ICON_BYTES] = include_bytes!("../assets/strangers/app-icon.bc7");
const ICON_SLOT: usize = CAPACITY + 1;
const COUNT: usize = CAPACITY + 2;

struct Picture {
    data: OnceLock<Box<[u8]>>,
    hidden: AtomicBool,
}
impl Picture {
    const fn new() -> Self {
        Self { data: OnceLock::new(), hidden: AtomicBool::new(false) }
    }
    fn bytes(&self) -> Option<&[u8]> {
        if self.hidden.load(Ordering::Acquire) { None } else { self.data.get().map(|d| d.as_ref()) }
    }
}
static PHOTOS: [Picture; CAPACITY] = [const { Picture::new() }; CAPACITY];

fn portrait_path(dir: &Path, slot: usize) -> PathBuf {
    dir.join(format!("portrait-{slot:02}.bc1"))
}

fn read_portrait(path: &Path) -> Option<Box<[u8]>> {
    let mut f = File::open(path).ok()?;
    if f.metadata().ok()?.len() != PHOTO_BYTES as u64 {
        return None;
    }
    let mut data = vec![0; PHOTO_BYTES];
    f.read_exact(&mut data).ok()?;
    Some(data.into_boxed_slice())
}

fn write_portrait(dir: &Path, slot: usize, data: &[u8]) -> io::Result<()> {
    if data.len() != PHOTO_BYTES || slot >= CAPACITY {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("portrait-{slot:02}-{}-{}.tmp", std::process::id(), crate::now_ms()));
    let mut file = File::options().write(true).create_new(true).open(&tmp)?;
    let result = (|| {
        file.write_all(data)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, portrait_path(dir, slot))
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

pub fn load(slot: usize) {
    if let Some(pic) = PHOTOS.get(slot)
        && let Some(data) = read_portrait(&portrait_path(&strangers::dir(), slot))
    {
        let _ = pic.data.set(data);
    }
}

pub fn has_photo(slot: usize) -> bool {
    PHOTOS.get(slot).is_some_and(|p| p.bytes().is_some())
}

pub fn store(slot: usize, data: &[u8]) -> bool {
    let Some(pic) = PHOTOS.get(slot) else { return false };
    if pic.data.get().is_some() {
        return false;
    }
    if let Err(e) = write_portrait(&strangers::dir(), slot, data) {
        tracing::warn!("intimacy/strangers: could not save portrait {slot}: {e}");
        return false;
    }
    if pic.data.set(data.into()).is_err() {
        return false;
    }
    pic.hidden.store(false, Ordering::Release);
    true
}

pub fn clear(slot: usize) -> bool {
    let Some(pic) = PHOTOS.get(slot) else { return false };
    match fs::remove_file(portrait_path(&strangers::dir(), slot)) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return false,
        _ => {}
    }
    pic.hidden.store(true, Ordering::Release);
    true
}

#[derive(Copy, Clone, Default, Debug)]
struct Chunk {
    start: u64,
    /// Its place in the unpacked file.
    unpacked: u64,
    packed: u32,
    padded: u32,
    slot: usize,
}
type Table = [Chunk; COUNT];

fn word(f: &mut File) -> Option<u32> {
    let mut b = [0; 4];
    f.read_exact(&mut b).ok()?;
    Some(u32::from_le_bytes(b))
}

fn index(path: &Path) -> Option<Table> {
    use std::collections::HashMap;
    let mut f = File::open(path).ok()?;
    let length = f.metadata().ok()?.len();
    if word(&mut f)? != u32::from_le_bytes(*b"RDS5") {
        return None;
    }
    let n = word(&mut f)? as usize;
    if !(4..=200000).contains(&n) {
        return None;
    }
    f.seek(SeekFrom::Start(16)).ok()?;
    let etpf = (word(&mut f)? as u64) << 8;
    if etpf < 24 + 8 * n as u64 || etpf >= length {
        return None;
    }
    f.seek(SeekFrom::Start(24)).ok()?;
    let mut bytes = vec![0u8; n * 8];
    f.read_exact(&mut bytes).ok()?;
    let mut chunks = HashMap::new();
    let (mut start, mut v) = (etpf, 0u64);
    let mut encoding = (0u32, 0u32);
    for pair in bytes.chunks_exact(8).take(n - 1) {
        let a = u32::from_le_bytes(pair[..4].try_into().ok()?);
        let b = u32::from_le_bytes(pair[4..].try_into().ok()?);
        let end = ((a & 0x03ff_ffff) as u64) << 8;
        let vend = (((b & 0x000f_ffff) as u64) << 14) + (((a >> 30) as u64) << 12);
        if end <= start || end > length || vend <= v {
            return None;
        }
        if encoding.0 == 8 {
            let padded = u32::try_from(end - start).ok()?;
            let packed = padded.checked_sub(encoding.1)?;
            chunks.insert(v, (vend - v, Chunk { start, unpacked: v, packed, padded, slot: 0 }));
        }
        encoding = ((a >> 26) & 15, b >> 20);
        start = end;
        v = vend;
    }
    if start != length {
        return None;
    }
    f.seek(SeekFrom::Start(etpf)).ok()?;
    if word(&mut f)? != u32::from_le_bytes(*b"ETPF") {
        return None;
    }
    f.seek(SeekFrom::Current(4)).ok()?;
    let count = word(&mut f)? as usize;
    if !(1..=200000).contains(&count) {
        return None;
    }
    f.seek(SeekFrom::Current(4)).ok()?;
    let mut desc = vec![0u8; count * 24];
    f.read_exact(&mut desc).ok()?;
    let (records, hashes) = desc.split_at(count * 16);
    let mut table = [Chunk::default(); COUNT];
    for (entry, hash) in records.chunks_exact(16).zip(hashes.chunks_exact(8)) {
        let key = u64::from_le_bytes(hash.try_into().ok()?);
        let slot = if key == ICON {
            ICON_SLOT
        } else if let Some(i) = SLOT_TEX.iter().position(|&k| k == key) {
            i
        } else {
            continue;
        };
        let d0 = u32::from_le_bytes(entry[..4].try_into().ok()?);
        let d1 = u32::from_le_bytes(entry[4..8].try_into().ok()?);
        let d2 = u32::from_le_bytes(entry[8..12].try_into().ok()?);
        let (size, mut chunk) = *chunks.get(&(((d2 & 0x001f_ffff) as u64) << 12))?;
        let dimensions = ((d0 & 0x3fff) + 1, ((d0 >> 14) & 0x3fff) + 1, d1, size);
        let expected = if slot == ICON_SLOT {
            (128, 128, 0x01200310, ICON_BYTES as u64)
        } else {
            (512, 1024, 0x00200239, PHOTO_BYTES as u64)
        };
        if dimensions != expected || table[slot].start != 0 || chunk.packed == 0 {
            return None;
        }
        chunk.slot = slot;
        table[slot] = chunk;
    }
    table.sort_by_key(|t| t.start);
    if table[0].start == 0 || table.windows(2).any(|w| w[0].start == w[1].start) {
        return None;
    }
    Some(table)
}

fn pixels(slot: usize) -> &'static [u8] {
    if slot == ICON_SLOT {
        return APP;
    }
    PHOTOS.get(slot).and_then(Picture::bytes).unwrap_or(EMPTY)
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Request {
    options: u64,
    destination: usize,
    page_offset: u64,
    destination_size: u32,
    source: usize,
    offset: u64,
    source_size: u32,
    intermediate_size: u32,
    tag: u64,
    name: usize,
}
const _: () = assert!(size_of::<Request>() == 0x48 && std::mem::offset_of!(Request, source) == 0x20);

impl Request {
    /// The same request for uncompressed data at this address.
    fn with(self, data: usize) -> Self {
        Self { options: MEMORY, source: data, offset: 0, source_size: self.destination_size, intermediate_size: 0, ..self }
    }
}

const ZLIB: u64 = 1;
const MEMORY: u64 = 1 << 22;

fn substitute(table: &Table, input: &Request) -> Option<Request> {
    if input.options != ZLIB || input.destination == 0 || input.source == 0 {
        return None;
    }
    let item = table.get(table.binary_search_by_key(&input.offset, |t| t.start).ok()?)?;
    if input.source_size != item.packed && input.source_size != item.padded {
        return None;
    }
    let data = pixels(item.slot);
    if input.destination_size as usize != data.len() {
        return None;
    }
    Some(input.with(data.as_ptr() as usize))
}

const UI_ARCHIVE: &str = r"data\ttdb\ui\ttdb_ui.ttpf";

fn is_ui(path: &str) -> bool {
    let path = path.replace('/', "\\").to_ascii_lowercase();
    let path = path.strip_prefix("g:").unwrap_or(&path).trim_start_matches('\\').trim_start_matches(".\\");
    path == UI_ARCHIVE
}

const FACTORY_IMPORT: usize = 0x06793FB8;
const IMPORT_NAME: usize = 0x06797388;
const IMPORT_THUNK: usize = 0x06792B40;

type Out = *mut usize;
type GetFactory = unsafe extern "system" fn(*const u8, Out) -> i32;
type OpenFile = unsafe extern "system" fn(usize, *const u16, *const u8, Out) -> i32;
type CreateQueue = unsafe extern "system" fn(usize, *const u8, *const u8, Out) -> i32;
type Enqueue = unsafe extern "system" fn(usize, *const Request);

const ENQUEUE: usize = 3;
const OPEN_FILE: usize = 4;
const CREATE_QUEUE: usize = 10;

/// An object's method table and our copy of it.
struct Methods {
    original: usize,
    ours: [usize; 24],
}

impl Methods {
    /// Gives `object` the copy with `changes` in it.
    fn replace(copy: &OnceLock<Self>, object: usize, changes: &[(usize, usize)]) {
        let Some(original) = memory::read::<usize>(object) else { return };
        if copy.get().is_none() {
            let mut ours = std::array::from_fn(|at| memory::read(original + at * 8).unwrap_or(0));
            for &(at, function) in changes {
                if !memory::is_executable(std::mem::replace(&mut ours[at], function)) {
                    return;
                }
            }
            let _ = copy.set(Self { original, ours });
        }
        if let Some(copy) = copy.get().filter(|copy| copy.original == original) {
            let _ = unsafe { memory::patch(object, &(copy.ours.as_ptr() as usize).to_le_bytes()) };
        }
    }

    /// `T` must be the type of the method at this place.
    unsafe fn original<T: Copy>(copy: &OnceLock<Self>, at: usize) -> T {
        const { assert!(size_of::<T>() == size_of::<usize>()) };
        unsafe { ((copy.get().unwrap().original + at * 8) as *const T).read() }
    }
}

static READY: AtomicBool = AtomicBool::new(false);
static GET_FACTORY: AtomicUsize = AtomicUsize::new(0);
static FACTORY: OnceLock<Methods> = OnceLock::new();
static QUEUE: OnceLock<Methods> = OnceLock::new();
static TABLE: OnceLock<Table> = OnceLock::new();
static ARCHIVE: OnceLock<PathBuf> = OnceLock::new();
static OPEN_ARCHIVES: Mutex<Vec<usize>> = Mutex::new(Vec::new());

pub fn ready() -> bool {
    READY.load(Ordering::Acquire)
}

pub fn uses_direct_storage() -> bool {
    GET_FACTORY.load(Ordering::Acquire) != 0
}

pub fn install(base: usize) {
    match try_install(base) {
        Ok(()) => READY.store(true, Ordering::Release),
        Err(reason) => tracing::warn!("intimacy: phone pictures stay as they are: {reason}"),
    }
}

fn try_install(base: usize) -> Result<(), String> {
    let archives = starter::games(base).into_iter().filter_map(|game| std::path::absolute(game.join(UI_ARCHIVE)).ok());
    if let Some(archive) = archives.into_iter().find(|file| file.is_file())
        && !learn(&archive)
    {
        return Err(format!("unknown layout of {}", archive.display()));
    }
    if strangers_reads::is_replaced(base) {
        let table = TABLE.get().ok_or("the archive with the pictures was not found")?;
        let block = |chunk: &Chunk| strangers_reads::Block { stored: chunk.start, unpacked: chunk.unpacked, picture: chunk.slot };
        let mut blocks: Vec<_> = table.iter().map(block).collect();
        blocks.sort_by_key(|block| block.unpacked);
        return strangers_reads::install(base, strangers_reads::Pictures { blocks, pixels, enabled: strangers::enabled });
    }
    let is_import = memory::read(base + IMPORT_THUNK) == Some(IMPORT_NAME - 2)
        && memory::starts_with(base + IMPORT_NAME, b"DStorageGetFactory\0");
    let function = memory::read::<usize>(base + FACTORY_IMPORT).filter(|function| is_import && memory::is_executable(*function));
    let function = function.ok_or("the game loads its files in another way")?;
    GET_FACTORY.store(function, Ordering::Release);
    unsafe { memory::patch(base + FACTORY_IMPORT, &(get_factory as *const () as usize).to_le_bytes()) }
}

/// Reads where the pictures are in `archive`.
fn learn(archive: &Path) -> bool {
    index(archive).is_some_and(|table| TABLE.set(table).is_ok() && ARCHIVE.set(archive.into()).is_ok())
}

unsafe extern "system" fn get_factory(iid: *const u8, out: Out) -> i32 {
    let get: GetFactory = unsafe { std::mem::transmute(GET_FACTORY.load(Ordering::Acquire)) };
    let result = unsafe { get(iid, out) };
    if result >= 0 && !out.is_null() {
        let changes = [(OPEN_FILE, open_file as *const () as usize), (CREATE_QUEUE, create_queue as *const () as usize)];
        Methods::replace(&FACTORY, unsafe { *out }, &changes);
    }
    result
}

unsafe extern "system" fn open_file(this: usize, path: *const u16, iid: *const u8, out: Out) -> i32 {
    let open: OpenFile = unsafe { Methods::original(&FACTORY, OPEN_FILE) };
    let result = unsafe { open(this, path, iid, out) };
    if result < 0 || out.is_null() || path.is_null() {
        return result;
    }
    let length = (0..32768).find(|at| unsafe { *path.add(*at) } == 0).unwrap_or(0);
    let name = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(path, length) });
    let file = unsafe { *out };
    crate::texture_stream::opened(file, &name);
    let mut open = OPEN_ARCHIVES.lock().unwrap_or_else(|e| e.into_inner());
    open.retain(|other| *other != file);
    let real = Path::new(name.trim_start_matches(r"\\?\"));
    if TABLE.get().is_none() && real.ends_with(UI_ARCHIVE) {
        learn(real);
    }
    if is_ui(&name) || ARCHIVE.get().is_some_and(|archive| archive.as_os_str().eq_ignore_ascii_case(real)) {
        open.push(file);
    }
    result
}

unsafe extern "system" fn create_queue(this: usize, description: *const u8, iid: *const u8, out: Out) -> i32 {
    const FROM_FILES: u64 = 0;
    let create: CreateQueue = unsafe { Methods::original(&FACTORY, CREATE_QUEUE) };
    let result = unsafe { create(this, description, iid, out) };
    let kind = (!description.is_null()).then(|| unsafe { description.cast::<u64>().read_unaligned() });
    if result >= 0 && !out.is_null() && kind == Some(FROM_FILES) {
        Methods::replace(&QUEUE, unsafe { *out }, &[(ENQUEUE, enqueue_request as *const () as usize)]);
    }
    result
}

unsafe extern "system" fn enqueue_request(this: usize, request: *const Request) {
    let enqueue: Enqueue = unsafe { Methods::original(&QUEUE, ENQUEUE) };
    let ours = unsafe { request.as_ref() }.and_then(|wanted| from_other_mod(wanted).or_else(|| portrait(wanted)));
    unsafe { enqueue(this, ours.as_ref().map_or(request, |ours| ours)) };
}

fn from_other_mod(wanted: &Request) -> Option<Request> {
    let Request { source, options, offset, source_size, destination_size, .. } = *wanted;
    let picture = crate::texture_stream::lookup(source, options, offset, source_size, destination_size)?;
    (wanted.destination != 0).then(|| wanted.with(picture))
}

fn portrait(wanted: &Request) -> Option<Request> {
    let is_picture = matches!(wanted.destination_size as usize, PHOTO_BYTES | ICON_BYTES);
    if wanted.options != ZLIB || !is_picture || !strangers::enabled() {
        return None;
    }
    OPEN_ARCHIVES.lock().ok()?.contains(&wanted.source).then_some(())?;
    substitute(TABLE.get()?, wanted)
}

#[cfg(test)]
mod tests {
    use super::*;

    static CALLS: AtomicUsize = AtomicUsize::new(0);

    extern "system" fn method(this: usize) {
        CALLS.fetch_add(this, Ordering::Relaxed);
    }

    #[test]
    fn objects_get_the_changed_table_and_keep_the_rest() {
        type Method = extern "system" fn(usize);
        static COPY: OnceLock<Methods> = OnceLock::new();
        let table: [usize; 24] = [method as *const () as usize; 24];
        let (object, other) = ([table.as_ptr() as usize, 7], [table.as_ptr() as usize, 8]);
        for object in [&object, &other] {
            Methods::replace(&COPY, object.as_ptr() as usize, &[(2, 77)]);
            let ours: [usize; 24] = memory::read(memory::read(object.as_ptr() as usize).unwrap()).unwrap();
            assert_eq!((ours[1], ours[2], ours[23]), (table[1], 77, table[23]));
        }
        let original: Method = unsafe { Methods::original(&COPY, 2) };
        original(5);
        assert_eq!(CALLS.load(Ordering::Relaxed), 5);
        static BROKEN: OnceLock<Methods> = OnceLock::new();
        let data = [[1usize; 24]; 1];
        let broken = [data.as_ptr() as usize];
        Methods::replace(&BROKEN, broken.as_ptr() as usize, &[(2, 77)]);
        assert!(BROKEN.get().is_none() && broken[0] == data.as_ptr() as usize);
    }

    #[test]
    fn restrict_to_ui_archive() {
        assert!(is_ui(r"G:\.\data\ttdb\ui\ttdb_ui.ttpf"));
        assert!(is_ui(r"G:/DATA/TTDB/UI/TTDB_UI.TTPF"));
        for other in
            [r"T:\data\ttdb\ui\ttdb_ui.ttpf", r"G:\pack\data\ttdb\ui\ttdb_ui.ttpf", r"G:\data\ttdb\ui\ttdb_ui.ttpf.bbc-orig"]
        {
            assert!(!is_ui(other));
        }
    }

    fn request(c: Chunk) -> Request {
        Request {
            source: 1,
            destination: 1,
            page_offset: 0,
            destination_size: pixels(c.slot).len() as u32,
            options: ZLIB,
            offset: c.start,
            source_size: c.packed,
            intermediate_size: 0,
            tag: 111,
            name: 0,
        }
    }

    #[test]
    fn queued_requests_keep_destination_tag_and_exact_bounds() {
        let t = std::array::from_fn(|slot| Chunk { start: 256 * (slot + 1) as u64, unpacked: 0, packed: 175, padded: 256, slot });
        for item in t {
            let r = request(item);
            let s = substitute(&t, &r).unwrap();
            assert_eq!(
                (s.options, s.destination, s.source_size, s.offset, s.tag),
                (MEMORY, r.destination, r.destination_size, 0, r.tag)
            );
            assert_eq!(s.source, pixels(item.slot).as_ptr() as usize);
            for invalid in [
                Request { options: MEMORY, ..r },
                Request { offset: r.offset + 1, ..r },
                Request { source_size: r.source_size - 1, ..r },
                Request { destination_size: r.destination_size - 1, ..r },
                Request { destination: 0, ..r },
                Request { source: 0, ..r },
            ] {
                assert!(substitute(&t, &invalid).is_none())
            }
        }
    }

    #[test]
    fn per_contact_portrait_is_atomic_and_reloads() {
        let d = std::env::temp_dir().join(format!("bbc-art-{}-{}", std::process::id(), crate::now_ms()));
        let bytes = vec![101u8; PHOTO_BYTES];
        let path = portrait_path(&d, 0);
        write_portrait(&d, 0, &bytes).unwrap();
        assert!(write_portrait(&d, 0, &bytes[1..]).is_err());
        assert!(write_portrait(&d, CAPACITY, &bytes).is_err());
        assert_eq!(read_portrait(&path).unwrap().as_ref(), bytes.as_slice());
        let pic = Picture::new();
        pic.data.set(read_portrait(&path).unwrap()).unwrap();
        let queued = pic.bytes().unwrap();
        pic.hidden.store(true, Ordering::Release);
        assert!(pic.bytes().is_none());
        assert_eq!(queued, bytes);
        fs::remove_file(path).unwrap();
        fs::remove_dir(d).unwrap();
    }

    #[test]
    #[ignore = "requires a local game directory, read-only"]
    fn original_and_patched_layouts() {
        let game = PathBuf::from(std::env::var_os("BBC_TEST_GAME").unwrap());
        for name in ["ttdb_ui.ttpf", "ttdb_ui.ttpf.bbc-orig"] {
            let path = game.join("data/ttdb/ui").join(name);
            let table = index(&path).expect("read UI table");
            let mut found = [false; COUNT];
            for c in table {
                assert!(!found[c.slot]);
                found[c.slot] = true;
                let s = substitute(&table, &request(c)).unwrap();
                assert_eq!(s.source_size as usize, if c.slot == ICON_SLOT { ICON_BYTES } else { PHOTO_BYTES });
            }
            assert!(found.into_iter().all(|f| f));
        }
    }
}
