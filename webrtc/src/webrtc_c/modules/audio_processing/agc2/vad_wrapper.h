#pragma once

#include <stddef.h>

#include "../../../common.h"
#include "cpu_features.h"

#if defined(__cplusplus)
extern "C" {
#endif

// -------------------------
// webrtc::VoiceActivityDetectorWrapper
// -------------------------

struct webrtc_VoiceActivityDetectorWrapper;

// デフォルトの VAD を利用するインスタンスを生成する。
// 生成したインスタンスは webrtc_VoiceActivityDetectorWrapper_delete() で解放すること。
WEBRTC_EXPORT struct webrtc_VoiceActivityDetectorWrapper*
webrtc_VoiceActivityDetectorWrapper_new(
    const struct webrtc_AvailableCpuFeatures* cpu_features,
    int sample_rate_hz);
// VAD のリセット周期をミリ秒で指定してデフォルトの VAD を利用するインスタンスを生成する。
// vad_reset_period_ms はフレーム長 (10 ms) の倍数で、20 ms 以上でなければならない。
// 生成したインスタンスは webrtc_VoiceActivityDetectorWrapper_delete() で解放すること。
WEBRTC_EXPORT struct webrtc_VoiceActivityDetectorWrapper*
webrtc_VoiceActivityDetectorWrapper_new_with_reset_period(
    int vad_reset_period_ms,
    const struct webrtc_AvailableCpuFeatures* cpu_features,
    int sample_rate_hz);
// webrtc_VoiceActivityDetectorWrapper_new() などで生成したインスタンスを解放する。
WEBRTC_EXPORT void webrtc_VoiceActivityDetectorWrapper_delete(
    struct webrtc_VoiceActivityDetectorWrapper* self);

// channels が指す最初のチャネルを解析し、音声確率を返す。
// channels はチャネルごとのポインタ配列、samples_per_channel は 1 チャネルあたりの
// サンプル数で、生成時に指定したサンプルレートの 10 ms 分でなければならない。
WEBRTC_EXPORT float webrtc_VoiceActivityDetectorWrapper_Analyze(
    struct webrtc_VoiceActivityDetectorWrapper* self,
    const float* const* channels,
    size_t samples_per_channel,
    size_t num_channels);

#if defined(__cplusplus)
}
#endif
