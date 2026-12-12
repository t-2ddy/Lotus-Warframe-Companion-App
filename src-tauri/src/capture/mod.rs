//! Capture: find the inventory JSON in the game's memory and copy it out (read-only).
//!
//! The game receives its inventory from `inventory.php` as one large UTF-8 JSON document and
//! holds the text only briefly after `OnInventoryResults` appears in EE.log. We search memory
//! for the document's opening bytes, cut out the object, and keep the newest copy that parses.

mod json;
#[cfg(windows)]
mod process;
mod source;

use memchr::memmem::Finder;

pub use json::{object_end, ObjectEnd};
#[cfg(windows)]
pub use process::{find_pid, ProcessSource, Scope, GAME_EXE};
pub use source::{FileSource, MemorySource, Region, SliceSource};

/// The inventory document starts with these bytes (confirmed in Phase 1).
pub const SIGNATURE: &[u8] = br#"{"SubscribedToEmails":"#;
/// Keys a real inventory must contain; rules out other objects that share the opening.
const REQUIRED_KEYS: [&[u8]; 2] = [br#""MiscItems":"#, br#""XPInfo":"#];
/// Fallback search for accounts whose inventory doesn't open with `SubscribedToEmails`: the
/// server keeps an account's fields in the order they were added, so the first key varies.
/// Every inventory has this key; the scan steps back from it to the start of the document.
const ANCHOR: &[u8] = br#""XPInfo":"#;
/// How far back from the anchor the document's opening brace may be.
const MAX_LOOKBACK: usize = 8 * 1024 * 1024;
/// Possible openings tried per anchor before giving up on it.
const MAX_STARTS_PER_ANCHOR: usize = 8;
/// A real inventory is around 1 MB; anything this small is something else.
const MIN_DOC: usize = 64 * 1024;
/// Stop following a candidate past this size.
const MAX_DOC: usize = 32 * 1024 * 1024;
/// How much memory to read per search step.
const CHUNK: usize = 4 * 1024 * 1024;
/// First read size when following a candidate; doubled until the object closes.
const FIRST_READ: usize = 1024 * 1024;

/// A copy of the inventory JSON taken from memory.
#[derive(Debug, Clone)]
pub struct Snapshot {
    /// Where it was found (an address in the game, or a file offset for dumps).
    pub address: u64,
    pub bytes: Vec<u8>,
}

/// A candidate that started with the signature but wasn't accepted.
#[derive(Debug, Clone)]
pub struct Rejection {
    pub address: u64,
    pub reason: String,
    /// The bytes read for this candidate (up to the point it was rejected), for inspection.
    pub sample: Vec<u8>,
}

/// Rejections kept per scan; enough to diagnose without holding lots of memory.
const MAX_REJECTIONS: usize = 4;

/// What the scan looked at, for diagnostics.
#[derive(Debug, Default, Clone)]
pub struct ScanStats {
    pub regions: usize,
    pub bytes_scanned: u64,
    pub candidates: usize,
    /// Places the fallback key (`"XPInfo":`) was seen, whether or not a document was found around it.
    pub anchors: usize,
    pub rejections: Vec<Rejection>,
}

/// Scans every region and returns the best inventory copy found, if any.
pub fn find_inventory(src: &dyn MemorySource) -> (Option<Snapshot>, ScanStats) {
    let finder = Finder::new(SIGNATURE);
    let anchor_finder = Finder::new(ANCHOR);
    let overlap = SIGNATURE.len().max(ANCHOR.len()) - 1;
    let mut stats = ScanStats::default();
    let mut best: Option<Snapshot> = None;
    let mut buf = vec![0u8; CHUNK];
    // Starts already followed, and the spans of accepted copies (an anchor inside one needs no work).
    let mut tried = std::collections::HashSet::new();
    let mut found: Vec<(u64, u64)> = Vec::new();
    // Older inventories can still be in memory next to the fresh one, and a newer inventory can be
    // smaller (a riven traded away), so the newest sync wins; size only breaks ties.
    let rank = |s: &Snapshot| (sync_stamp(&s.bytes), s.bytes.len());
    let keep = |snap: Snapshot, best: &mut Option<Snapshot>, found: &mut Vec<(u64, u64)>| {
        found.push((snap.address, snap.address + snap.bytes.len() as u64));
        if best.as_ref().map_or(true, |b| rank(&snap) > rank(b)) {
            *best = Some(snap);
        }
    };

    for region in src.regions() {
        stats.regions += 1;
        let mut pos = region.base;
        while pos < region.end() {
            let want = CHUNK.min((region.end() - pos) as usize);
            let got = src.read(pos, &mut buf[..want]);
            if got == 0 {
                // Unreadable page range: skip this chunk and keep going.
                pos += want as u64;
                continue;
            }
            stats.bytes_scanned += got as u64;
            for hit in finder.find_iter(&buf[..got]) {
                let addr = pos + hit as u64;
                if !tried.insert(addr) {
                    continue;
                }
                stats.candidates += 1;
                match follow_candidate(src, addr) {
                    Ok(bytes) => keep(Snapshot { address: addr, bytes }, &mut best, &mut found),
                    Err((reason, sample)) => {
                        if stats.rejections.len() < MAX_REJECTIONS {
                            stats.rejections.push(Rejection { address: addr, reason, sample });
                        }
                    }
                }
            }
            for hit in anchor_finder.find_iter(&buf[..got]) {
                let anchor = pos + hit as u64;
                if !tried.insert(anchor) {
                    continue; // seen again in the overlap between chunks
                }
                stats.anchors += 1;
                if found.iter().any(|&(s, e)| s < anchor && anchor < e) {
                    continue;
                }
                for start in openings_before(src, anchor) {
                    if !tried.insert(start) {
                        continue;
                    }
                    stats.candidates += 1;
                    match follow_candidate(src, start) {
                        // The object has to contain the anchor, or it's some smaller object before it.
                        Ok(bytes) if start + bytes.len() as u64 > anchor => {
                            keep(Snapshot { address: start, bytes }, &mut best, &mut found);
                            break;
                        }
                        Ok(_) => {}
                        Err((reason, sample)) => {
                            if stats.rejections.len() < MAX_REJECTIONS {
                                stats.rejections.push(Rejection { address: start, reason, sample });
                            }
                        }
                    }
                }
            }
            if got < want || pos + got as u64 >= region.end() {
                pos += got.max(1) as u64;
            } else {
                // Step back a little so a signature split across two chunks is still found.
                pos += (got - overlap) as u64;
            }
        }
    }
    (best, stats)
}

/// Where the inventory holding the anchor at `anchor` may begin, nearest first.
///
/// Inside JSON an object that opens `{"` always follows `[`, `,`, `:` or whitespace (in a string a
/// quote would be escaped). A `{"` after anything else, or right after unreadable memory, can only be
/// the start of a document, so those are the only places tried.
fn openings_before(src: &dyn MemorySource, anchor: u64) -> Vec<u64> {
    const STEP: usize = 64 * 1024;
    let floor = anchor.saturating_sub(MAX_LOOKBACK as u64);
    let inside_json = |b: u8| matches!(b, b'[' | b',' | b':' | b' ' | b'\t' | b'\r' | b'\n');
    let mut starts = Vec::new();
    // First byte of the chunk above the current one, and a `{"` at that chunk's very first byte
    // (its preceding byte is the last byte of the current chunk).
    let mut above: Option<u8> = None;
    let mut pending: Option<u64> = None;
    let mut end = anchor;
    while end > floor && starts.len() < MAX_STARTS_PER_ANCHOR {
        let want = STEP.min((end - floor) as usize);
        let (data, complete) = read_back(src, end, want);
        let begin = end - data.len() as u64;
        if let Some(at) = pending.take() {
            if data.last().map_or(true, |&b| !inside_json(b)) {
                starts.push(at);
            }
        }
        for i in (0..data.len()).rev() {
            if data[i] != b'{' || data.get(i + 1).copied().or(above) != Some(b'"') {
                continue;
            }
            match i.checked_sub(1).map(|p| data[p]) {
                Some(prev) if inside_json(prev) => {}
                Some(_) => starts.push(begin + i as u64),
                None => pending = Some(begin + i as u64),
            }
            if starts.len() >= MAX_STARTS_PER_ANCHOR {
                return starts;
            }
        }
        above = data.first().copied();
        if !complete || data.is_empty() {
            break;
        }
        end = begin;
    }
    // Memory before it is unreadable or out of range: nothing can precede it.
    starts.extend(pending);
    starts
}

/// The readable bytes just before `end`, up to `want` of them. Also says whether all `want` were read.
/// A read touching an unreadable page fails as a whole, so on failure this goes back page by page.
fn read_back(src: &dyn MemorySource, end: u64, want: usize) -> (Vec<u8>, bool) {
    let mut buf = vec![0u8; want];
    if src.read(end - want as u64, &mut buf) == want {
        return (buf, true);
    }
    let mut kept = 0usize; // bytes kept at the end of buf
    while kept < want {
        let at = end - kept as u64;
        let n = match (at % PAGE) as usize {
            0 => PAGE as usize,
            r => r,
        }
        .min(want - kept);
        let from = want - kept - n;
        if src.read(at - n as u64, &mut buf[from..from + n]) < n {
            break;
        }
        kept += n;
    }
    (buf.split_off(want - kept), false)
}

/// Reads forward from a signature hit until the object closes, then checks that it's an inventory.
/// On rejection returns the reason and the bytes that were read.
///
/// Reading continues past the end of the region the hit was found in: a copy can start near the
/// end of one Windows memory region and carry on into the next (confirmed in Phase 2). It stops
/// only when the object closes, the memory becomes unreadable, or the size cap is reached.
fn follow_candidate(src: &dyn MemorySource, addr: u64) -> Result<Vec<u8>, (String, Vec<u8>)> {
    let mut buf = Vec::new();
    let mut step = FIRST_READ;
    loop {
        let want = step.min(MAX_DOC - buf.len());
        let more = read_more(src, addr, &mut buf, want);
        match object_end(&buf) {
            ObjectEnd::Complete(end) => {
                buf.truncate(end);
                return match check_inventory(&buf) {
                    Ok(()) => Ok(buf),
                    Err(reason) => Err((reason, buf)),
                };
            }
            ObjectEnd::Invalid(at) => {
                let byte = buf.get(at).copied().unwrap_or(0);
                return Err((format!("not clean JSON at byte {at} (0x{byte:02x})"), buf));
            }
            ObjectEnd::Incomplete if buf.len() >= MAX_DOC => {
                return Err((format!("unclosed after {} bytes (size cap)", buf.len()), buf));
            }
            ObjectEnd::Incomplete if !more => {
                return Err((format!("unclosed after {} bytes (memory after it is unreadable)", buf.len()), buf));
            }
            ObjectEnd::Incomplete => step *= 2,
        }
    }
}

/// Size of a memory page; used to find exactly where readable memory stops.
const PAGE: u64 = 4096;

/// Appends up to `want` bytes read from `addr + buf.len()`. Returns false if memory ran out.
///
/// A single large read fails as a whole if any page in it is unreadable, so on a short read
/// this falls back to reading page by page to keep everything up to the first bad page.
fn read_more(src: &dyn MemorySource, addr: u64, buf: &mut Vec<u8>, want: usize) -> bool {
    if want == 0 {
        return false;
    }
    let start = buf.len();
    buf.resize(start + want, 0);
    let got = src.read(addr + start as u64, &mut buf[start..]);
    if got == want {
        return true;
    }
    let mut filled = start + got;
    while filled < start + want {
        let at = addr + filled as u64;
        let page_left = (PAGE - at % PAGE) as usize;
        let n = page_left.min(start + want - filled);
        let read = src.read(at, &mut buf[filled..filled + n]);
        filled += read;
        if read < n {
            break;
        }
    }
    buf.truncate(filled);
    filled == start + want
}

/// The inventory's `LastInventorySync` ObjectId (24 hex digits, the first 8 a Unix time in
/// seconds), so comparing two of them as text orders the copies by when the server sent them.
pub fn sync_stamp(doc: &[u8]) -> Option<String> {
    const KEY: &[u8] = br#""LastInventorySync":{"$oid":""#;
    let at = memchr::memmem::find(doc, KEY)? + KEY.len();
    let id = doc.get(at..at + 24)?;
    id.iter().all(u8::is_ascii_hexdigit).then(|| String::from_utf8_lossy(id).to_ascii_lowercase())
}

fn check_inventory(doc: &[u8]) -> Result<(), String> {
    if doc.len() < MIN_DOC {
        return Err(format!("too small ({} bytes)", doc.len()));
    }
    for key in REQUIRED_KEYS {
        if memchr::memmem::find(doc, key).is_none() {
            return Err(format!("missing key {}", String::from_utf8_lossy(key)));
        }
    }
    serde_json::from_slice::<serde::de::IgnoredAny>(doc).map_err(|e| format!("JSON parse error: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fake inventory big enough to pass the size check.
    fn fake_inventory(credits: u32) -> Vec<u8> {
        let items: Vec<String> = (0..4000)
            .map(|i| format!(r#"{{"ItemCount":{i},"ItemType":"/Lotus/Types/Items/MiscItems/Test{i}"}}"#))
            .collect();
        format!(
            r#"{{"SubscribedToEmails":0,"RegularCredits":{credits},"MiscItems":[{}],"XPInfo":[]}}"#,
            items.join(",")
        )
        .into_bytes()
    }

    fn surround(parts: &[&[u8]]) -> Vec<u8> {
        let mut mem = vec![0xCDu8; 10_000];
        for p in parts {
            mem.extend_from_slice(p);
            mem.extend(std::iter::repeat(0u8).take(3_000_000));
        }
        mem
    }

    #[test]
    fn finds_inventory_among_garbage() {
        let inv = fake_inventory(42);
        let mem = surround(&[b"junk {\"SubscribedToEmails\":1, not json", &inv]);
        let (snap, stats) = find_inventory(&SliceSource(mem));
        let snap = snap.expect("inventory should be found");
        assert_eq!(snap.bytes, inv);
        assert_eq!(stats.candidates, 2);
    }

    #[test]
    fn rejects_overwritten_copy_and_keeps_good_one() {
        let good = fake_inventory(7);
        let mut broken = fake_inventory(8);
        let mid = broken.len() / 2;
        broken[mid..mid + 16].copy_from_slice(&[0u8; 16]);
        let mem = surround(&[&broken, &good]);
        let (snap, _) = find_inventory(&SliceSource(mem));
        assert_eq!(snap.unwrap().bytes, good);
    }

    fn synced_inventory(credits: u32, sync: &str, extra_items: usize) -> Vec<u8> {
        let items: Vec<String> = (0..4000 + extra_items)
            .map(|i| format!(r#"{{"ItemCount":{i},"ItemType":"/Lotus/Types/Items/MiscItems/Test{i}"}}"#))
            .collect();
        format!(
            r#"{{"SubscribedToEmails":0,"RegularCredits":{credits},"MiscItems":[{}],"LastInventorySync":{{"$oid":"{sync}"}},"XPInfo":[]}}"#,
            items.join(",")
        )
        .into_bytes()
    }

    #[test]
    fn keeps_newest_copy_even_when_smaller() {
        // An hour-old copy (bigger: it still had a riven) and the fresh one, in either order.
        let old = synced_inventory(1, "6b1cd5ba6978940ae1081ce2", 50);
        let new = synced_inventory(2, "6b1ceb106978940ae1081d07", 0);
        for mem in [surround(&[&old, &new]), surround(&[&new, &old])] {
            let (snap, _) = find_inventory(&SliceSource(mem));
            assert_eq!(snap.unwrap().bytes, new);
        }
        assert_eq!(sync_stamp(&new).as_deref(), Some("6b1ceb106978940ae1081d07"));
        assert_eq!(sync_stamp(&fake_inventory(1)), None);
    }

    #[test]
    fn finds_signature_split_across_chunks() {
        let inv = fake_inventory(1);
        let mut mem = vec![b' '; CHUNK - 5];
        mem.extend_from_slice(&inv);
        mem.extend_from_slice(&[0u8; 100]);
        let (snap, _) = find_inventory(&SliceSource(mem));
        assert_eq!(snap.unwrap().address, (CHUNK - 5) as u64);
    }

    /// Memory split into regions at given offsets, with an optional unreadable range.
    struct SplitSource {
        mem: Vec<u8>,
        splits: Vec<usize>,
        unreadable: Option<std::ops::Range<usize>>,
    }

    impl MemorySource for SplitSource {
        fn regions(&self) -> Vec<Region> {
            let mut edges = vec![0];
            edges.extend(&self.splits);
            edges.push(self.mem.len());
            edges
                .windows(2)
                .map(|w| Region { base: w[0] as u64, size: w[1] - w[0] })
                .filter(|r| self.unreadable.as_ref().map_or(true, |u| !u.contains(&(r.base as usize))))
                .collect()
        }

        fn read(&self, addr: u64, buf: &mut [u8]) -> usize {
            let start = addr as usize;
            let end = (start + buf.len()).min(self.mem.len());
            // Like ReadProcessMemory: a read touching an unreadable page fails as a whole.
            if let Some(u) = &self.unreadable {
                if start < u.end && end > u.start {
                    return 0;
                }
            }
            if start >= end {
                return 0;
            }
            buf[..end - start].copy_from_slice(&self.mem[start..end]);
            end - start
        }
    }

    #[test]
    fn follows_inventory_across_region_boundary() {
        // Phase 2: real copies started near the end of one region and carried on into the next.
        let inv = fake_inventory(3);
        let start = 100_000;
        let mut mem = vec![0u8; start];
        mem.extend_from_slice(&inv);
        mem.extend_from_slice(&[0u8; 50_000]);
        let source = SplitSource { mem, splits: vec![start + 65_088], unreadable: None };
        let (snap, _) = find_inventory(&source);
        assert_eq!(snap.expect("should read across the boundary").bytes, inv);
    }

    #[test]
    fn rejects_copy_cut_off_by_unreadable_memory() {
        let inv = fake_inventory(4);
        let start = 8192;
        let mut mem = vec![0u8; start];
        mem.extend_from_slice(&inv);
        let cut = start + 20 * 4096;
        let len = mem.len();
        let source = SplitSource { mem, splits: vec![cut], unreadable: Some(cut..len) };
        let (snap, stats) = find_inventory(&source);
        assert!(snap.is_none());
        let r = &stats.rejections[0];
        assert!(r.reason.contains("unreadable"), "{}", r.reason);
        assert_eq!(r.sample.len(), cut - start, "keeps everything up to the first bad page");
    }

    /// Like `fake_inventory`, but the first key isn't `SubscribedToEmails` (field order varies per account).
    fn reordered_inventory(credits: u32) -> Vec<u8> {
        let items: Vec<String> = (0..4000)
            .map(|i| format!(r#"{{"ItemCount":{i},"ItemType":"/Lotus/Types/Items/MiscItems/Test{i}"}}"#))
            .collect();
        format!(
            r#"{{"Created":{{"$date":{{"$numberLong":"1400000000000"}}}},"Upgrades":[{{"UpgradeFingerprint":"{{\"compat\":\"x\"}}"}}],"MiscItems":[{}],"XPInfo":[{{"ItemType":"/A","XP":1}}],"RegularCredits":{credits},"SubscribedToEmails":1}}"#,
            items.join(",")
        )
        .into_bytes()
    }

    #[test]
    fn finds_inventory_with_other_first_key() {
        let inv = reordered_inventory(5);
        assert!(memchr::memmem::find(&inv, SIGNATURE).is_none());
        // Junk with printable bytes right before the opening brace, as in a real heap.
        let mut lead = b"junk {\"XPInfo\":[1], not json \x01\x02A".to_vec();
        lead.extend_from_slice(&inv);
        let mem = surround(&[&lead]);
        let (snap, stats) = find_inventory(&SliceSource(mem));
        assert_eq!(snap.expect("found from the XPInfo key").bytes, inv);
        assert_eq!(stats.anchors, 2);
    }

    #[test]
    fn finds_inventory_without_subscribed_field() {
        // Accounts made through Steam may not have `SubscribedToEmails` anywhere.
        let with = reordered_inventory(2);
        let inv = String::from_utf8(with).unwrap().replace(r#","SubscribedToEmails":1"#, "").into_bytes();
        assert!(memchr::memmem::find(&inv, b"SubscribedToEmails").is_none());
        let mut lead = b"\x07".to_vec();
        lead.extend_from_slice(&inv);
        let (snap, _) = find_inventory(&SliceSource(surround(&[&lead])));
        assert_eq!(snap.expect("found").bytes, inv);
    }

    #[test]
    fn finds_reordered_inventory_at_start_of_readable_memory() {
        // The opening brace is the very first readable byte: nothing before it to check.
        let inv = reordered_inventory(6);
        let mut mem = vec![0u8; 4096];
        mem.extend_from_slice(&inv);
        mem.extend_from_slice(&[0u8; 4096]);
        let source = SplitSource { mem, splits: vec![4096], unreadable: Some(0..4096) };
        let (snap, _) = find_inventory(&source);
        assert_eq!(snap.expect("found").address, 4096);
    }

    #[test]
    fn steps_back_across_region_boundary_to_the_start() {
        // The XPInfo key sits in a later region than the opening brace.
        let inv = reordered_inventory(9);
        let start = 70_001;
        let mut mem = vec![0u8; start];
        mem.extend_from_slice(&inv);
        mem.extend_from_slice(&[0u8; 10_000]);
        let source = SplitSource { mem, splits: vec![start + 1000, start + 150_000], unreadable: None };
        let (snap, _) = find_inventory(&source);
        let snap = snap.expect("found");
        assert_eq!((snap.address, snap.bytes), (start as u64, inv));
    }

    #[test]
    fn nothing_found_in_plain_memory() {
        let (snap, _) = find_inventory(&SliceSource(vec![0u8; 5_000_000]));
        assert!(snap.is_none());
    }

    /// Uses the real Phase 1 sample when it exists (it's gitignored, so it may not).
    #[test]
    fn finds_real_fixture() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/inventory_sample.json");
        let Ok(inv) = std::fs::read(&path) else {
            eprintln!("skipping: {} not found", path.display());
            return;
        };
        let mem = surround(&[&inv[..inv.len() / 3], &inv]);
        let (snap, _) = find_inventory(&SliceSource(mem));
        assert_eq!(snap.unwrap().bytes, inv);
    }
}
