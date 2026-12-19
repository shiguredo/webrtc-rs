//! libwebrtc の `modules/audio_processing` 以下にある機能のラッパー。

use crate::ffi;
use crate::helper::non_null::expect_non_null;
use std::ptr::NonNull;

/// webrtc::AvailableCpuFeatures のラッパー。
///
/// libwebrtc の音声処理が利用する CPU 機能 (SSE2 / AVX2 / NEON) の有無を表す。
/// `get_available_cpu_features()` または `no_available_cpu_features()` で取得する。
pub struct AvailableCpuFeatures {
    raw: NonNull<ffi::webrtc_AvailableCpuFeatures>,
}

unsafe impl Send for AvailableCpuFeatures {}

impl AvailableCpuFeatures {
    /// SSE2 が利用可能かどうか。
    pub fn sse2(&self) -> bool {
        unsafe { ffi::webrtc_AvailableCpuFeatures_get_sse2(self.raw.as_ptr()) != 0 }
    }

    /// AVX2 が利用可能かどうか。
    pub fn avx2(&self) -> bool {
        unsafe { ffi::webrtc_AvailableCpuFeatures_get_avx2(self.raw.as_ptr()) != 0 }
    }

    /// NEON が利用可能かどうか。
    pub fn neon(&self) -> bool {
        unsafe { ffi::webrtc_AvailableCpuFeatures_get_neon(self.raw.as_ptr()) != 0 }
    }

    fn as_ptr(&self) -> *const ffi::webrtc_AvailableCpuFeatures {
        self.raw.as_ptr()
    }
}

impl Drop for AvailableCpuFeatures {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_AvailableCpuFeatures_delete(self.raw.as_ptr()) };
    }
}

/// 実行環境で利用可能な CPU 機能を返す。
pub fn get_available_cpu_features() -> AvailableCpuFeatures {
    let raw = expect_non_null(
        unsafe { ffi::webrtc_GetAvailableCpuFeatures() },
        "webrtc_GetAvailableCpuFeatures",
    );
    AvailableCpuFeatures { raw }
}

/// すべての CPU 機能フラグを false にした値を返す。
pub fn no_available_cpu_features() -> AvailableCpuFeatures {
    let raw = expect_non_null(
        unsafe { ffi::webrtc_NoAvailableCpuFeatures() },
        "webrtc_NoAvailableCpuFeatures",
    );
    AvailableCpuFeatures { raw }
}

/// webrtc::VoiceActivityDetectorWrapper のラッパー。
///
/// 10 ms の音声フレームを解析して音声確率 (0.0 以上 1.0 以下) を返す
/// 単一チャネルの VAD である。音声フレームの最初のチャネルだけが解析される。
pub struct VoiceActivityDetectorWrapper {
    raw: NonNull<ffi::webrtc_VoiceActivityDetectorWrapper>,
}

unsafe impl Send for VoiceActivityDetectorWrapper {}

impl VoiceActivityDetectorWrapper {
    /// デフォルトの VAD を使うインスタンスを生成する。
    ///
    /// `sample_rate_hz` は解析する音声フレームのサンプルレート (Hz) で、
    /// 100 の倍数を指定する。
    pub fn new(cpu_features: &AvailableCpuFeatures, sample_rate_hz: i32) -> Self {
        let raw = expect_non_null(
            unsafe {
                ffi::webrtc_VoiceActivityDetectorWrapper_new(cpu_features.as_ptr(), sample_rate_hz)
            },
            "webrtc_VoiceActivityDetectorWrapper_new",
        );
        Self { raw }
    }

    /// デフォルトの VAD を使い、VAD のリセット周期を指定してインスタンスを生成する。
    ///
    /// `vad_reset_period_ms` は VAD の内部状態をリセットする周期 (ミリ秒) で、
    /// 10 の倍数かつ 20 以上を指定する。
    /// `sample_rate_hz` は解析する音声フレームのサンプルレート (Hz) で、
    /// 100 の倍数を指定する。
    pub fn new_with_reset_period(
        vad_reset_period_ms: i32,
        cpu_features: &AvailableCpuFeatures,
        sample_rate_hz: i32,
    ) -> Self {
        let raw = expect_non_null(
            unsafe {
                ffi::webrtc_VoiceActivityDetectorWrapper_new_with_reset_period(
                    vad_reset_period_ms,
                    cpu_features.as_ptr(),
                    sample_rate_hz,
                )
            },
            "webrtc_VoiceActivityDetectorWrapper_new_with_reset_period",
        );
        Self { raw }
    }

    /// `channels` の最初のチャネルを解析して音声確率を返す。
    ///
    /// `channels` は 1 チャネル以上あり、各チャネルは生成時に指定したサンプルレートの
    /// 10 ms 分のサンプル数を同じだけ持たなければならない。
    pub fn analyze(&mut self, channels: &[&[f32]]) -> f32 {
        let channel_ptrs: Vec<*const f32> =
            channels.iter().map(|channel| channel.as_ptr()).collect();
        let samples_per_channel = channels.first().map_or(0, |channel| channel.len());
        unsafe {
            ffi::webrtc_VoiceActivityDetectorWrapper_Analyze(
                self.raw.as_ptr(),
                channel_ptrs.as_ptr(),
                samples_per_channel,
                channel_ptrs.len(),
            )
        }
    }
}

impl Drop for VoiceActivityDetectorWrapper {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_VoiceActivityDetectorWrapper_delete(self.raw.as_ptr()) };
    }
}
