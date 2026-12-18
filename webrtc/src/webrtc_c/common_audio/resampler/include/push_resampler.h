#pragma once

#include <stddef.h>
#include <stdint.h>

#include "../../../common.h"

#if defined(__cplusplus)
extern "C" {
#endif

// -------------------------
// webrtc::PushResampler<int16_t>
// -------------------------

struct webrtc_PushResamplerInt16;

// webrtc::PushResampler<int16_t> のインスタンスを生成する。
// サンプルレート変換の設定は最初の webrtc_PushResamplerInt16_Resample() の
// 引数に合わせて初期化される。
// 生成したインスタンスは webrtc_PushResamplerInt16_delete() で解放すること。
WEBRTC_EXPORT struct webrtc_PushResamplerInt16* webrtc_PushResamplerInt16_new();
// 変換元と変換先の 1 チャネルあたりのサンプル数とチャネル数を指定して
// webrtc::PushResampler<int16_t> のインスタンスを生成する。
// 生成したインスタンスは webrtc_PushResamplerInt16_delete() で解放すること。
WEBRTC_EXPORT struct webrtc_PushResamplerInt16*
webrtc_PushResamplerInt16_new_with_config(size_t src_samples_per_channel,
                                          size_t dst_samples_per_channel,
                                          size_t num_channels);
// webrtc_PushResamplerInt16_new() / webrtc_PushResamplerInt16_new_with_config()
// で生成したインスタンスを解放する。
WEBRTC_EXPORT void webrtc_PushResamplerInt16_delete(
    struct webrtc_PushResamplerInt16* self);

// InterleavedView を受け取る webrtc::PushResampler<int16_t>::Resample() を呼ぶ。
WEBRTC_EXPORT void webrtc_PushResamplerInt16_Resample(
    struct webrtc_PushResamplerInt16* self,
    const int16_t* src_data,
    size_t src_samples_per_channel,
    size_t src_num_channels,
    int16_t* dst_data,
    size_t dst_samples_per_channel,
    size_t dst_num_channels);

#if defined(__cplusplus)
}
#endif
