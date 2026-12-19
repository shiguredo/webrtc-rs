#pragma once

#include "../../../common.h"

#if defined(__cplusplus)
extern "C" {
#endif

// -------------------------
// webrtc::AvailableCpuFeatures
// -------------------------

struct webrtc_AvailableCpuFeatures;

// webrtc_GetAvailableCpuFeatures() などで生成したインスタンスを解放する。
WEBRTC_EXPORT void webrtc_AvailableCpuFeatures_delete(
    struct webrtc_AvailableCpuFeatures* self);

// SSE2 が利用可能かどうか。
WEBRTC_EXPORT int webrtc_AvailableCpuFeatures_get_sse2(
    const struct webrtc_AvailableCpuFeatures* self);
// AVX2 が利用可能かどうか。
WEBRTC_EXPORT int webrtc_AvailableCpuFeatures_get_avx2(
    const struct webrtc_AvailableCpuFeatures* self);
// NEON が利用可能かどうか。
WEBRTC_EXPORT int webrtc_AvailableCpuFeatures_get_neon(
    const struct webrtc_AvailableCpuFeatures* self);

// 実行環境で利用可能な CPU 機能を返す。
// 返されたインスタンスは webrtc_AvailableCpuFeatures_delete() で解放すること。
WEBRTC_EXPORT struct webrtc_AvailableCpuFeatures*
webrtc_GetAvailableCpuFeatures();
// すべての CPU 機能フラグを false にした値を返す。
// 返されたインスタンスは webrtc_AvailableCpuFeatures_delete() で解放すること。
WEBRTC_EXPORT struct webrtc_AvailableCpuFeatures*
webrtc_NoAvailableCpuFeatures();

#if defined(__cplusplus)
}
#endif
