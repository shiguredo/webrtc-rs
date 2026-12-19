#pragma once

#include <stddef.h>
#include <stdint.h>

#include "../api/audio/audio_frame.h"
#include "../common.h"
#include "../common_audio/resampler/include/push_resampler.h"

#if defined(__cplusplus)
extern "C" {
#endif

// -------------------------
// webrtc::voe::RemixAndResample
// -------------------------

// webrtc::AudioFrame を受け取る webrtc::voe::RemixAndResample() を呼ぶ。
// 変換元フレームと変換先フレームは、それぞれのサンプルレートで 10 ms 分の
// サンプル数を保持していなければならない。
// 変換後のフレームは dst_frame のサンプルレートとチャネル数に合わせられる。
// src_frame の timestamp_ / elapsed_time_ms_ / ntp_time_ms_ は dst_frame へ
// コピーされる。
WEBRTC_EXPORT void webrtc_voe_RemixAndResample(
    const struct webrtc_AudioFrame* src_frame,
    struct webrtc_PushResamplerInt16* resampler,
    struct webrtc_AudioFrame* dst_frame);
// InterleavedView を受け取る webrtc::voe::RemixAndResample() を呼ぶ。
// 入力サンプルと変換先フレームは、それぞれのサンプルレートで 10 ms 分の
// サンプル数を保持していなければならない。
// 変換後のフレームは dst_frame のサンプルレートとチャネル数に合わせられる。
WEBRTC_EXPORT void webrtc_voe_RemixAndResampleWithInterleavedView(
    const int16_t* src_data,
    size_t src_samples_per_channel,
    size_t src_num_channels,
    int sample_rate_hz,
    struct webrtc_PushResamplerInt16* resampler,
    struct webrtc_AudioFrame* dst_frame);

#if defined(__cplusplus)
}
#endif
