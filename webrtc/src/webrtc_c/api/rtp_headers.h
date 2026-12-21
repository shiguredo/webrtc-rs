#pragma once

#include <stdint.h>

#include "../common.h"

#if defined(__cplusplus)
extern "C" {
#endif

// -------------------------
// webrtc::AbsoluteCaptureTime
// -------------------------

struct webrtc_AbsoluteCaptureTime;
WEBRTC_EXPORT struct webrtc_AbsoluteCaptureTime*
webrtc_AbsoluteCaptureTime_new();
WEBRTC_EXPORT void webrtc_AbsoluteCaptureTime_delete(
    struct webrtc_AbsoluteCaptureTime* self);
// パケットに含まれる最初の音声または映像フレームがキャプチャされた NTP 時刻
// (UQ32.32)。
WEBRTC_EXPORT uint64_t
webrtc_AbsoluteCaptureTime_get_absolute_capture_timestamp(
    const struct webrtc_AbsoluteCaptureTime* self);
WEBRTC_EXPORT void webrtc_AbsoluteCaptureTime_set_absolute_capture_timestamp(
    struct webrtc_AbsoluteCaptureTime* self,
    uint64_t absolute_capture_timestamp);
// 送信側が推定した、送信側の NTP クロックとキャプチャ側の NTP クロックの差。
// 符号付き 2 の補数の Q32.32 (上位 32 bit が秒、下位 32 bit が小数) で、
// キャプチャ側の NTP クロック = 送信側の NTP クロック + この値 の関係になる。
// 未設定の場合は out_has に 0 を設定する。
WEBRTC_EXPORT void
webrtc_AbsoluteCaptureTime_get_estimated_capture_clock_offset(
    const struct webrtc_AbsoluteCaptureTime* self,
    int* out_has,
    int64_t* out_value);
WEBRTC_EXPORT void
webrtc_AbsoluteCaptureTime_set_estimated_capture_clock_offset(
    struct webrtc_AbsoluteCaptureTime* self,
    int has,
    const int64_t* value);

#if defined(__cplusplus)
}
#endif
