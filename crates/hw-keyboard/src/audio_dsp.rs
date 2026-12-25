//! High-contrast WASAPI Loopback Audio Visualizer DSP engine:
//! - Accurate `WAVEFORMATEX` / `WAVEFORMATEXTENSIBLE` SubFormat GUID detection supporting
//!   32-bit IEEE Float (`f32`), 16/24/32-bit integer PCM with safe unaligned reads & stereo downmix.
//! - Zero-lag 10ms packet drain loop with clean per-frame `AUDCLNT_BUFFERFLAGS_SILENT` handling.
//! - Automatic default device switching (`IMMNotificationClient`) within <200ms PLUS manual
//!   output device selection and live active device enumeration.
//! - True logarithmic 4-band Hann-windowed 1024-sample FFT (`rustfft`):
//!   `25-110 Hz`, `110-420 Hz`, `420-2400 Hz`, `2400-12000 Hz`.
//! - Fast per-band adaptive rolling peak (instant rise, 1.5s decay, 0.003 floor) + contrast power
//!   curve (`powf(1.65)`) + crisp 12ms attack / configurable release + low-band spectral-flux beat detector.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use hw_core::AudioDeviceInfo;
use parking_lot::Mutex;

const FFT_SIZE: usize = 1024;

#[derive(Clone, Copy, Default, Debug)]
pub struct AudioFrame {
    pub bands: [f32; 4],
    pub beat: f32,
    pub beat_count: u32,
    pub energy: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg(windows)]
pub(crate) enum SampleFmt {
    F32,
    I16,
    I24,
    I32,
}

#[cfg(windows)]
pub(crate) fn sample_fmt_from(
    tag: u16,
    bits: u16,
    subformat: Option<windows_core::GUID>,
) -> Option<SampleFmt> {
    const WAVE_FORMAT_PCM: u16 = 0x0001;
    const WAVE_FORMAT_IEEE_FLOAT: u16 = 0x0003;
    const WAVE_FORMAT_EXTENSIBLE: u16 = 0xFFFE;
    const SUBTYPE_PCM: windows_core::GUID =
        windows_core::GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71);
    const SUBTYPE_IEEE_FLOAT: windows_core::GUID =
        windows_core::GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);

    let effective_tag = if tag == WAVE_FORMAT_EXTENSIBLE {
        match subformat {
            Some(g) if g == SUBTYPE_IEEE_FLOAT => WAVE_FORMAT_IEEE_FLOAT,
            Some(g) if g == SUBTYPE_PCM => WAVE_FORMAT_PCM,
            _ => return None,
        }
    } else {
        tag
    };

    match (effective_tag, bits) {
        (WAVE_FORMAT_IEEE_FLOAT, 32) => Some(SampleFmt::F32),
        (WAVE_FORMAT_PCM, 16) => Some(SampleFmt::I16),
        (WAVE_FORMAT_PCM, 24) => Some(SampleFmt::I24),
        (WAVE_FORMAT_PCM, 32) => Some(SampleFmt::I32),
        _ => None,
    }
}

struct Inner {
    raw_amp: [f32; 4],
    raw_seq: u64,
    requested_device: Option<String>,
    bound_name: String,
    devices: Vec<AudioDeviceInfo>,
    peak: [f32; 4],
    env: [f32; 4],
    prev_low: f32,
    low_mean: f32,
    last_seq: u64,
    beat_latch: f32,
    beat_count: u32,
    last_beat_at: Option<Instant>,
}

struct AudioSharedWrap {
    data: Mutex<Inner>,
    active: AtomicBool,
    rebind_requested: AtomicBool,
    started: AtomicBool,
    running: AtomicBool,
}

pub struct AudioVisualizerEngine {
    shared: Arc<AudioSharedWrap>,
}

impl AudioVisualizerEngine {
    pub fn new() -> Self {
        Self {
            shared: Arc::new(AudioSharedWrap {
                data: Mutex::new(Inner {
                    raw_amp: [0.0; 4],
                    raw_seq: 0,
                    requested_device: None,
                    bound_name: "System Default".to_string(),
                    devices: Vec::new(),
                    peak: [0.003; 4],
                    env: [0.0; 4],
                    prev_low: 0.0,
                    low_mean: 0.0,
                    last_seq: 0,
                    beat_latch: 0.0,
                    beat_count: 0,
                    last_beat_at: None,
                }),
                active: AtomicBool::new(false),
                rebind_requested: AtomicBool::new(false),
                started: AtomicBool::new(false),
                running: AtomicBool::new(true),
            }),
        }
    }

    pub fn ensure_started(&self) {
        if self.shared.started.swap(true, Ordering::SeqCst) {
            return;
        }
        #[cfg(windows)]
        spawn_wasapi_fft_thread(Arc::clone(&self.shared));
    }

    pub fn set_active(&self, active: bool) {
        self.shared.active.store(active, Ordering::SeqCst);
    }

    pub fn set_device(&self, device_id: Option<String>) {
        let mut g = self.shared.data.lock();
        if g.requested_device != device_id {
            g.requested_device = device_id;
            self.shared.rebind_requested.store(true, Ordering::SeqCst);
        }
    }

    pub fn bound_device_name(&self) -> String {
        self.shared.data.lock().bound_name.clone()
    }

    pub fn devices(&self) -> Vec<AudioDeviceInfo> {
        self.shared.data.lock().devices.clone()
    }

    /// Steps per-band fast adaptive rolling peak, contrast power curve (`powf(1.65)`),
    /// crisp envelope follower, and low-band spectral-flux beat detector.
    pub fn step(
        &self,
        dt: f32,
        attack_ms: u16,
        release_ms: u16,
        sensitivity: f32,
    ) -> AudioFrame {
        let mut g = self.shared.data.lock();
        let att = (attack_ms.clamp(5, 80) as f32) / 1000.0;
        let rel = (release_ms.clamp(60, 300) as f32) / 1000.0;
        let sens = sensitivity.clamp(0.4, 2.5);
        let peak_decay = (-dt / 1.5).exp();

        let mut norm = [0.0f32; 4];
        for i in 0..4 {
            let a = g.raw_amp[i];
            g.peak[i] = a.max(g.peak[i] * peak_decay).max(0.003);
            norm[i] = (a / g.peak[i] * sens).clamp(0.0, 1.0);
            let target = norm[i].powf(1.65);
            let tau = if target > g.env[i] { att } else { rel };
            let alpha = (1.0 - (-dt / tau).exp()).clamp(0.0, 1.0);
            g.env[i] = (g.env[i] + (target - g.env[i]) * alpha).clamp(0.0, 1.0);
        }

        let mut new_beat = false;
        if g.raw_seq != g.last_seq {
            g.last_seq = g.raw_seq;
            let low = 0.75 * norm[0] + 0.25 * norm[1];
            let flux = low - g.prev_low;
            g.prev_low = low;
            let mean_alpha = (1.0 - (-dt / 0.4).exp()).clamp(0.0, 1.0);
            g.low_mean += (low - g.low_mean) * mean_alpha;

            let cooldown_ok = g
                .last_beat_at
                .is_none_or(|t| t.elapsed().as_millis() >= 180);
            if low > 0.5 && (flux > 0.18 || low > g.low_mean * 1.35 + 0.05) && cooldown_ok {
                g.beat_count = g.beat_count.wrapping_add(1);
                g.last_beat_at = Some(Instant::now());
                g.beat_latch = 1.0;
                new_beat = true;
            }
        }
        if !new_beat {
            g.beat_latch = (g.beat_latch * (-dt / rel).exp()).clamp(0.0, 1.0);
        }

        let energy =
            (0.4 * g.env[0] + 0.3 * g.env[1] + 0.2 * g.env[2] + 0.1 * g.env[3]).clamp(0.0, 1.0);
        AudioFrame {
            bands: g.env,
            beat: g.beat_latch,
            beat_count: g.beat_count,
            energy,
        }
    }
}

impl Default for AudioVisualizerEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for AudioVisualizerEngine {
    fn drop(&mut self) {
        self.shared.running.store(false, Ordering::SeqCst);
    }
}

#[cfg(windows)]
mod com_notify {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    #[windows_core::implement(windows::Win32::Media::Audio::IMMNotificationClient)]
    pub struct DeviceChangeNotifier {
        pub default_changed: Arc<AtomicBool>,
        pub list_changed: Arc<AtomicBool>,
    }

    impl windows::Win32::Media::Audio::IMMNotificationClient_Impl for DeviceChangeNotifier_Impl {
        fn OnDeviceStateChanged(
            &self,
            _pwstrdeviceid: &windows_core::PCWSTR,
            _dwnewstate: windows::Win32::Media::Audio::DEVICE_STATE,
        ) -> windows_core::Result<()> {
            self.list_changed.store(true, Ordering::SeqCst);
            Ok(())
        }

        fn OnDeviceAdded(&self, _pwstrdeviceid: &windows_core::PCWSTR) -> windows_core::Result<()> {
            self.list_changed.store(true, Ordering::SeqCst);
            Ok(())
        }

        fn OnDeviceRemoved(
            &self,
            _pwstrdeviceid: &windows_core::PCWSTR,
        ) -> windows_core::Result<()> {
            self.list_changed.store(true, Ordering::SeqCst);
            Ok(())
        }

        fn OnDefaultDeviceChanged(
            &self,
            flow: windows::Win32::Media::Audio::EDataFlow,
            _role: windows::Win32::Media::Audio::ERole,
            _pwstrdefaultdeviceid: &windows_core::PCWSTR,
        ) -> windows_core::Result<()> {
            if flow == windows::Win32::Media::Audio::eRender {
                self.default_changed.store(true, Ordering::SeqCst);
                self.list_changed.store(true, Ordering::SeqCst);
            }
            Ok(())
        }

        fn OnPropertyValueChanged(
            &self,
            _pwstrdeviceid: &windows_core::PCWSTR,
            _key: &windows::Win32::Foundation::PROPERTYKEY,
        ) -> windows_core::Result<()> {
            Ok(())
        }
    }
}

#[cfg(windows)]
unsafe fn read_device_friendly_name(
    device: &windows::Win32::Media::Audio::IMMDevice,
) -> Option<String> {
    use windows::Win32::Foundation::PROPERTYKEY;
    use windows::Win32::System::Com::StructuredStorage::PropVariantClear;
    use windows::Win32::System::Com::STGM_READ;
    use windows::Win32::System::Variant::VT_LPWSTR;

    const PKEY_DEVICE_FRIENDLY_NAME: PROPERTYKEY = PROPERTYKEY {
        fmtid: windows_core::GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
        pid: 14,
    };

    let store = device.OpenPropertyStore(STGM_READ).ok()?;
    let mut val = store.GetValue(&PKEY_DEVICE_FRIENDLY_NAME).ok()?;
    let name = if val.Anonymous.Anonymous.vt == VT_LPWSTR {
        let pw = val.Anonymous.Anonymous.Anonymous.pwszVal;
        if pw.is_null() {
            None
        } else {
            pw.to_string().ok()
        }
    } else {
        None
    };
    let _ = PropVariantClear(&mut val);
    name
}

#[cfg(windows)]
unsafe fn enumerate_render_devices(
    enumerator: &windows::Win32::Media::Audio::IMMDeviceEnumerator,
) -> Vec<AudioDeviceInfo> {
    use windows::Win32::Media::Audio::{eRender, DEVICE_STATE_ACTIVE};
    use windows::Win32::System::Com::CoTaskMemFree;

    let Ok(collection) = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else {
        return Vec::new();
    };
    let count = collection.GetCount().unwrap_or(0);
    let mut out = Vec::with_capacity(count as usize);
    for i in 0..count {
        let Ok(dev) = collection.Item(i) else {
            continue;
        };
        let Ok(id_pwstr) = dev.GetId() else {
            continue;
        };
        let id = id_pwstr.to_string().unwrap_or_default();
        CoTaskMemFree(Some(id_pwstr.0.cast()));
        if id.is_empty() {
            continue;
        }
        let name = read_device_friendly_name(&dev).unwrap_or_else(|| id.clone());
        out.push(AudioDeviceInfo { id, name });
    }
    out
}

#[cfg(windows)]
#[inline]
unsafe fn decode_sample(ptr: *const u8, fmt: SampleFmt) -> f32 {
    match fmt {
        SampleFmt::F32 => {
            let v = std::ptr::read_unaligned(ptr.cast::<f32>());
            if v.is_finite() { v } else { 0.0 }
        }
        SampleFmt::I16 => std::ptr::read_unaligned(ptr.cast::<i16>()) as f32 / 32768.0,
        SampleFmt::I24 => {
            let b0 = *ptr as i32;
            let b1 = *ptr.add(1) as i32;
            let b2 = *ptr.add(2) as i32;
            let v = ((b0 | (b1 << 8) | (b2 << 16)) << 8) >> 8;
            v as f32 / 8_388_608.0
        }
        SampleFmt::I32 => std::ptr::read_unaligned(ptr.cast::<i32>()) as f32 / 2_147_483_648.0,
    }
}

#[cfg(windows)]
fn spawn_wasapi_fft_thread(shared: Arc<AudioSharedWrap>) {
    use rustfft::{num_complex::Complex, FftPlanner};
    use std::f32::consts::PI;
    use std::time::Duration;
    use windows::Win32::Media::Audio::{
        eMultimedia, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator,
        IMMNotificationClient, MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT,
        AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED,
    };
    use windows_core::PCWSTR;

    let _ = std::thread::Builder::new()
        .name("kestrel-audio-fft".to_string())
        .spawn(move || unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);

            let Ok(enumerator): Result<IMMDeviceEnumerator, _> =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
            else {
                return;
            };

            let default_changed = Arc::new(AtomicBool::new(false));
            let list_changed = Arc::new(AtomicBool::new(true));
            let notifier: IMMNotificationClient = com_notify::DeviceChangeNotifier {
                default_changed: Arc::clone(&default_changed),
                list_changed: Arc::clone(&list_changed),
            }
            .into();
            let _ = enumerator.RegisterEndpointNotificationCallback(&notifier);

            let hann: Vec<f32> = (0..FFT_SIZE)
                .map(|n| 0.5 * (1.0 - (2.0 * PI * n as f32 / (FFT_SIZE - 1) as f32).cos()))
                .collect();
            let mut planner = FftPlanner::<f32>::new();
            let fft = planner.plan_fft_forward(FFT_SIZE);
            let mut ring = vec![0.0f32; FFT_SIZE];
            let mut ring_pos = 0usize;
            let mut fft_buf = vec![Complex::new(0.0f32, 0.0f32); FFT_SIZE];

            let band_edges: [(f32, f32); 4] = [
                (25.0, 110.0),
                (110.0, 420.0),
                (420.0, 2400.0),
                (2400.0, 12000.0),
            ];

            while shared.running.load(Ordering::Relaxed) {
                if !shared.active.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(200));
                    continue;
                }

                if list_changed.swap(false, Ordering::SeqCst) {
                    let devs = enumerate_render_devices(&enumerator);
                    shared.data.lock().devices = devs;
                }

                default_changed.store(false, Ordering::SeqCst);
                shared.rebind_requested.store(false, Ordering::SeqCst);

                let requested = shared.data.lock().requested_device.clone();
                let (device, using_default) = if let Some(ref req_id) = requested {
                    let wide: Vec<u16> = req_id.encode_utf16().chain(std::iter::once(0)).collect();
                    match enumerator.GetDevice(PCWSTR(wide.as_ptr())) {
                        Ok(d) => (d, false),
                        Err(_) => match enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) {
                            Ok(d) => (d, true),
                            Err(_) => {
                                std::thread::sleep(Duration::from_millis(250));
                                continue;
                            }
                        },
                    }
                } else {
                    match enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) {
                        Ok(d) => (d, true),
                        Err(_) => {
                            std::thread::sleep(Duration::from_millis(250));
                            continue;
                        }
                    }
                };

                let friendly = read_device_friendly_name(&device)
                    .unwrap_or_else(|| "System Default".to_string());
                shared.data.lock().bound_name = friendly;

                let Ok(client): Result<IAudioClient, _> = device.Activate(CLSCTX_ALL, None) else {
                    std::thread::sleep(Duration::from_millis(250));
                    continue;
                };
                let Ok(fmt_ptr) = client.GetMixFormat() else {
                    std::thread::sleep(Duration::from_millis(250));
                    continue;
                };

                let wfx: WAVEFORMATEX = std::ptr::read_unaligned(fmt_ptr);
                let tag = wfx.wFormatTag;
                let bits = wfx.wBitsPerSample;
                let cb_size = wfx.cbSize;
                let channels = (wfx.nChannels as usize).max(1);
                let block_align = wfx.nBlockAlign as usize;
                let sample_rate = wfx.nSamplesPerSec as f32;
                let subformat = if tag == 0xFFFE && cb_size >= 22 {
                    let guid_ptr = (fmt_ptr as *const u8).add(24).cast::<windows_core::GUID>();
                    Some(std::ptr::read_unaligned(guid_ptr))
                } else {
                    None
                };

                let Some(sample_fmt) = sample_fmt_from(tag, bits, subformat) else {
                    CoTaskMemFree(Some(fmt_ptr.cast()));
                    std::thread::sleep(Duration::from_millis(250));
                    continue;
                };
                let bytes_per_sample = (block_align / channels).max((bits as usize / 8).max(1));

                let init_ok = client
                    .Initialize(
                        AUDCLNT_SHAREMODE_SHARED,
                        AUDCLNT_STREAMFLAGS_LOOPBACK,
                        500_000, // 50ms low-latency buffer
                        0,
                        fmt_ptr,
                        None,
                    )
                    .is_ok();
                CoTaskMemFree(Some(fmt_ptr.cast()));
                if !init_ok {
                    std::thread::sleep(Duration::from_millis(250));
                    continue;
                }
                let Ok(capture): Result<IAudioCaptureClient, _> = client.GetService() else {
                    std::thread::sleep(Duration::from_millis(250));
                    continue;
                };
                if client.Start().is_err() {
                    std::thread::sleep(Duration::from_millis(250));
                    continue;
                }

                let bin_hz = sample_rate.max(8000.0) / FFT_SIZE as f32;

                while shared.running.load(Ordering::Relaxed)
                    && shared.active.load(Ordering::Relaxed)
                    && !shared.rebind_requested.load(Ordering::SeqCst)
                    && !(using_default && default_changed.load(Ordering::SeqCst))
                {
                    std::thread::sleep(Duration::from_millis(10));

                    if list_changed.swap(false, Ordering::SeqCst) {
                        let devs = enumerate_render_devices(&enumerator);
                        shared.data.lock().devices = devs;
                    }

                    let mut packet_len = match capture.GetNextPacketSize() {
                        Ok(n) => n,
                        Err(_) => break,
                    };
                    let mut new_samples = 0usize;
                    let mut stream_err = false;

                    while packet_len > 0 {
                        let mut ptr: *mut u8 = std::ptr::null_mut();
                        let mut frames = 0u32;
                        let mut flags = 0u32;
                        if capture
                            .GetBuffer(&mut ptr, &mut frames, &mut flags, None, None)
                            .is_err()
                        {
                            stream_err = true;
                            break;
                        }
                        if (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 {
                            for _ in 0..frames {
                                ring[ring_pos] = 0.0;
                                ring_pos = (ring_pos + 1) % FFT_SIZE;
                            }
                            new_samples += frames as usize;
                        } else if !ptr.is_null() && frames > 0 && block_align > 0 {
                            for f in 0..(frames as usize) {
                                let base = ptr.add(f * block_align);
                                let l = decode_sample(base, sample_fmt);
                                let r = if channels >= 2 {
                                    decode_sample(base.add(bytes_per_sample), sample_fmt)
                                } else {
                                    l
                                };
                                ring[ring_pos] = (l + r) * 0.5;
                                ring_pos = (ring_pos + 1) % FFT_SIZE;
                            }
                            new_samples += frames as usize;
                        }
                        let _ = capture.ReleaseBuffer(frames);
                        packet_len = match capture.GetNextPacketSize() {
                            Ok(n) => n,
                            Err(_) => {
                                stream_err = true;
                                break;
                            }
                        };
                    }

                    if stream_err {
                        break;
                    }

                    if new_samples > 0 {
                        for (i, slot) in fft_buf.iter_mut().enumerate() {
                            let sample = ring[(ring_pos + i) % FFT_SIZE] * hann[i];
                            *slot = Complex::new(sample, 0.0);
                        }
                        fft.process(&mut fft_buf);

                        let mut raw_amp = [0.0f32; 4];
                        let scale = FFT_SIZE as f32 * 0.25;
                        for (b_idx, &(lo, hi)) in band_edges.iter().enumerate() {
                            let k0 = (lo / bin_hz).ceil().max(1.0) as usize;
                            let k1 = ((hi / bin_hz)
                                .floor()
                                .min((FFT_SIZE / 2 - 1) as f32)
                                as usize)
                                .max(k0);
                            let mut energy_sum = 0.0f32;
                            for c in &fft_buf[k0..=k1] {
                                energy_sum += c.norm_sqr();
                            }
                            raw_amp[b_idx] = energy_sum.sqrt() / scale;
                        }

                        let mut g = shared.data.lock();
                        g.raw_amp = raw_amp;
                        g.raw_seq = g.raw_seq.wrapping_add(1);
                    }
                }

                let _ = client.Stop();
                shared.data.lock().raw_amp = [0.0; 4];
            }

            let _ = enumerator.UnregisterEndpointNotificationCallback(&notifier);
        });
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn sample_fmt_detects_direct_and_extensible_guids() {
        let f32_guid = windows_core::GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);
        let pcm_guid = windows_core::GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71);
        let bad_guid = windows_core::GUID::from_u128(0x12345678_0000_0010_8000_00aa00389b71);

        assert_eq!(sample_fmt_from(3, 32, None), Some(SampleFmt::F32));
        assert_eq!(sample_fmt_from(1, 16, None), Some(SampleFmt::I16));
        assert_eq!(sample_fmt_from(1, 24, None), Some(SampleFmt::I24));
        assert_eq!(sample_fmt_from(1, 32, None), Some(SampleFmt::I32));
        assert_eq!(
            sample_fmt_from(0xFFFE, 32, Some(f32_guid)),
            Some(SampleFmt::F32)
        );
        assert_eq!(
            sample_fmt_from(0xFFFE, 16, Some(pcm_guid)),
            Some(SampleFmt::I16)
        );
        assert_eq!(
            sample_fmt_from(0xFFFE, 24, Some(pcm_guid)),
            Some(SampleFmt::I24)
        );
        assert_eq!(sample_fmt_from(0xFFFE, 32, Some(bad_guid)), None);
        assert_eq!(sample_fmt_from(0xFFFE, 32, None), None);
    }
}
