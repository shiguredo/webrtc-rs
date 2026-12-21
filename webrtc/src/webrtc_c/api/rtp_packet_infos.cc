#include "rtp_packet_infos.h"

#include <assert.h>
#include <vector>  // IWYU pragma: keep

// WebRTC
#include <api/rtp_packet_info.h>
#include <api/rtp_packet_infos.h>

#include "../common.h"
#include "rtp_packet_info.h"

extern "C" {

WEBRTC_EXPORT struct webrtc_RtpPacketInfos* webrtc_RtpPacketInfos_new(
    const struct webrtc_RtpPacketInfo_vector* entries) {
  assert(entries != nullptr);
  auto vector =
      reinterpret_cast<const std::vector<webrtc::RtpPacketInfo>*>(entries);
  auto infos = new webrtc::RtpPacketInfos(*vector);
  return reinterpret_cast<struct webrtc_RtpPacketInfos*>(infos);
}

WEBRTC_EXPORT void webrtc_RtpPacketInfos_delete(
    struct webrtc_RtpPacketInfos* self) {
  assert(self != nullptr);
  auto infos = reinterpret_cast<webrtc::RtpPacketInfos*>(self);
  delete infos;
}

WEBRTC_EXPORT int webrtc_RtpPacketInfos_size(
    const struct webrtc_RtpPacketInfos* self) {
  assert(self != nullptr);
  auto infos = reinterpret_cast<const webrtc::RtpPacketInfos*>(self);
  return static_cast<int>(infos->size());
}

WEBRTC_EXPORT int webrtc_RtpPacketInfos_empty(
    const struct webrtc_RtpPacketInfos* self) {
  assert(self != nullptr);
  auto infos = reinterpret_cast<const webrtc::RtpPacketInfos*>(self);
  return infos->empty() ? 1 : 0;
}

WEBRTC_EXPORT const struct webrtc_RtpPacketInfo* webrtc_RtpPacketInfos_get(
    const struct webrtc_RtpPacketInfos* self,
    int index) {
  assert(self != nullptr);
  auto infos = reinterpret_cast<const webrtc::RtpPacketInfos*>(self);
  const auto& info = (*infos)[static_cast<size_t>(index)];
  return reinterpret_cast<const struct webrtc_RtpPacketInfo*>(&info);
}

}  // extern "C"
