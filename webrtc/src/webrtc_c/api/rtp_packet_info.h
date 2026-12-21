#pragma once

#include <stdint.h>

#include "../common.h"
#include "../std.h"
#include "rtp_headers.h"

#if defined(__cplusplus)
extern "C" {
#endif

// -------------------------
// webrtc::RtpPacketInfo
// -------------------------

struct webrtc_RtpPacketInfo;
WEBRTC_EXPORT struct webrtc_RtpPacketInfo* webrtc_RtpPacketInfo_new();
WEBRTC_EXPORT void webrtc_RtpPacketInfo_delete(
    struct webrtc_RtpPacketInfo* self);

WEBRTC_EXPORT uint32_t
webrtc_RtpPacketInfo_ssrc(const struct webrtc_RtpPacketInfo* self);
WEBRTC_EXPORT void webrtc_RtpPacketInfo_set_ssrc(
    struct webrtc_RtpPacketInfo* self,
    uint32_t value);

WEBRTC_EXPORT uint16_t
webrtc_RtpPacketInfo_sequence_number(const struct webrtc_RtpPacketInfo* self);
WEBRTC_EXPORT void webrtc_RtpPacketInfo_set_sequence_number(
    struct webrtc_RtpPacketInfo* self,
    uint16_t value);

// self が保持する vector への借用を返す。返した参照は self の生存中のみ有効。
WEBRTC_EXPORT const struct webrtc_uint32_vector* webrtc_RtpPacketInfo_csrcs(
    const struct webrtc_RtpPacketInfo* self);
WEBRTC_EXPORT void webrtc_RtpPacketInfo_set_csrcs(
    struct webrtc_RtpPacketInfo* self,
    const struct webrtc_uint32_vector* value);

WEBRTC_EXPORT uint32_t
webrtc_RtpPacketInfo_rtp_timestamp(const struct webrtc_RtpPacketInfo* self);
WEBRTC_EXPORT void webrtc_RtpPacketInfo_set_rtp_timestamp(
    struct webrtc_RtpPacketInfo* self,
    uint32_t value);

// パケットを受信した時刻 (int64_t マイクロ秒)。
WEBRTC_EXPORT int64_t
webrtc_RtpPacketInfo_receive_time(const struct webrtc_RtpPacketInfo* self);
WEBRTC_EXPORT void webrtc_RtpPacketInfo_set_receive_time(
    struct webrtc_RtpPacketInfo* self,
    int64_t value);

// audio level ヘッダー拡張の値 (dBov)。値は 0 から 127 の範囲。
// 未設定の場合は out_has に 0 を設定する。
WEBRTC_EXPORT void webrtc_RtpPacketInfo_audio_level(
    const struct webrtc_RtpPacketInfo* self,
    int* out_has,
    uint8_t* out_value);
WEBRTC_EXPORT void webrtc_RtpPacketInfo_set_audio_level(
    struct webrtc_RtpPacketInfo* self,
    int has,
    const uint8_t* value);
// self が保持する値への借用を返す。未設定の場合は out_has に 0 を設定する。
// 返した参照は self の生存中のみ有効。
WEBRTC_EXPORT void webrtc_RtpPacketInfo_absolute_capture_time(
    const struct webrtc_RtpPacketInfo* self,
    int* out_has,
    const struct webrtc_AbsoluteCaptureTime** out_value);
WEBRTC_EXPORT void webrtc_RtpPacketInfo_set_absolute_capture_time(
    struct webrtc_RtpPacketInfo* self,
    int has,
    const struct webrtc_AbsoluteCaptureTime* value);
// ローカルクロックとキャプチャ側クロックの差 (int64_t マイクロ秒)。
// キャプチャ側のクロック = ローカルのクロック + この値 の関係になる。
// 未設定の場合は out_has に 0 を設定する。
WEBRTC_EXPORT void webrtc_RtpPacketInfo_local_capture_clock_offset(
    const struct webrtc_RtpPacketInfo* self,
    int* out_has,
    int64_t* out_value);
WEBRTC_EXPORT void webrtc_RtpPacketInfo_set_local_capture_clock_offset(
    struct webrtc_RtpPacketInfo* self,
    int has,
    const int64_t* value);

WEBRTC_DECLARE_VECTOR(webrtc_RtpPacketInfo);

#if defined(__cplusplus)
}
#endif
