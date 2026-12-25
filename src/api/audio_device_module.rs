use crate::const_non_null::ConstNonNull;
use crate::helper::handler::{HandlerState, create_with_handler, destroy_handler};
use crate::helper::non_null::expect_non_null;
use crate::helper::ref_count::AudioDeviceModuleHandle;
use crate::rtc_base::ThreadHandle;
use crate::{Environment, Error, Result, ScopedRef, Thread, ffi};
use std::cell::{Ref, RefCell, RefMut};
use std::ffi::c_char;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::os::raw::c_void;
use std::ptr::NonNull;
use std::slice;

/// webrtc::AudioDeviceModule のラッパー。
///
/// メソッドはどのスレッドから呼び出してもよい。複数のスレッドから同時に呼び出してもよく、各
/// 呼び出しは生成時に指定したスレッド上で順に実行される。したがって、この型を複数のスレッドで
/// 共有するために `Mutex` は要らない。
///
/// 生成時に指定したスレッドは start 済みであり、この ADM より長く生存し、ADM が生存している間は
/// 停止させないこと。
///
/// # Panics
///
/// 生成時に指定したスレッドを停止した後に、この ADM のメソッドを呼び出した場合。または、最後の
/// ハンドルを破棄した場合。
pub struct AudioDeviceModule {
    // Drop で参照の解放をこの ADM のスレッドに行わせるため、ScopedRef の Drop による Release は
    // 使わない。
    raw_ref: ManuallyDrop<ScopedRef<AudioDeviceModuleHandle>>,
    /// この ADM のメソッドを実行するスレッド。
    thread: ThreadHandle,
}

// メソッドの呼び出しは保持したスレッドへ寄せられ、そのスレッド上で順に実行される。&self を取る
// メソッドは複数のスレッドから同時に呼び出しても、実行は保持したスレッドで直列化される。生ポインタ
// を返すメソッドは unsafe であり、返り値をどのスレッドで使うかを呼び出し側が引き受ける。したがって
// Send と Sync を実装してよい。
unsafe impl Send for AudioDeviceModule {}
unsafe impl Sync for AudioDeviceModule {}

/// `blocking_call` のクロージャへ渡すために Send にした ADM の生ポインタ。
struct RawAudioDeviceModule(*mut ffi::webrtc_AudioDeviceModule);

// 生ポインタは Send ではないため、クロージャへ渡すために Send にする。値は保持したスレッド上で
// だけ使う。
unsafe impl Send for RawAudioDeviceModule {}

impl RawAudioDeviceModule {
    fn as_ptr(&self) -> *mut ffi::webrtc_AudioDeviceModule {
        self.0
    }
}

/// ADM の参照を `blocking_call` のクロージャへ渡すためのラッパー。
///
/// 参照の解放は保持したスレッドで行う必要があるため、 この型は参照を他のスレッドへ渡せることを
/// 表す。
#[expect(
    dead_code,
    reason = "フィールドはこの型自身の Drop で解放するため、読み出す箇所が無い"
)]
struct SendAudioDeviceModuleRef(ScopedRef<AudioDeviceModuleHandle>);

// ADM は Send + Sync であり、参照カウントの操作もスレッドセーフである。値は渡した先のスレッドで
// 解放するためだけに使う。
unsafe impl Send for SendAudioDeviceModuleRef {}

impl AudioDeviceModule {
    /// 指定した音声レイヤーの ADM を生成する。
    ///
    /// 返り値のメソッドはすべて `thread` 上で実行される。
    ///
    /// # Safety
    ///
    /// `thread` が [AudioDeviceModule] のスレッドの契約を満たすこと。
    pub unsafe fn new(
        thread: &Thread,
        env: &Environment,
        audio_type: AudioDeviceModuleAudioLayer,
    ) -> Result<Self> {
        let raw = NonNull::new(unsafe {
            ffi::webrtc_CreateAudioDeviceModule(env.as_ptr(), audio_type.to_raw())
        })
        .ok_or(Error::NullPointer("webrtc_CreateAudioDeviceModule"))?;
        let raw_ref = ScopedRef::<AudioDeviceModuleHandle>::from_raw(raw);
        Ok(Self {
            raw_ref: ManuallyDrop::new(raw_ref),
            // Safety: thread は ADM の生存中は常に有効です。
            thread: unsafe { thread.handle() },
        })
    }

    /// Rust 側で拡張可能な AudioDeviceModule を生成する。
    ///
    /// 返り値のメソッドはすべて `thread` 上で実行され、ハンドラのメソッドもそのスレッドから
    /// 呼ばれる。ハンドラの破棄もそのスレッドで実行される。
    ///
    /// # Safety
    ///
    /// `thread` が [AudioDeviceModule] のスレッドの契約を満たすこと。
    pub unsafe fn new_with_handler(
        thread: &Thread,
        handler: Box<dyn AudioDeviceModuleHandler>,
    ) -> Self {
        let user_data =
            Box::into_raw(Box::new(AudioDeviceModuleHandlerState::new(handler))) as *mut c_void;
        let mut cbs = ffi::webrtc_AudioDeviceModule_cbs {
            ActiveAudioLayer: Some(adm_active_audio_layer),
            RegisterAudioCallback: Some(adm_register_audio_callback),
            Init: Some(adm_init),
            Terminate: Some(adm_terminate),
            Initialized: Some(adm_initialized),
            PlayoutDevices: Some(adm_playout_devices),
            InitRecording: Some(adm_init_recording),
            RecordingDevices: Some(adm_recording_devices),
            PlayoutDeviceName: Some(adm_playout_device_name),
            RecordingDeviceName: Some(adm_recording_device_name),
            SetPlayoutDevice: Some(adm_set_playout_device),
            SetPlayoutDeviceWithWindowsDeviceType: Some(
                adm_set_playout_device_with_windows_device_type,
            ),
            SetRecordingDevice: Some(adm_set_recording_device),
            SetRecordingDeviceWithWindowsDeviceType: Some(
                adm_set_recording_device_with_windows_device_type,
            ),
            PlayoutIsAvailable: Some(adm_playout_is_available),
            InitPlayout: Some(adm_init_playout),
            PlayoutIsInitialized: Some(adm_playout_is_initialized),
            RecordingIsAvailable: Some(adm_recording_is_available),
            RecordingIsInitialized: Some(adm_recording_is_initialized),
            StartPlayout: Some(adm_start_playout),
            StopPlayout: Some(adm_stop_playout),
            Playing: Some(adm_playing),
            StartRecording: Some(adm_start_recording),
            StopRecording: Some(adm_stop_recording),
            Recording: Some(adm_recording),
            InitSpeaker: Some(adm_init_speaker),
            SpeakerIsInitialized: Some(adm_speaker_is_initialized),
            InitMicrophone: Some(adm_init_microphone),
            MicrophoneIsInitialized: Some(adm_microphone_is_initialized),
            SpeakerVolumeIsAvailable: Some(adm_speaker_volume_is_available),
            SetSpeakerVolume: Some(adm_set_speaker_volume),
            SpeakerVolume: Some(adm_speaker_volume),
            MaxSpeakerVolume: Some(adm_max_speaker_volume),
            MinSpeakerVolume: Some(adm_min_speaker_volume),
            MicrophoneVolumeIsAvailable: Some(adm_microphone_volume_is_available),
            SetMicrophoneVolume: Some(adm_set_microphone_volume),
            MicrophoneVolume: Some(adm_microphone_volume),
            MaxMicrophoneVolume: Some(adm_max_microphone_volume),
            MinMicrophoneVolume: Some(adm_min_microphone_volume),
            SpeakerMuteIsAvailable: Some(adm_speaker_mute_is_available),
            SetSpeakerMute: Some(adm_set_speaker_mute),
            SpeakerMute: Some(adm_speaker_mute),
            MicrophoneMuteIsAvailable: Some(adm_microphone_mute_is_available),
            SetMicrophoneMute: Some(adm_set_microphone_mute),
            MicrophoneMute: Some(adm_microphone_mute),
            StereoPlayoutIsAvailable: Some(adm_stereo_playout_is_available),
            SetStereoPlayout: Some(adm_set_stereo_playout),
            StereoPlayout: Some(adm_stereo_playout),
            StereoRecordingIsAvailable: Some(adm_stereo_recording_is_available),
            SetStereoRecording: Some(adm_set_stereo_recording),
            StereoRecording: Some(adm_stereo_recording),
            PlayoutDelay: Some(adm_playout_delay),
            BuiltInAECIsAvailable: Some(adm_built_in_aec_is_available),
            BuiltInAGCIsAvailable: Some(adm_built_in_agc_is_available),
            BuiltInNSIsAvailable: Some(adm_built_in_ns_is_available),
            EnableBuiltInAEC: Some(adm_enable_built_in_aec),
            EnableBuiltInAGC: Some(adm_enable_built_in_agc),
            EnableBuiltInNS: Some(adm_enable_built_in_ns),
            GetPlayoutUnderrunCount: Some(adm_get_playout_underrun_count),
            GetPlayoutAudioParameters: Some(adm_get_playout_audio_parameters),
            GetRecordAudioParameters: Some(adm_get_record_audio_parameters),
            GetStats: Some(adm_get_stats),
            OnDestroy: Some(adm_on_destroy),
        };
        let raw = unsafe {
            create_with_handler::<AudioDeviceModuleHandlerState, _>(
                "webrtc_CreateAudioDeviceModuleWithCallback",
                user_data,
                |user_data| ffi::webrtc_CreateAudioDeviceModuleWithCallback(&mut cbs, user_data),
            )
        };
        let raw_ref = ScopedRef::<AudioDeviceModuleHandle>::from_raw(raw);
        Self {
            raw_ref: ManuallyDrop::new(raw_ref),
            // Safety: thread は ADM の生存中は常に有効です。
            thread: unsafe { thread.handle() },
        }
    }

    /// Rust の外で作成された ADM を、所有権を持つ refcounted ポインタから取り込む。
    ///
    /// 参照カウントを増やさずに保持するため、呼び出し側が参照の所有権を持つポインタを渡すこと。
    ///
    /// # Safety
    ///
    /// `raw_ref` は有効な `webrtc::AudioDeviceModule` の refcounted ポインタを指し、その参照
    /// 1 つ分の所有権が呼び出し側にあること。
    ///
    /// `thread` が [AudioDeviceModule] のスレッドの契約を満たすこと。ADM が既に別のスレッドから
    /// 利用されている場合、そのスレッドと同じものであること。`thread` が ADM の利用スレッドと
    /// 一致するかは実行時には検査されない。
    pub unsafe fn from_refcounted_ptr(
        thread: &Thread,
        raw_ref: NonNull<ffi::webrtc_AudioDeviceModule_refcounted>,
    ) -> Self {
        Self {
            raw_ref: ManuallyDrop::new(ScopedRef::<AudioDeviceModuleHandle>::from_raw(raw_ref)),
            // Safety: thread は ADM の生存中は常に有効です。
            thread: unsafe { thread.handle() },
        }
    }

    /// この ADM の生ポインタを返す。
    ///
    /// 返り値を使った libwebrtc の呼び出しは、この型のメソッドが持つスレッドの直列化を通らない。
    ///
    /// # Safety
    ///
    /// 返り値はこの ADM がメソッドを実行するスレッドからのみ使い、他のスレッドからは使わないこと。
    pub unsafe fn as_ptr(&self) -> *mut ffi::webrtc_AudioDeviceModule {
        self.raw_ref.as_ptr()
    }

    /// この ADM が保持している参照の refcounted ポインタを返す。
    ///
    /// 返り値を使った libwebrtc の呼び出しは、この型のメソッドが持つスレッドの直列化を通らない。
    ///
    /// # Safety
    ///
    /// 返り値はこの ADM がメソッドを実行するスレッドからのみ使い、他のスレッドからは使わないこと。
    pub unsafe fn as_refcounted_ptr(&self) -> *mut ffi::webrtc_AudioDeviceModule_refcounted {
        self.raw_ref.as_refcounted_ptr()
    }

    /// この ADM がメソッドを実行するスレッドが `thread` と同一かどうかを返す。
    pub(crate) fn runs_on(&self, thread: NonNull<ffi::webrtc_Thread>) -> bool {
        self.thread.raw() == thread
    }

    /// 保持したスレッド上で `f` を実行し、結果を待つ。
    ///
    /// `f` には ADM の生ポインタが渡される。生ポインタは `Send` ではないため、呼び出し元で
    /// 取り出してクロージャへ渡せない。そのため [RawAudioDeviceModule] で包んでから
    /// [ThreadHandle::blocking_call] へ渡し、保持したスレッド上で取り出す。
    ///
    /// # Panics
    ///
    /// 保持したスレッドが停止している場合。
    fn blocking_call<F, R>(&self, f: F) -> R
    where
        F: FnOnce(*mut ffi::webrtc_AudioDeviceModule) -> R + Send + 'static,
        R: Send + 'static,
    {
        // 生ポインタは Send ではないため、呼び出し元ではなく保持したスレッド上で取り出す。
        let raw = RawAudioDeviceModule(self.raw_ref.as_ptr());
        self.thread.blocking_call(move || f(raw.as_ptr()))
    }

    /// ADM を初期化する。デバイス列挙・選択の前に呼び出す必要がある。
    ///
    /// # Panics
    ///
    /// この ADM がメソッドを実行するスレッドが停止している場合。
    pub fn init(&self) -> Result<()> {
        let ret = self.blocking_call(|raw| unsafe { ffi::webrtc_AudioDeviceModule_Init(raw) });
        if ret != 0 {
            return Err(Error::Message(format!(
                "AudioDeviceModule::Init failed: {}",
                ret
            )));
        }
        Ok(())
    }

    /// 録音デバイスの数を返す。
    ///
    /// # Panics
    ///
    /// この ADM がメソッドを実行するスレッドが停止している場合。
    pub fn recording_devices(&self) -> i16 {
        self.blocking_call(|raw| unsafe { ffi::webrtc_AudioDeviceModule_RecordingDevices(raw) })
    }

    /// 録音デバイスの名前と GUID を取得する。
    ///
    /// # Panics
    ///
    /// この ADM がメソッドを実行するスレッドが停止している場合。
    pub fn recording_device_name(&self, index: u16) -> Result<(String, String)> {
        // 保持したスレッド上で C 文字列を読み取り、String に変換してから返す。スレッドを
        // またいで送れるのは変換後の値だけなので、失敗の理由も値として持ち帰る。
        self.blocking_call(move |raw| {
            let mut name = [0 as c_char; 128];
            let mut guid = [0 as c_char; 128];
            let ret = unsafe {
                ffi::webrtc_AudioDeviceModule_RecordingDeviceName(
                    raw,
                    index,
                    name.as_mut_ptr(),
                    guid.as_mut_ptr(),
                )
            };
            if ret != 0 {
                return Err(Error::Message(format!(
                    "AudioDeviceModule::RecordingDeviceName failed: {}",
                    ret
                )));
            }
            let name_str = unsafe { std::ffi::CStr::from_ptr(name.as_ptr()) }
                .to_str()
                .map_err(Error::Utf8Error)?
                .to_string();
            let guid_str = unsafe { std::ffi::CStr::from_ptr(guid.as_ptr()) }
                .to_str()
                .map_err(Error::Utf8Error)?
                .to_string();
            Ok((name_str, guid_str))
        })
    }

    /// 録音デバイスを選択する。
    ///
    /// # Panics
    ///
    /// この ADM がメソッドを実行するスレッドが停止している場合。
    pub fn set_recording_device(&self, index: u16) -> Result<()> {
        let ret = self.blocking_call(move |raw| unsafe {
            ffi::webrtc_AudioDeviceModule_SetRecordingDevice(raw, index)
        });
        if ret != 0 {
            return Err(Error::Message(format!(
                "AudioDeviceModule::SetRecordingDevice failed: {}",
                ret
            )));
        }
        Ok(())
    }
}

impl Clone for AudioDeviceModule {
    fn clone(&self) -> Self {
        Self {
            raw_ref: ManuallyDrop::new(ScopedRef::clone(&self.raw_ref)),
            thread: self.thread,
        }
    }
}

impl Drop for AudioDeviceModule {
    fn drop(&mut self) {
        // 参照の解放は、この ADM のメソッドの実行と同じスレッドで行う。最後の参照の解放は実体の
        // 破棄を伴い、そのスレッドが破棄するスレッドになるためである。
        let raw_ref = SendAudioDeviceModuleRef(unsafe { ManuallyDrop::take(&mut self.raw_ref) });
        self.thread.blocking_call(move || {
            drop(raw_ref);
        });
    }
}

/// AudioDeviceModule の AudioLayer。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioDeviceModuleAudioLayer {
    PlatformDefault,
    WindowsCoreAudio,
    WindowsCoreAudio2,
    LinuxAlsaAudio,
    LinuxPulseAudio,
    AndroidJavaAudio,
    AndroidOpenSLESAudio,
    AndroidJavaInputAndOpenSLESOutputAudio,
    AndroidAAudioAudio,
    AndroidJavaInputAndAAudioOutputAudio,
    Dummy,
    Unknown(i32),
}

impl AudioDeviceModuleAudioLayer {
    pub fn from_raw(value: i32) -> Self {
        unsafe {
            if value == ffi::webrtc_AudioDeviceModule_kPlatformDefaultAudio {
                Self::PlatformDefault
            } else if value == ffi::webrtc_AudioDeviceModule_kWindowsCoreAudio {
                Self::WindowsCoreAudio
            } else if value == ffi::webrtc_AudioDeviceModule_kWindowsCoreAudio2 {
                Self::WindowsCoreAudio2
            } else if value == ffi::webrtc_AudioDeviceModule_kLinuxAlsaAudio {
                Self::LinuxAlsaAudio
            } else if value == ffi::webrtc_AudioDeviceModule_kLinuxPulseAudio {
                Self::LinuxPulseAudio
            } else if value == ffi::webrtc_AudioDeviceModule_kAndroidJavaAudio {
                Self::AndroidJavaAudio
            } else if value == ffi::webrtc_AudioDeviceModule_kAndroidOpenSLESAudio {
                Self::AndroidOpenSLESAudio
            } else if value == ffi::webrtc_AudioDeviceModule_kAndroidJavaInputAndOpenSLESOutputAudio
            {
                Self::AndroidJavaInputAndOpenSLESOutputAudio
            } else if value == ffi::webrtc_AudioDeviceModule_kAndroidAAudioAudio {
                Self::AndroidAAudioAudio
            } else if value == ffi::webrtc_AudioDeviceModule_kAndroidJavaInputAndAAudioOutputAudio {
                Self::AndroidJavaInputAndAAudioOutputAudio
            } else if value == ffi::webrtc_AudioDeviceModule_kDummyAudio {
                Self::Dummy
            } else {
                Self::Unknown(value)
            }
        }
    }

    pub fn to_raw(self) -> i32 {
        match self {
            AudioDeviceModuleAudioLayer::PlatformDefault => unsafe {
                ffi::webrtc_AudioDeviceModule_kPlatformDefaultAudio
            },
            AudioDeviceModuleAudioLayer::WindowsCoreAudio => unsafe {
                ffi::webrtc_AudioDeviceModule_kWindowsCoreAudio
            },
            AudioDeviceModuleAudioLayer::WindowsCoreAudio2 => unsafe {
                ffi::webrtc_AudioDeviceModule_kWindowsCoreAudio2
            },
            AudioDeviceModuleAudioLayer::LinuxAlsaAudio => unsafe {
                ffi::webrtc_AudioDeviceModule_kLinuxAlsaAudio
            },
            AudioDeviceModuleAudioLayer::LinuxPulseAudio => unsafe {
                ffi::webrtc_AudioDeviceModule_kLinuxPulseAudio
            },
            AudioDeviceModuleAudioLayer::AndroidJavaAudio => unsafe {
                ffi::webrtc_AudioDeviceModule_kAndroidJavaAudio
            },
            AudioDeviceModuleAudioLayer::AndroidOpenSLESAudio => unsafe {
                ffi::webrtc_AudioDeviceModule_kAndroidOpenSLESAudio
            },
            AudioDeviceModuleAudioLayer::AndroidJavaInputAndOpenSLESOutputAudio => unsafe {
                ffi::webrtc_AudioDeviceModule_kAndroidJavaInputAndOpenSLESOutputAudio
            },
            AudioDeviceModuleAudioLayer::AndroidAAudioAudio => unsafe {
                ffi::webrtc_AudioDeviceModule_kAndroidAAudioAudio
            },
            AudioDeviceModuleAudioLayer::AndroidJavaInputAndAAudioOutputAudio => unsafe {
                ffi::webrtc_AudioDeviceModule_kAndroidJavaInputAndAAudioOutputAudio
            },
            AudioDeviceModuleAudioLayer::Dummy => unsafe {
                ffi::webrtc_AudioDeviceModule_kDummyAudio
            },
            AudioDeviceModuleAudioLayer::Unknown(v) => v,
        }
    }
}

/// webrtc::AudioTransport へのライフタイムを持たないポインタ。
///
/// C++ 側の ADM が所有する transport を [AudioDeviceModuleHandler::register_audio_callback] で受け取り、
/// ハンドラが自身の状態として保持するために使う。C 側の transport がいつまで生存するかはハンドラの
/// 状態からは辿れないため、ライフタイムを持つ借用型 ([AudioTransportRef] / [AudioTransportRefMut])
/// では保持できない。
#[derive(Debug, Clone, Copy)]
pub struct AudioTransportPtr {
    raw: NonNull<ffi::webrtc_AudioTransport>,
}

unsafe impl Send for AudioTransportPtr {}

impl AudioTransportPtr {
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_AudioTransport>) -> Self {
        Self { raw }
    }

    pub fn as_mut_ptr(&self) -> *mut ffi::webrtc_AudioTransport {
        self.raw.as_ptr()
    }

    /// # Safety
    /// `audio_samples` は `n_samples` と `n_bytes_per_sample` に応じた長さの
    /// 有効なメモリを指している必要がある。
    /// `new_mic_level` は書き込み可能なポインタである必要がある。
    #[expect(clippy::too_many_arguments)]
    pub unsafe fn recorded_data_is_available(
        &self,
        audio_samples: *const u8,
        n_samples: usize,
        n_bytes_per_sample: usize,
        n_channels: usize,
        samples_per_sec: u32,
        total_delay_ms: u32,
        clock_drift: i32,
        current_mic_level: u32,
        key_pressed: bool,
        new_mic_level: &mut u32,
        estimated_capture_time_ns: Option<i64>,
    ) -> i32 {
        let estimated_capture_time_ns_value;
        let estimated_capture_time_ns_ptr = match estimated_capture_time_ns {
            Some(value) => {
                estimated_capture_time_ns_value = value;
                &estimated_capture_time_ns_value as *const i64
            }
            None => std::ptr::null(),
        };
        unsafe {
            ffi::webrtc_AudioTransport_RecordedDataIsAvailable(
                self.raw.as_ptr(),
                audio_samples as *const c_void,
                n_samples,
                n_bytes_per_sample,
                n_channels,
                samples_per_sec,
                total_delay_ms,
                clock_drift,
                current_mic_level,
                if key_pressed { 1 } else { 0 },
                new_mic_level as *mut u32,
                estimated_capture_time_ns_ptr,
            )
        }
    }

    /// # Safety
    /// `audio_samples` は `n_samples` と `n_bytes_per_sample` に応じた長さの
    /// 書き込み可能なメモリを指している必要がある。
    /// `n_samples_out` は書き込み可能なポインタである必要がある。
    /// `elapsed_time_ms` と `ntp_time_ms` は null または書き込み可能なポインタである必要がある。
    #[expect(clippy::too_many_arguments)]
    pub unsafe fn need_more_play_data(
        &self,
        n_samples: usize,
        n_bytes_per_sample: usize,
        n_channels: usize,
        samples_per_sec: u32,
        audio_samples: *mut u8,
        n_samples_out: &mut usize,
        elapsed_time_ms: *mut i64,
        ntp_time_ms: *mut i64,
    ) -> i32 {
        unsafe {
            ffi::webrtc_AudioTransport_NeedMorePlayData(
                self.raw.as_ptr(),
                n_samples,
                n_bytes_per_sample,
                n_channels,
                samples_per_sec,
                audio_samples as *mut c_void,
                n_samples_out as *mut usize,
                elapsed_time_ms,
                ntp_time_ms,
            )
        }
    }

    /// # Safety
    /// `audio_data` は `number_of_frames` と `number_of_channels` と `bits_per_sample` に
    /// 応じた長さの書き込み可能なメモリを指している必要がある。
    /// `elapsed_time_ms` と `ntp_time_ms` は null または書き込み可能なポインタである必要がある。
    #[expect(clippy::too_many_arguments)]
    pub unsafe fn pull_render_data(
        &self,
        bits_per_sample: i32,
        sample_rate: i32,
        number_of_channels: usize,
        number_of_frames: usize,
        audio_data: *mut u8,
        elapsed_time_ms: *mut i64,
        ntp_time_ms: *mut i64,
    ) {
        unsafe {
            ffi::webrtc_AudioTransport_PullRenderData(
                self.raw.as_ptr(),
                bits_per_sample,
                sample_rate,
                number_of_channels,
                number_of_frames,
                audio_data as *mut c_void,
                elapsed_time_ms,
                ntp_time_ms,
            )
        }
    }
}

/// webrtc::AudioTransport の借用ラッパー。
#[derive(Debug, Clone, Copy)]
pub struct AudioTransportRef<'a> {
    raw: ConstNonNull<ffi::webrtc_AudioTransport>,
    _marker: PhantomData<&'a ffi::webrtc_AudioTransport>,
}

unsafe impl<'a> Send for AudioTransportRef<'a> {}

impl<'a> AudioTransportRef<'a> {
    pub(crate) fn from_raw(raw: ConstNonNull<ffi::webrtc_AudioTransport>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn as_ptr(&self) -> *const ffi::webrtc_AudioTransport {
        self.raw.as_ptr()
    }
}

/// webrtc::AudioTransport の可変借用ラッパー。
#[derive(Debug)]
pub struct AudioTransportRefMut<'a> {
    raw: NonNull<ffi::webrtc_AudioTransport>,
    _marker: PhantomData<&'a mut ffi::webrtc_AudioTransport>,
    cref: AudioTransportRef<'a>,
}

unsafe impl<'a> Send for AudioTransportRefMut<'a> {}

impl<'a> AudioTransportRefMut<'a> {
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_AudioTransport>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
            cref: AudioTransportRef::from_raw(ConstNonNull::from(raw)),
        }
    }

    pub fn as_mut_ptr(&self) -> *mut ffi::webrtc_AudioTransport {
        self.raw.as_ptr()
    }

    /// # Safety
    /// [AudioTransportPtr::recorded_data_is_available] と同じ前提条件を満たす必要がある。
    #[expect(clippy::too_many_arguments)]
    pub unsafe fn recorded_data_is_available(
        &mut self,
        audio_samples: *const u8,
        n_samples: usize,
        n_bytes_per_sample: usize,
        n_channels: usize,
        samples_per_sec: u32,
        total_delay_ms: u32,
        clock_drift: i32,
        current_mic_level: u32,
        key_pressed: bool,
        new_mic_level: &mut u32,
        estimated_capture_time_ns: Option<i64>,
    ) -> i32 {
        unsafe {
            AudioTransportPtr::from_raw(self.raw).recorded_data_is_available(
                audio_samples,
                n_samples,
                n_bytes_per_sample,
                n_channels,
                samples_per_sec,
                total_delay_ms,
                clock_drift,
                current_mic_level,
                key_pressed,
                new_mic_level,
                estimated_capture_time_ns,
            )
        }
    }

    /// # Safety
    /// [AudioTransportPtr::need_more_play_data] と同じ前提条件を満たす必要がある。
    #[expect(clippy::too_many_arguments)]
    pub unsafe fn need_more_play_data(
        &mut self,
        n_samples: usize,
        n_bytes_per_sample: usize,
        n_channels: usize,
        samples_per_sec: u32,
        audio_samples: *mut u8,
        n_samples_out: &mut usize,
        elapsed_time_ms: *mut i64,
        ntp_time_ms: *mut i64,
    ) -> i32 {
        unsafe {
            AudioTransportPtr::from_raw(self.raw).need_more_play_data(
                n_samples,
                n_bytes_per_sample,
                n_channels,
                samples_per_sec,
                audio_samples,
                n_samples_out,
                elapsed_time_ms,
                ntp_time_ms,
            )
        }
    }

    /// # Safety
    /// [AudioTransportPtr::pull_render_data] と同じ前提条件を満たす必要がある。
    #[expect(clippy::too_many_arguments)]
    pub unsafe fn pull_render_data(
        &mut self,
        bits_per_sample: i32,
        sample_rate: i32,
        number_of_channels: usize,
        number_of_frames: usize,
        audio_data: *mut u8,
        elapsed_time_ms: *mut i64,
        ntp_time_ms: *mut i64,
    ) {
        unsafe {
            AudioTransportPtr::from_raw(self.raw).pull_render_data(
                bits_per_sample,
                sample_rate,
                number_of_channels,
                number_of_frames,
                audio_data,
                elapsed_time_ms,
                ntp_time_ms,
            )
        }
    }

    pub fn as_ref(&self) -> AudioTransportRef<'_> {
        self.cref
    }
}

/// Rust 側でカスタム実装を持てる webrtc::AudioTransport の所有型。
pub struct AudioTransport {
    raw: NonNull<ffi::webrtc_AudioTransport>,
}

unsafe impl Send for AudioTransport {}

impl AudioTransport {
    pub fn new_with_handler(handler: Box<dyn AudioTransportHandler>) -> Self {
        let user_data = Box::into_raw(Box::new(HandlerState::new(handler))) as *mut c_void;
        let cbs = ffi::webrtc_AudioTransport_cbs {
            RecordedDataIsAvailable: Some(audio_transport_recorded_data_is_available),
            NeedMorePlayData: Some(audio_transport_need_more_play_data),
            PullRenderData: Some(audio_transport_pull_render_data),
            OnDestroy: Some(audio_transport_on_destroy),
        };
        let raw = unsafe {
            create_with_handler::<AudioTransportHandlerState, _>(
                "webrtc_AudioTransport_new",
                user_data,
                |user_data| ffi::webrtc_AudioTransport_new(&cbs, user_data),
            )
        };
        Self { raw }
    }

    pub fn as_ref(&self) -> AudioTransportRef<'_> {
        // Safety: self.raw は AudioTransport の生存中は常に有効です。
        AudioTransportRef::from_raw(ConstNonNull::from(self.raw))
    }

    pub fn as_mut(&mut self) -> AudioTransportRefMut<'_> {
        // Safety: self.raw は AudioTransport の生存中は常に有効です。
        AudioTransportRefMut::from_raw(self.raw)
    }

    /// # Safety
    /// `AudioTransportRef::recorded_data_is_available` と同じ前提条件を満たす必要がある。
    #[expect(clippy::too_many_arguments)]
    pub unsafe fn recorded_data_is_available(
        &mut self,
        audio_samples: *const u8,
        n_samples: usize,
        n_bytes_per_sample: usize,
        n_channels: usize,
        samples_per_sec: u32,
        total_delay_ms: u32,
        clock_drift: i32,
        current_mic_level: u32,
        key_pressed: bool,
        new_mic_level: &mut u32,
        estimated_capture_time_ns: Option<i64>,
    ) -> i32 {
        unsafe {
            self.as_mut().recorded_data_is_available(
                audio_samples,
                n_samples,
                n_bytes_per_sample,
                n_channels,
                samples_per_sec,
                total_delay_ms,
                clock_drift,
                current_mic_level,
                key_pressed,
                new_mic_level,
                estimated_capture_time_ns,
            )
        }
    }

    /// # Safety
    /// `AudioTransportRef::need_more_play_data` と同じ前提条件を満たす必要がある。
    #[expect(clippy::too_many_arguments)]
    pub unsafe fn need_more_play_data(
        &mut self,
        n_samples: usize,
        n_bytes_per_sample: usize,
        n_channels: usize,
        samples_per_sec: u32,
        audio_samples: *mut u8,
        n_samples_out: &mut usize,
        elapsed_time_ms: *mut i64,
        ntp_time_ms: *mut i64,
    ) -> i32 {
        unsafe {
            self.as_mut().need_more_play_data(
                n_samples,
                n_bytes_per_sample,
                n_channels,
                samples_per_sec,
                audio_samples,
                n_samples_out,
                elapsed_time_ms,
                ntp_time_ms,
            )
        }
    }

    /// # Safety
    /// `AudioTransportRef::pull_render_data` と同じ前提条件を満たす必要がある。
    #[expect(clippy::too_many_arguments)]
    pub unsafe fn pull_render_data(
        &mut self,
        bits_per_sample: i32,
        sample_rate: i32,
        number_of_channels: usize,
        number_of_frames: usize,
        audio_data: *mut u8,
        elapsed_time_ms: *mut i64,
        ntp_time_ms: *mut i64,
    ) {
        unsafe {
            self.as_mut().pull_render_data(
                bits_per_sample,
                sample_rate,
                number_of_channels,
                number_of_frames,
                audio_data,
                elapsed_time_ms,
                ntp_time_ms,
            )
        }
    }
}

impl Drop for AudioTransport {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_AudioTransport_delete(self.raw.as_ptr()) };
    }
}

pub trait AudioTransportHandler: Send {
    #[expect(clippy::too_many_arguments)]
    #[expect(unused_variables)]
    fn recorded_data_is_available(
        &mut self,
        audio_samples: *const u8,
        n_samples: usize,
        n_bytes_per_sample: usize,
        n_channels: usize,
        samples_per_sec: u32,
        total_delay_ms: u32,
        clock_drift: i32,
        current_mic_level: u32,
        key_pressed: bool,
        new_mic_level: &mut u32,
        estimated_capture_time_ns: Option<i64>,
    ) -> i32 {
        0
    }

    #[expect(clippy::too_many_arguments)]
    #[expect(unused_variables)]
    fn need_more_play_data(
        &mut self,
        n_samples: usize,
        n_bytes_per_sample: usize,
        n_channels: usize,
        samples_per_sec: u32,
        audio_samples: *mut u8,
        n_samples_out: &mut usize,
        elapsed_time_ms: *mut i64,
        ntp_time_ms: *mut i64,
    ) -> i32 {
        0
    }

    #[expect(clippy::too_many_arguments)]
    #[expect(unused_variables)]
    fn pull_render_data(
        &mut self,
        bits_per_sample: i32,
        sample_rate: i32,
        number_of_channels: usize,
        number_of_frames: usize,
        audio_data: *mut u8,
        elapsed_time_ms: *mut i64,
        ntp_time_ms: *mut i64,
    ) {
    }
}

type AudioTransportHandlerState = HandlerState<dyn AudioTransportHandler>;

unsafe extern "C" fn audio_transport_on_destroy(user_data: *mut c_void) {
    unsafe {
        destroy_handler::<AudioTransportHandlerState>("audio_transport_on_destroy", user_data)
    };
}

unsafe extern "C" fn audio_transport_recorded_data_is_available(
    audio_samples: *const c_void,
    n_samples: usize,
    n_bytes_per_sample: usize,
    n_channels: usize,
    samples_per_sec: u32,
    total_delay_ms: u32,
    clock_drift: i32,
    current_mic_level: u32,
    key_pressed: i32,
    new_mic_level: *mut u32,
    estimated_capture_time_ns: *const i64,
    user_data: *mut c_void,
) -> i32 {
    let state = unsafe { &mut *(user_data as *mut AudioTransportHandlerState) };
    if new_mic_level.is_null() {
        return -1;
    }
    let mut new_level = unsafe { *new_mic_level };
    let estimated_capture_time_ns_value = if estimated_capture_time_ns.is_null() {
        None
    } else {
        Some(unsafe { *estimated_capture_time_ns })
    };
    let ret = state.handler.recorded_data_is_available(
        audio_samples as *const u8,
        n_samples,
        n_bytes_per_sample,
        n_channels,
        samples_per_sec,
        total_delay_ms,
        clock_drift,
        current_mic_level,
        key_pressed != 0,
        &mut new_level,
        estimated_capture_time_ns_value,
    );
    unsafe {
        *new_mic_level = new_level;
    }
    ret
}

unsafe extern "C" fn audio_transport_need_more_play_data(
    n_samples: usize,
    n_bytes_per_sample: usize,
    n_channels: usize,
    samples_per_sec: u32,
    audio_samples: *mut c_void,
    n_samples_out: *mut usize,
    elapsed_time_ms: *mut i64,
    ntp_time_ms: *mut i64,
    user_data: *mut c_void,
) -> i32 {
    let state = unsafe { &mut *(user_data as *mut AudioTransportHandlerState) };
    if n_samples_out.is_null() {
        return -1;
    }
    let mut n_samples_out_value = unsafe { *n_samples_out };
    let ret = state.handler.need_more_play_data(
        n_samples,
        n_bytes_per_sample,
        n_channels,
        samples_per_sec,
        audio_samples as *mut u8,
        &mut n_samples_out_value,
        elapsed_time_ms,
        ntp_time_ms,
    );
    unsafe {
        *n_samples_out = n_samples_out_value;
    }
    ret
}

unsafe extern "C" fn audio_transport_pull_render_data(
    bits_per_sample: i32,
    sample_rate: i32,
    number_of_channels: usize,
    number_of_frames: usize,
    audio_data: *mut c_void,
    elapsed_time_ms: *mut i64,
    ntp_time_ms: *mut i64,
    user_data: *mut c_void,
) {
    let state = unsafe { &mut *(user_data as *mut AudioTransportHandlerState) };
    state.handler.pull_render_data(
        bits_per_sample,
        sample_rate,
        number_of_channels,
        number_of_frames,
        audio_data as *mut u8,
        elapsed_time_ms,
        ntp_time_ms,
    );
}

#[derive(Debug)]
pub struct AudioParameters {
    raw: NonNull<ffi::webrtc_AudioParameters_unique>,
}

unsafe impl Send for AudioParameters {}

impl AudioParameters {
    pub fn new(sample_rate: i32, channels: usize, frames_per_buffer: usize) -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_AudioParameters_new(sample_rate, channels, frames_per_buffer) },
            "webrtc_AudioParameters_new",
        );
        Self { raw }
    }

    pub fn sample_rate(&self) -> i32 {
        unsafe { ffi::webrtc_AudioParameters_get_sample_rate(self.as_ptr()) }
    }

    pub fn channels(&self) -> usize {
        unsafe { ffi::webrtc_AudioParameters_get_channels(self.as_ptr()) }
    }

    pub fn frames_per_buffer(&self) -> usize {
        unsafe { ffi::webrtc_AudioParameters_get_frames_per_buffer(self.as_ptr()) }
    }

    fn as_ptr(&self) -> *mut ffi::webrtc_AudioParameters {
        unsafe { ffi::webrtc_AudioParameters_unique_get(self.raw.as_ptr()) }
    }

    fn into_raw(self) -> *mut ffi::webrtc_AudioParameters_unique {
        let raw = self.raw.as_ptr();
        std::mem::forget(self);
        raw
    }
}

impl Drop for AudioParameters {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_AudioParameters_unique_delete(self.raw.as_ptr()) };
    }
}

#[derive(Debug)]
pub struct AudioDeviceModuleStats {
    raw: NonNull<ffi::webrtc_AudioDeviceModule_Stats_unique>,
}

unsafe impl Send for AudioDeviceModuleStats {}

impl AudioDeviceModuleStats {
    pub fn new(
        synthesized_samples_duration_s: f64,
        synthesized_samples_events: u64,
        total_samples_duration_s: f64,
        total_playout_delay_s: f64,
        total_samples_count: u64,
    ) -> Self {
        let raw = expect_non_null(
            unsafe {
                ffi::webrtc_AudioDeviceModule_Stats_new(
                    synthesized_samples_duration_s,
                    synthesized_samples_events,
                    total_samples_duration_s,
                    total_playout_delay_s,
                    total_samples_count,
                )
            },
            "webrtc_AudioDeviceModule_Stats_new",
        );
        Self { raw }
    }

    pub fn synthesized_samples_duration_s(&self) -> f64 {
        unsafe {
            ffi::webrtc_AudioDeviceModule_Stats_get_synthesized_samples_duration_s(self.as_ptr())
        }
    }

    pub fn synthesized_samples_events(&self) -> u64 {
        unsafe { ffi::webrtc_AudioDeviceModule_Stats_get_synthesized_samples_events(self.as_ptr()) }
    }

    pub fn total_samples_duration_s(&self) -> f64 {
        unsafe { ffi::webrtc_AudioDeviceModule_Stats_get_total_samples_duration_s(self.as_ptr()) }
    }

    pub fn total_playout_delay_s(&self) -> f64 {
        unsafe { ffi::webrtc_AudioDeviceModule_Stats_get_total_playout_delay_s(self.as_ptr()) }
    }

    pub fn total_samples_count(&self) -> u64 {
        unsafe { ffi::webrtc_AudioDeviceModule_Stats_get_total_samples_count(self.as_ptr()) }
    }

    fn as_ptr(&self) -> *mut ffi::webrtc_AudioDeviceModule_Stats {
        unsafe { ffi::webrtc_AudioDeviceModule_Stats_unique_get(self.raw.as_ptr()) }
    }

    fn into_raw(self) -> *mut ffi::webrtc_AudioDeviceModule_Stats_unique {
        let raw = self.raw.as_ptr();
        std::mem::forget(self);
        raw
    }
}

impl Drop for AudioDeviceModuleStats {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_AudioDeviceModule_Stats_unique_delete(self.raw.as_ptr()) };
    }
}

/// Rust 側で実装を差し替えられる webrtc::AudioDeviceModule。
///
/// このトレイトを実装したオブジェクトを [AudioDeviceModule::new_with_handler] に渡して利用する。
/// メソッドは 1 つのスレッドから順に呼ばれるため、ハンドラ自身が排他や直列化を担う必要はない。
///
/// ハンドラのメソッドの実行中に、同じ ADM のメソッドを呼び出してはならない。ハンドラが同じ ADM
/// のハンドルを保持して呼び出すと、そのハンドラを可変参照で借りたまま別のメソッドを実行しようと
/// するため、二重借用の検出によりプロセスが異常終了する。
pub trait AudioDeviceModuleHandler: Send {
    fn active_audio_layer(&self, audio_layer: &mut i32) -> i32 {
        *audio_layer = 0;
        0
    }
    #[expect(unused_variables)]
    fn register_audio_callback(&mut self, audio_transport: Option<AudioTransportPtr>) -> i32 {
        0
    }
    fn init(&mut self) -> i32 {
        0
    }
    fn terminate(&mut self) -> i32 {
        0
    }
    fn initialized(&self) -> bool {
        false
    }
    fn playout_devices(&mut self) -> i16 {
        0
    }
    fn recording_devices(&mut self) -> i16 {
        0
    }
    #[expect(unused_variables)]
    fn playout_device_name(&mut self, index: u16) -> Option<(String, String)> {
        Some((String::new(), String::new()))
    }
    #[expect(unused_variables)]
    fn recording_device_name(&mut self, index: u16) -> Option<(String, String)> {
        Some((String::new(), String::new()))
    }
    #[expect(unused_variables)]
    fn set_playout_device(&mut self, index: u16) -> i32 {
        0
    }
    #[expect(unused_variables)]
    fn set_playout_device_with_windows_device_type(&mut self, device: i32) -> i32 {
        0
    }
    #[expect(unused_variables)]
    fn set_recording_device(&mut self, index: u16) -> i32 {
        0
    }
    #[expect(unused_variables)]
    fn set_recording_device_with_windows_device_type(&mut self, device: i32) -> i32 {
        0
    }
    fn playout_is_available(&mut self, available: &mut bool) -> i32 {
        *available = false;
        0
    }
    fn init_playout(&mut self) -> i32 {
        0
    }
    fn playout_is_initialized(&self) -> bool {
        true
    }
    fn recording_is_available(&mut self, available: &mut bool) -> i32 {
        *available = false;
        0
    }
    fn init_recording(&mut self) -> i32 {
        0
    }
    fn recording_is_initialized(&self) -> bool {
        true
    }
    fn start_playout(&mut self) -> i32 {
        0
    }
    fn stop_playout(&mut self) -> i32 {
        0
    }
    fn playing(&self) -> bool {
        false
    }
    fn start_recording(&mut self) -> i32 {
        0
    }
    fn stop_recording(&mut self) -> i32 {
        0
    }
    fn recording(&self) -> bool {
        false
    }
    fn init_speaker(&mut self) -> i32 {
        0
    }
    fn speaker_is_initialized(&self) -> bool {
        true
    }
    fn init_microphone(&mut self) -> i32 {
        0
    }
    fn microphone_is_initialized(&self) -> bool {
        true
    }
    fn speaker_volume_is_available(&mut self, available: &mut bool) -> i32 {
        *available = false;
        0
    }
    #[expect(unused_variables)]
    fn set_speaker_volume(&mut self, volume: u32) -> i32 {
        0
    }
    fn speaker_volume(&self, volume: &mut u32) -> i32 {
        *volume = 0;
        0
    }
    fn max_speaker_volume(&self, volume: &mut u32) -> i32 {
        *volume = 0;
        0
    }
    fn min_speaker_volume(&self, volume: &mut u32) -> i32 {
        *volume = 0;
        0
    }
    fn microphone_volume_is_available(&mut self, available: &mut bool) -> i32 {
        *available = false;
        0
    }
    #[expect(unused_variables)]
    fn set_microphone_volume(&mut self, volume: u32) -> i32 {
        0
    }
    fn microphone_volume(&self, volume: &mut u32) -> i32 {
        *volume = 0;
        0
    }
    fn max_microphone_volume(&self, volume: &mut u32) -> i32 {
        *volume = 0;
        0
    }
    fn min_microphone_volume(&self, volume: &mut u32) -> i32 {
        *volume = 0;
        0
    }
    fn speaker_mute_is_available(&mut self, available: &mut bool) -> i32 {
        *available = false;
        0
    }
    #[expect(unused_variables)]
    fn set_speaker_mute(&mut self, enable: bool) -> i32 {
        0
    }
    fn speaker_mute(&self, enabled: &mut bool) -> i32 {
        *enabled = false;
        0
    }
    fn microphone_mute_is_available(&mut self, available: &mut bool) -> i32 {
        *available = false;
        0
    }
    #[expect(unused_variables)]
    fn set_microphone_mute(&mut self, enable: bool) -> i32 {
        0
    }
    fn microphone_mute(&self, enabled: &mut bool) -> i32 {
        *enabled = false;
        0
    }
    fn stereo_playout_is_available(&self, available: &mut bool) -> i32 {
        *available = false;
        0
    }
    #[expect(unused_variables)]
    fn set_stereo_playout(&mut self, enable: bool) -> i32 {
        0
    }
    fn stereo_playout(&self, enabled: &mut bool) -> i32 {
        *enabled = false;
        0
    }
    fn stereo_recording_is_available(&self, available: &mut bool) -> i32 {
        *available = false;
        0
    }
    #[expect(unused_variables)]
    fn set_stereo_recording(&mut self, enable: bool) -> i32 {
        0
    }
    fn stereo_recording(&self, enabled: &mut bool) -> i32 {
        *enabled = false;
        0
    }
    fn playout_delay(&self, delay_ms: &mut u16) -> i32 {
        *delay_ms = 0;
        0
    }
    fn built_in_aec_is_available(&self) -> bool {
        false
    }
    fn built_in_agc_is_available(&self) -> bool {
        false
    }
    fn built_in_ns_is_available(&self) -> bool {
        false
    }
    #[expect(unused_variables)]
    fn enable_built_in_aec(&mut self, enable: bool) -> i32 {
        -1
    }
    #[expect(unused_variables)]
    fn enable_built_in_agc(&mut self, enable: bool) -> i32 {
        -1
    }
    #[expect(unused_variables)]
    fn enable_built_in_ns(&mut self, enable: bool) -> i32 {
        -1
    }
    fn get_playout_underrun_count(&self) -> i32 {
        -1
    }
    fn get_playout_audio_parameters(&self, params: &mut Option<AudioParameters>) -> i32 {
        *params = None;
        -1
    }
    fn get_record_audio_parameters(&self, params: &mut Option<AudioParameters>) -> i32 {
        *params = None;
        -1
    }
    fn get_stats(&self) -> Option<AudioDeviceModuleStats> {
        None
    }
}

/// ADM ハンドラの状態。
///
/// ハンドラを `RefCell` で保持して再入を検出するため、他のハンドラが使う [HandlerState] ではなく
/// この型を定義する。
struct AudioDeviceModuleHandlerState {
    handler: RefCell<Box<dyn AudioDeviceModuleHandler>>,
}

impl AudioDeviceModuleHandlerState {
    fn new(handler: Box<dyn AudioDeviceModuleHandler>) -> Self {
        Self {
            handler: RefCell::new(handler),
        }
    }
}

fn bool_to_i32(value: bool) -> i32 {
    if value { 1 } else { 0 }
}

fn bool_from_i32(value: i32) -> bool {
    value != 0
}

fn write_c_string(dest: &mut [c_char], value: &str) {
    dest.fill(0);
    if dest.is_empty() {
        return;
    }
    let bytes = value.as_bytes();
    let len = bytes.len().min(dest.len() - 1);
    for (out, src) in dest[..len].iter_mut().zip(bytes.iter()) {
        *out = *src as c_char;
    }
}

fn write_i32(out: *mut i32, value: i32) {
    if out.is_null() {
        return;
    }
    unsafe {
        *out = value;
    }
}

fn write_u32(out: *mut u32, value: u32) {
    if out.is_null() {
        return;
    }
    unsafe {
        *out = value;
    }
}

fn write_u16(out: *mut u16, value: u16) {
    if out.is_null() {
        return;
    }
    unsafe {
        *out = value;
    }
}

/// `user_data` が指す ADM ハンドラを可変参照で借りる。
///
/// `const` ではないメソッドを実行する trampoline が先頭で呼び出す。既に別の trampoline が
/// ハンドラを借りている場合は panic する。
///
/// # Safety
///
/// `user_data` は `Box::into_raw` で変換した `Box<AudioDeviceModuleHandlerState>` の
/// 生ポインタであり有効なメモリを指していること。返り値は `'static` だが、その生存期間は
/// `user_data` が指す状態の生存期間に限られる。trampoline の FFI 呼び出し 1 回の中で使い切ること。
unsafe fn adm_state_mut(
    user_data: *mut c_void,
) -> RefMut<'static, Box<dyn AudioDeviceModuleHandler>> {
    unsafe { &*(user_data as *const AudioDeviceModuleHandlerState) }
        .handler
        .borrow_mut()
}

/// `user_data` が指す ADM ハンドラを共有参照で借りる。
///
/// `const` なメソッドを実行する trampoline が先頭で呼び出す。ハンドラを可変参照で借りている
/// 最中に呼び出した場合は panic する。
///
/// # Safety
///
/// `user_data` は `Box::into_raw` で変換した `Box<AudioDeviceModuleHandlerState>` の
/// 生ポインタであり有効なメモリを指していること。返り値は `'static` だが、その生存期間は
/// `user_data` が指す状態の生存期間に限られる。trampoline の FFI 呼び出し 1 回の中で使い切ること。
unsafe fn adm_state(user_data: *mut c_void) -> Ref<'static, Box<dyn AudioDeviceModuleHandler>> {
    unsafe { &*(user_data as *const AudioDeviceModuleHandlerState) }
        .handler
        .borrow()
}

unsafe extern "C" fn adm_active_audio_layer(audio_layer: *mut i32, user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    let mut value = if audio_layer.is_null() {
        0
    } else {
        unsafe { *audio_layer }
    };
    let ret = state.active_audio_layer(&mut value);
    write_i32(audio_layer, value);
    ret
}

unsafe extern "C" fn adm_register_audio_callback(
    audio_transport: *mut ffi::webrtc_AudioTransport,
    user_data: *mut c_void,
) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    let transport = NonNull::new(audio_transport).map(AudioTransportPtr::from_raw);
    state.register_audio_callback(transport)
}

unsafe extern "C" fn adm_init(user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.init()
}

unsafe extern "C" fn adm_terminate(user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.terminate()
}

unsafe extern "C" fn adm_initialized(user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    bool_to_i32(state.initialized())
}

unsafe extern "C" fn adm_playout_devices(user_data: *mut c_void) -> i16 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.playout_devices()
}

unsafe extern "C" fn adm_recording_devices(user_data: *mut c_void) -> i16 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.recording_devices()
}

fn handle_device_name(
    device_info: Option<(String, String)>,
    name: *mut c_char,
    guid: *mut c_char,
) -> i32 {
    let (name_value, guid_value) = match device_info {
        Some(value) => value,
        None => return -1,
    };
    if name.is_null() || guid.is_null() {
        return -1;
    }
    let name_buf: &mut [c_char] = unsafe { slice::from_raw_parts_mut(name, 128) };
    let guid_buf: &mut [c_char] = unsafe { slice::from_raw_parts_mut(guid, 128) };
    write_c_string(name_buf, &name_value);
    write_c_string(guid_buf, &guid_value);
    0
}

unsafe extern "C" fn adm_playout_device_name(
    index: u16,
    name: *mut c_char,
    guid: *mut c_char,
    user_data: *mut c_void,
) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    handle_device_name(state.playout_device_name(index), name, guid)
}

unsafe extern "C" fn adm_recording_device_name(
    index: u16,
    name: *mut c_char,
    guid: *mut c_char,
    user_data: *mut c_void,
) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    handle_device_name(state.recording_device_name(index), name, guid)
}

unsafe extern "C" fn adm_set_playout_device(index: u16, user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.set_playout_device(index)
}

unsafe extern "C" fn adm_set_playout_device_with_windows_device_type(
    device: i32,
    user_data: *mut c_void,
) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.set_playout_device_with_windows_device_type(device)
}

unsafe extern "C" fn adm_set_recording_device(index: u16, user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.set_recording_device(index)
}

unsafe extern "C" fn adm_set_recording_device_with_windows_device_type(
    device: i32,
    user_data: *mut c_void,
) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.set_recording_device_with_windows_device_type(device)
}

unsafe extern "C" fn adm_playout_is_available(available: *mut i32, user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    let mut value = false;
    let ret = state.playout_is_available(&mut value);
    write_i32(available, bool_to_i32(value));
    ret
}

unsafe extern "C" fn adm_init_playout(user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.init_playout()
}

unsafe extern "C" fn adm_playout_is_initialized(user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    bool_to_i32(state.playout_is_initialized())
}

unsafe extern "C" fn adm_recording_is_available(
    available: *mut i32,
    user_data: *mut c_void,
) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    let mut value = false;
    let ret = state.recording_is_available(&mut value);
    write_i32(available, bool_to_i32(value));
    ret
}

unsafe extern "C" fn adm_init_recording(user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.init_recording()
}

unsafe extern "C" fn adm_recording_is_initialized(user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    bool_to_i32(state.recording_is_initialized())
}

unsafe extern "C" fn adm_start_playout(user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.start_playout()
}

unsafe extern "C" fn adm_stop_playout(user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.stop_playout()
}

unsafe extern "C" fn adm_playing(user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    bool_to_i32(state.playing())
}

unsafe extern "C" fn adm_start_recording(user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.start_recording()
}

unsafe extern "C" fn adm_stop_recording(user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.stop_recording()
}

unsafe extern "C" fn adm_recording(user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    bool_to_i32(state.recording())
}

unsafe extern "C" fn adm_init_speaker(user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.init_speaker()
}

unsafe extern "C" fn adm_speaker_is_initialized(user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    bool_to_i32(state.speaker_is_initialized())
}

unsafe extern "C" fn adm_init_microphone(user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.init_microphone()
}

unsafe extern "C" fn adm_microphone_is_initialized(user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    bool_to_i32(state.microphone_is_initialized())
}

unsafe extern "C" fn adm_speaker_volume_is_available(
    available: *mut i32,
    user_data: *mut c_void,
) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    let mut value = false;
    let ret = state.speaker_volume_is_available(&mut value);
    write_i32(available, bool_to_i32(value));
    ret
}

unsafe extern "C" fn adm_set_speaker_volume(volume: u32, user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.set_speaker_volume(volume)
}

unsafe extern "C" fn adm_speaker_volume(volume: *mut u32, user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    let mut value = 0;
    let ret = state.speaker_volume(&mut value);
    write_u32(volume, value);
    ret
}

unsafe extern "C" fn adm_max_speaker_volume(volume: *mut u32, user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    let mut value = 0;
    let ret = state.max_speaker_volume(&mut value);
    write_u32(volume, value);
    ret
}

unsafe extern "C" fn adm_min_speaker_volume(volume: *mut u32, user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    let mut value = 0;
    let ret = state.min_speaker_volume(&mut value);
    write_u32(volume, value);
    ret
}

unsafe extern "C" fn adm_microphone_volume_is_available(
    available: *mut i32,
    user_data: *mut c_void,
) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    let mut value = false;
    let ret = state.microphone_volume_is_available(&mut value);
    write_i32(available, bool_to_i32(value));
    ret
}

unsafe extern "C" fn adm_set_microphone_volume(volume: u32, user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.set_microphone_volume(volume)
}

unsafe extern "C" fn adm_microphone_volume(volume: *mut u32, user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    let mut value = 0;
    let ret = state.microphone_volume(&mut value);
    write_u32(volume, value);
    ret
}

unsafe extern "C" fn adm_max_microphone_volume(volume: *mut u32, user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    let mut value = 0;
    let ret = state.max_microphone_volume(&mut value);
    write_u32(volume, value);
    ret
}

unsafe extern "C" fn adm_min_microphone_volume(volume: *mut u32, user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    let mut value = 0;
    let ret = state.min_microphone_volume(&mut value);
    write_u32(volume, value);
    ret
}

unsafe extern "C" fn adm_speaker_mute_is_available(
    available: *mut i32,
    user_data: *mut c_void,
) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    let mut value = false;
    let ret = state.speaker_mute_is_available(&mut value);
    write_i32(available, bool_to_i32(value));
    ret
}

unsafe extern "C" fn adm_set_speaker_mute(enable: i32, user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.set_speaker_mute(bool_from_i32(enable))
}

unsafe extern "C" fn adm_speaker_mute(enabled: *mut i32, user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    let mut value = false;
    let ret = state.speaker_mute(&mut value);
    write_i32(enabled, bool_to_i32(value));
    ret
}

unsafe extern "C" fn adm_microphone_mute_is_available(
    available: *mut i32,
    user_data: *mut c_void,
) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    let mut value = false;
    let ret = state.microphone_mute_is_available(&mut value);
    write_i32(available, bool_to_i32(value));
    ret
}

unsafe extern "C" fn adm_set_microphone_mute(enable: i32, user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.set_microphone_mute(bool_from_i32(enable))
}

unsafe extern "C" fn adm_microphone_mute(enabled: *mut i32, user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    let mut value = false;
    let ret = state.microphone_mute(&mut value);
    write_i32(enabled, bool_to_i32(value));
    ret
}

unsafe extern "C" fn adm_stereo_playout_is_available(
    available: *mut i32,
    user_data: *mut c_void,
) -> i32 {
    let state = unsafe { adm_state(user_data) };
    let mut value = false;
    let ret = state.stereo_playout_is_available(&mut value);
    write_i32(available, bool_to_i32(value));
    ret
}

unsafe extern "C" fn adm_set_stereo_playout(enable: i32, user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.set_stereo_playout(bool_from_i32(enable))
}

unsafe extern "C" fn adm_stereo_playout(enabled: *mut i32, user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    let mut value = false;
    let ret = state.stereo_playout(&mut value);
    write_i32(enabled, bool_to_i32(value));
    ret
}

unsafe extern "C" fn adm_stereo_recording_is_available(
    available: *mut i32,
    user_data: *mut c_void,
) -> i32 {
    let state = unsafe { adm_state(user_data) };
    let mut value = false;
    let ret = state.stereo_recording_is_available(&mut value);
    write_i32(available, bool_to_i32(value));
    ret
}

unsafe extern "C" fn adm_set_stereo_recording(enable: i32, user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.set_stereo_recording(bool_from_i32(enable))
}

unsafe extern "C" fn adm_stereo_recording(enabled: *mut i32, user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    let mut value = false;
    let ret = state.stereo_recording(&mut value);
    write_i32(enabled, bool_to_i32(value));
    ret
}

unsafe extern "C" fn adm_playout_delay(delay_ms: *mut u16, user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    let mut value = 0u16;
    let ret = state.playout_delay(&mut value);
    write_u16(delay_ms, value);
    ret
}

unsafe extern "C" fn adm_built_in_aec_is_available(user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    bool_to_i32(state.built_in_aec_is_available())
}

unsafe extern "C" fn adm_built_in_agc_is_available(user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    bool_to_i32(state.built_in_agc_is_available())
}

unsafe extern "C" fn adm_built_in_ns_is_available(user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    bool_to_i32(state.built_in_ns_is_available())
}

unsafe extern "C" fn adm_enable_built_in_aec(enable: i32, user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.enable_built_in_aec(bool_from_i32(enable))
}

unsafe extern "C" fn adm_enable_built_in_agc(enable: i32, user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.enable_built_in_agc(bool_from_i32(enable))
}

unsafe extern "C" fn adm_enable_built_in_ns(enable: i32, user_data: *mut c_void) -> i32 {
    let mut state = unsafe { adm_state_mut(user_data) };
    state.enable_built_in_ns(bool_from_i32(enable))
}

unsafe extern "C" fn adm_get_playout_underrun_count(user_data: *mut c_void) -> i32 {
    let state = unsafe { adm_state(user_data) };
    state.get_playout_underrun_count()
}

unsafe extern "C" fn adm_get_playout_audio_parameters(
    out_params: *mut *mut ffi::webrtc_AudioParameters_unique,
    user_data: *mut c_void,
) -> i32 {
    let state = unsafe { adm_state(user_data) };
    let mut params = None;
    let ret = state.get_playout_audio_parameters(&mut params);
    if ret != 0 {
        return ret;
    }
    let params = match params {
        Some(params) => params,
        None => return -1,
    };
    assert!(
        !out_params.is_null(),
        "adm_get_playout_audio_parameters: out_params is null"
    );
    unsafe {
        *out_params = params.into_raw();
    }
    0
}

unsafe extern "C" fn adm_get_record_audio_parameters(
    out_params: *mut *mut ffi::webrtc_AudioParameters_unique,
    user_data: *mut c_void,
) -> i32 {
    let state = unsafe { adm_state(user_data) };
    let mut params = None;
    let ret = state.get_record_audio_parameters(&mut params);
    if ret != 0 {
        return ret;
    }
    let params = match params {
        Some(params) => params,
        None => return -1,
    };
    assert!(
        !out_params.is_null(),
        "adm_get_record_audio_parameters: out_params is null"
    );
    unsafe {
        *out_params = params.into_raw();
    }
    0
}

unsafe extern "C" fn adm_get_stats(
    out_stats: *mut *mut ffi::webrtc_AudioDeviceModule_Stats_unique,
    user_data: *mut c_void,
) -> i32 {
    let state = unsafe { adm_state(user_data) };
    let stats = match state.get_stats() {
        Some(stats) => stats,
        None => return 0,
    };
    assert!(!out_stats.is_null(), "adm_get_stats: out_stats is null");
    unsafe {
        *out_stats = stats.into_raw();
    }
    1
}

unsafe extern "C" fn adm_on_destroy(user_data: *mut c_void) {
    unsafe { destroy_handler::<AudioDeviceModuleHandlerState>("adm_on_destroy", user_data) };
}
