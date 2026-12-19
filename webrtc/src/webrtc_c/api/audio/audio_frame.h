#pragma once

#include <stddef.h>
#include <stdint.h>

#include "../../common.h"

#if defined(__cplusplus)
extern "C" {
#endif

// -------------------------
// webrtc::AudioFrame
// -------------------------

struct webrtc_AudioFrame;

// webrtc::AudioFrame のインスタンスを生成する。
// サンプルレートとチャネル数は 0 で初期化される。
// 生成直後のフレームはミュートされている。
// 生成したインスタンスは webrtc_AudioFrame_delete() で解放すること。
WEBRTC_EXPORT struct webrtc_AudioFrame* webrtc_AudioFrame_new();
// サンプルレートとチャネル数を指定して webrtc::AudioFrame のインスタンスを生成する。
// samples_per_channel は 10 ms 分のサンプル数で初期化される。
// 生成直後のフレームはミュートされている。
// 生成したインスタンスは webrtc_AudioFrame_delete() で解放すること。
WEBRTC_EXPORT struct webrtc_AudioFrame* webrtc_AudioFrame_new_with_config(
    int sample_rate_hz,
    size_t num_channels);
// webrtc_AudioFrame_new() / webrtc_AudioFrame_new_with_config() で生成した
// インスタンスを解放する。
WEBRTC_EXPORT void webrtc_AudioFrame_delete(struct webrtc_AudioFrame* self);

// 保持できる 16 bit サンプルの最大数を返す。
WEBRTC_EXPORT size_t
webrtc_AudioFrame_max_16bit_samples(const struct webrtc_AudioFrame* self);
// 1 チャネルあたりのサンプル数を返す。
WEBRTC_EXPORT size_t
webrtc_AudioFrame_samples_per_channel(const struct webrtc_AudioFrame* self);
// サンプルレート (Hz) を返す。
WEBRTC_EXPORT int webrtc_AudioFrame_sample_rate_hz(
    const struct webrtc_AudioFrame* self);
// チャネル数を返す。
WEBRTC_EXPORT size_t
webrtc_AudioFrame_num_channels(const struct webrtc_AudioFrame* self);

// インターリーブされたサンプルへの読み取り専用ポインタを返す。
// ミュートされているフレームでは、0 だけが並ぶ静的バッファを指す。
WEBRTC_EXPORT const int16_t* webrtc_AudioFrame_data(
    const struct webrtc_AudioFrame* self);
// webrtc::AudioFrame::data_view() が返す InterleavedView を、サンプルへの
// 読み取り専用ポインタと要素数で返す。out_data と out_size の両方へ書き込む。
// ミュートされているフレームでは、0 だけが並ぶ静的バッファを指す。
WEBRTC_EXPORT void webrtc_AudioFrame_data_view(
    const struct webrtc_AudioFrame* self,
    const int16_t** out_data,
    size_t* out_size);
// インターリーブされたサンプルへの書き込み可能なポインタを返す。
WEBRTC_EXPORT int16_t* webrtc_AudioFrame_mutable_data(
    struct webrtc_AudioFrame* self);
// samples_per_channel と num_channels を更新し、その範囲へ書き込めるようにする。
// webrtc::AudioFrame::mutable_data(samples_per_channel, num_channels) が返す
// InterleavedView を、サンプルへのポインタと要素数で返す。out_data と out_size の
// 両方へ書き込む。
WEBRTC_EXPORT void webrtc_AudioFrame_mutable_data_with_size(
    struct webrtc_AudioFrame* self,
    size_t samples_per_channel,
    size_t num_channels,
    int16_t** out_data,
    size_t* out_size);

// フレームをミュートする。ミュート中の data() は 0 だけを返す。
WEBRTC_EXPORT void webrtc_AudioFrame_Mute(struct webrtc_AudioFrame* self);
// フレームがミュートされているかどうかを返す。
WEBRTC_EXPORT int webrtc_AudioFrame_muted(const struct webrtc_AudioFrame* self);
// src の内容をこのフレームへ複製する。
WEBRTC_EXPORT void webrtc_AudioFrame_CopyFrom(
    struct webrtc_AudioFrame* self,
    const struct webrtc_AudioFrame* src);

// timestamp_ の getter / setter。
WEBRTC_EXPORT uint32_t
webrtc_AudioFrame_get_timestamp(const struct webrtc_AudioFrame* self);
WEBRTC_EXPORT void webrtc_AudioFrame_set_timestamp(
    struct webrtc_AudioFrame* self,
    uint32_t value);
// elapsed_time_ms_ の getter / setter。
WEBRTC_EXPORT int64_t
webrtc_AudioFrame_get_elapsed_time_ms(const struct webrtc_AudioFrame* self);
WEBRTC_EXPORT void webrtc_AudioFrame_set_elapsed_time_ms(
    struct webrtc_AudioFrame* self,
    int64_t value);
// ntp_time_ms_ の getter / setter。
WEBRTC_EXPORT int64_t
webrtc_AudioFrame_get_ntp_time_ms(const struct webrtc_AudioFrame* self);
WEBRTC_EXPORT void webrtc_AudioFrame_set_ntp_time_ms(
    struct webrtc_AudioFrame* self,
    int64_t value);

#if defined(__cplusplus)
}
#endif
