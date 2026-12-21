#pragma once

#include "../common.h"
#include "rtp_packet_info.h"

#if defined(__cplusplus)
extern "C" {
#endif

// -------------------------
// webrtc::RtpPacketInfos
// -------------------------

struct webrtc_RtpPacketInfos;
// entries の内容をコピーして生成する。生成後は entries を破棄してよい。
WEBRTC_EXPORT struct webrtc_RtpPacketInfos* webrtc_RtpPacketInfos_new(
    const struct webrtc_RtpPacketInfo_vector* entries);
WEBRTC_EXPORT void webrtc_RtpPacketInfos_delete(
    struct webrtc_RtpPacketInfos* self);
WEBRTC_EXPORT int webrtc_RtpPacketInfos_size(
    const struct webrtc_RtpPacketInfos* self);
WEBRTC_EXPORT int webrtc_RtpPacketInfos_empty(
    const struct webrtc_RtpPacketInfos* self);
// index の要素への借用を返す。返した参照は self の生存中のみ有効。
WEBRTC_EXPORT const struct webrtc_RtpPacketInfo* webrtc_RtpPacketInfos_get(
    const struct webrtc_RtpPacketInfos* self,
    int index);

#if defined(__cplusplus)
}
#endif
