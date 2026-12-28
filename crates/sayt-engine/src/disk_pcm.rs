//! Bounded random-access PCM cache for long local files.
//! File access and cache filling occur on a worker, never in the callback.

use std::{
    fs::{self, File, OpenOptions},
    io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use crate::{
    decode_progress::DecodeProgress,
    decoder::{StereoFrame, WAVEFORM_BINS},
};

const BLOCK_FRAMES: usize = 4096;
const CACHE_BLOCKS: usize = 16;
const PREFETCH_BLOCKS: u64 = 6;
const MAX_PCM_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const FRAME_BYTES: usize = 8;
static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
struct CacheBlock {
    version: AtomicU64,
    index: AtomicU64,
    frames: Box<[AtomicU64]>,
}

impl CacheBlock {
    fn new() -> Self {
        Self {
            version: AtomicU64::new(0),
            index: AtomicU64::new(u64::MAX),
            frames: (0..BLOCK_FRAMES).map(|_| AtomicU64::new(0)).collect(),
        }
    }

    fn read(&self, block: u64, offset: usize) -> Option<StereoFrame> {
        let version = self.version.load(Ordering::SeqCst);
        if version & 1 != 0 || self.index.load(Ordering::SeqCst) != block {
            return None;
        }
        let packed = self.frames[offset].load(Ordering::SeqCst);
        if self.version.load(Ordering::SeqCst) != version {
            return None;
        }
        Some(StereoFrame {
            left: f32::from_bits(packed as u32),
            right: f32::from_bits((packed >> 32) as u32),
        })
    }
}

#[derive(Debug)]
struct Cache {
    blocks: Vec<CacheBlock>,
    requested: AtomicU64,
    stopped: AtomicBool,
    failed: AtomicBool,
}

impl Cache {
    fn fill(&self, file: &mut File, block: u64, frame_count: u64) -> std::io::Result<()> {
        let slot = &self.blocks[block as usize % CACHE_BLOCKS];
        if slot.index.load(Ordering::SeqCst) == block {
            return Ok(());
        }
        let start = block * BLOCK_FRAMES as u64;
        if start >= frame_count {
            return Ok(());
        }
        let count = (frame_count - start).min(BLOCK_FRAMES as u64) as usize;
        let mut bytes = [0_u8; BLOCK_FRAMES * FRAME_BYTES];
        file.seek(SeekFrom::Start(start * FRAME_BYTES as u64))?;
        file.read_exact(&mut bytes[..count * FRAME_BYTES])?;
        slot.version.fetch_add(1, Ordering::SeqCst);
        for (frame, bytes) in slot
            .frames
            .iter()
            .zip(bytes[..count * FRAME_BYTES].as_chunks::<FRAME_BYTES>().0)
        {
            frame.store(u64::from_le_bytes(*bytes), Ordering::SeqCst);
        }
        slot.index.store(block, Ordering::SeqCst);
        slot.version.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn prefetch(&self, file: &mut File, center: u64, count: u64) -> std::io::Result<()> {
        self.fill(file, center, count)?;
        for distance in 1..=PREFETCH_BLOCKS {
            self.fill(file, center.saturating_add(distance), count)?;
            self.fill(file, center.saturating_sub(distance), count)?;
        }
        Ok(())
    }
}

#[derive(Debug)]
pub(crate) struct DiskPcm {
    path: PathBuf,
    frame_count: u64,
    cache: Arc<Cache>,
    worker: Option<JoinHandle<()>>,
}

impl DiskPcm {
    pub(crate) fn len(&self) -> u64 {
        self.frame_count
    }

    pub(crate) fn frame(&self, index: u64) -> Option<StereoFrame> {
        if index >= self.frame_count || self.cache.failed.load(Ordering::Acquire) {
            return None;
        }
        let block = index / BLOCK_FRAMES as u64;
        if self.cache.requested.load(Ordering::Relaxed) != block {
            self.cache.requested.store(block, Ordering::Release);
        }
        self.cache.blocks[block as usize % CACHE_BLOCKS].read(block, index as usize % BLOCK_FRAMES)
    }

    pub(crate) fn failed(&self) -> bool {
        self.cache.failed.load(Ordering::Acquire)
    }
}

impl Drop for DiskPcm {
    fn drop(&mut self) {
        self.cache.stopped.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        let _ = fs::remove_file(&self.path);
    }
}

/// Owns the temporary file until it is transferred to a cache or an error occurs.
pub(crate) struct PcmSpool {
    path: Option<PathBuf>,
    writer: Option<BufWriter<File>>,
    count: u64,
}

impl PcmSpool {
    pub(crate) fn new() -> Result<Self, String> {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        for _ in 0..16 {
            let serial = NEXT_FILE.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "sayt-pcm-{}-{timestamp}-{serial}.tmp",
                std::process::id()
            ));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => {
                    return Ok(Self {
                        path: Some(path),
                        writer: Some(BufWriter::new(file)),
                        count: 0,
                    })
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => {
                    return Err(format!("Could not create the temporary PCM cache: {error}"))
                }
            }
        }
        Err("Could not create a unique temporary PCM cache.".into())
    }

    pub(crate) fn push(&mut self, frame: StereoFrame) -> Result<(), String> {
        if self.count >= MAX_PCM_BYTES / FRAME_BYTES as u64 {
            return Err("This track exceeds the 2 GiB temporary PCM cache limit.".into());
        }
        let writer = self.writer.as_mut().ok_or("PCM cache is closed")?;
        writer
            .write_all(&frame.left.to_le_bytes())
            .and_then(|_| writer.write_all(&frame.right.to_le_bytes()))
            .map_err(|error| format!("Could not write the temporary PCM cache: {error}"))?;
        self.count += 1;
        Ok(())
    }

    pub(crate) fn finish(
        mut self,
        progress: &DecodeProgress,
    ) -> Result<(Arc<DiskPcm>, Vec<f32>), String> {
        if self.count == 0 {
            return Err("The file contains no decoded PCM frames.".into());
        }
        if let Some(mut writer) = self.writer.take() {
            writer
                .flush()
                .map_err(|error| format!("Could not finish the PCM cache: {error}"))?;
        }
        let path = self.path.as_ref().ok_or("PCM cache is closed")?;
        let mut file =
            File::open(path).map_err(|error| format!("Could not reopen the PCM cache: {error}"))?;
        progress.start_analysis(self.count);
        let waveform = waveform_from_file(&mut file, self.count, progress)?;
        let cache = Arc::new(Cache {
            blocks: (0..CACHE_BLOCKS).map(|_| CacheBlock::new()).collect(),
            requested: AtomicU64::new(0),
            stopped: AtomicBool::new(false),
            failed: AtomicBool::new(false),
        });
        cache
            .prefetch(&mut file, 0, self.count)
            .map_err(|error| format!("Could not read the PCM cache: {error}"))?;
        let worker_cache = Arc::clone(&cache);
        let count = self.count;
        let worker = thread::Builder::new()
            .name("sayt-pcm-cache".into())
            .spawn(move || {
                let mut previous = 0;
                while !worker_cache.stopped.load(Ordering::Acquire) {
                    let requested = worker_cache.requested.load(Ordering::Acquire);
                    if requested != previous {
                        if worker_cache.prefetch(&mut file, requested, count).is_err() {
                            worker_cache.failed.store(true, Ordering::Release);
                            break;
                        }
                        previous = requested;
                    }
                    thread::sleep(Duration::from_millis(2));
                }
            })
            .map_err(|error| format!("Could not start the PCM cache worker: {error}"))?;
        Ok((
            Arc::new(DiskPcm {
                path: self.path.take().expect("owned PCM cache path"),
                frame_count: self.count,
                cache,
                worker: Some(worker),
            }),
            waveform,
        ))
    }
}

impl Drop for PcmSpool {
    fn drop(&mut self) {
        drop(self.writer.take());
        if let Some(path) = self.path.take() {
            let _ = fs::remove_file(path);
        }
    }
}

fn waveform_from_file(
    file: &mut File,
    count: u64,
    progress: &DecodeProgress,
) -> Result<Vec<f32>, String> {
    file.seek(SeekFrom::Start(0))
        .map_err(|error| format!("Could not read the PCM cache: {error}"))?;
    let mut reader = BufReader::new(file);
    let mut waveform = vec![0.0_f32; WAVEFORM_BINS];
    let mut bytes = [0_u8; FRAME_BYTES];
    for index in 0..count {
        if index % 4096 == 0 {
            progress.check()?;
            progress.set_progress(index, count);
        }
        reader
            .read_exact(&mut bytes)
            .map_err(|error| format!("Could not analyze the PCM cache: {error}"))?;
        let left = f32::from_le_bytes(bytes[..4].try_into().expect("left sample"));
        let right = f32::from_le_bytes(bytes[4..].try_into().expect("right sample"));
        let bin = ((index * WAVEFORM_BINS as u64) / count).min(WAVEFORM_BINS as u64 - 1) as usize;
        waveform[bin] = waveform[bin].max(((left.abs() + right.abs()) * 0.5).min(1.0));
    }
    progress.set_progress(count, count);
    Ok(waveform)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn spool_produces_peaks_and_prefetches_random_positions() {
        let mut spool = PcmSpool::new().unwrap();
        let count = BLOCK_FRAMES * CACHE_BLOCKS * 3;
        for index in 0..count {
            let sample = index as f32 / count as f32;
            spool
                .push(StereoFrame {
                    left: sample,
                    right: -sample,
                })
                .unwrap();
        }
        let (disk, peaks) = spool.finish(&DecodeProgress::default()).unwrap();
        assert_eq!(disk.len(), count as u64);
        assert_eq!(peaks.len(), WAVEFORM_BINS);
        assert!(peaks[WAVEFORM_BINS - 1] > peaks[0]);
        let target = count - 123;
        let deadline = Instant::now() + Duration::from_secs(3);
        let frame = loop {
            if let Some(frame) = disk.frame(target as u64) {
                break frame;
            }
            assert!(
                Instant::now() < deadline,
                "cache worker did not fill the requested block"
            );
            thread::sleep(Duration::from_millis(2));
        };
        assert!((frame.left - target as f32 / count as f32).abs() < 1e-6);
        assert_eq!(frame.left, -frame.right);
        assert!(disk.frame(count as u64).is_none());
        let path = disk.path.clone();
        drop(disk);
        assert!(!path.exists());
    }
}
