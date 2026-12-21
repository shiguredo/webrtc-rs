#include "rtp_packet_info.h"

#include <assert.h>
#include <cstdint>
#include <optional>
#include <vector>  // IWYU pragma: keep

// WebRTC
#include <api/rtp_headers.h>
#include <api/rtp_packet_info.h>
#include <api/units/time_delta.h>
#include <api/units/timestamp.h>

#include "../common.h"
#include "../common.impl.h"
#include "../std.h"
#include "../std.impl.h"

extern "C" {

WEBRTC_EXPORT struct webrtc_RtpPacketInfo* webrtc_RtpPacketInfo_new() {
  auto info = new webrtc::RtpPacketInfo();
  return reinterpret_cast<struct webrtc_RtpPacketInfo*>(info);
}

WEBRTC_EXPORT void webrtc_RtpPacketInfo_delete(
    struct webrtc_RtpPacketInfo* self) {
  assert(self != nullptr);
  auto info = reinterpret_cast<webrtc::RtpPacketInfo*>(self);
  delete info;
}

WEBRTC_EXPORT uint32_t
webrtc_RtpPacketInfo_ssrc(const struct webrtc_RtpPacketInfo* self) {
  assert(self != nullptr);
  auto info = reinterpret_cast<const webrtc::RtpPacketInfo*>(self);
  return info->ssrc();
}

WEBRTC_EXPORT void webrtc_RtpPacketInfo_set_ssrc(
    struct webrtc_RtpPacketInfo* self,
    uint32_t value) {
  assert(self != nullptr);
  auto info = reinterpret_cast<webrtc::RtpPacketInfo*>(self);
  info->set_ssrc(value);
}

WEBRTC_EXPORT uint16_t
webrtc_RtpPacketInfo_sequence_number(const struct webrtc_RtpPacketInfo* self) {
  assert(self != nullptr);
  auto info = reinterpret_cast<const webrtc::RtpPacketInfo*>(self);
  return info->sequence_number();
}

WEBRTC_EXPORT void webrtc_RtpPacketInfo_set_sequence_number(
    struct webrtc_RtpPacketInfo* self,
    uint16_t value) {
  assert(self != nullptr);
  auto info = reinterpret_cast<webrtc::RtpPacketInfo*>(self);
  info->set_sequence_number(value);
}

WEBRTC_EXPORT const struct webrtc_uint32_vector* webrtc_RtpPacketInfo_csrcs(
    const struct webrtc_RtpPacketInfo* self) {
  assert(self != nullptr);
  auto info = reinterpret_cast<const webrtc::RtpPacketInfo*>(self);
  return reinterpret_cast<const struct webrtc_uint32_vector*>(&info->csrcs());
}

WEBRTC_EXPORT void webrtc_RtpPacketInfo_set_csrcs(
    struct webrtc_RtpPacketInfo* self,
    const struct webrtc_uint32_vector* value) {
  assert(self != nullptr);
  assert(value != nullptr);
  auto info = reinterpret_cast<webrtc::RtpPacketInfo*>(self);
  auto csrcs = reinterpret_cast<const std::vector<uint32_t>*>(value);
  info->set_csrcs(*csrcs);
}

WEBRTC_EXPORT uint32_t
webrtc_RtpPacketInfo_rtp_timestamp(const struct webrtc_RtpPacketInfo* self) {
  assert(self != nullptr);
  auto info = reinterpret_cast<const webrtc::RtpPacketInfo*>(self);
  return info->rtp_timestamp();
}

WEBRTC_EXPORT void webrtc_RtpPacketInfo_set_rtp_timestamp(
    struct webrtc_RtpPacketInfo* self,
    uint32_t value) {
  assert(self != nullptr);
  auto info = reinterpret_cast<webrtc::RtpPacketInfo*>(self);
  info->set_rtp_timestamp(value);
}

WEBRTC_EXPORT int64_t
webrtc_RtpPacketInfo_receive_time(const struct webrtc_RtpPacketInfo* self) {
  assert(self != nullptr);
  auto info = reinterpret_cast<const webrtc::RtpPacketInfo*>(self);
  return info->receive_time().us();
}

WEBRTC_EXPORT void webrtc_RtpPacketInfo_set_receive_time(
    struct webrtc_RtpPacketInfo* self,
    int64_t value) {
  assert(self != nullptr);
  auto info = reinterpret_cast<webrtc::RtpPacketInfo*>(self);
  info->set_receive_time(webrtc::Timestamp::Micros(value));
}

WEBRTC_EXPORT void webrtc_RtpPacketInfo_audio_level(
    const struct webrtc_RtpPacketInfo* self,
    int* out_has,
    uint8_t* out_value) {
  assert(self != nullptr);
  auto info = reinterpret_cast<const webrtc::RtpPacketInfo*>(self);
  webrtc_c::OptionalGet(info->audio_level(), out_has, out_value);
}

WEBRTC_EXPORT void webrtc_RtpPacketInfo_set_audio_level(
    struct webrtc_RtpPacketInfo* self,
    int has,
    const uint8_t* value) {
  assert(self != nullptr);
  auto info = reinterpret_cast<webrtc::RtpPacketInfo*>(self);
  std::optional<uint8_t> audio_level;
  webrtc_c::OptionalSet(audio_level, has, value);
  info->set_audio_level(audio_level);
}

WEBRTC_EXPORT void webrtc_RtpPacketInfo_absolute_capture_time(
    const struct webrtc_RtpPacketInfo* self,
    int* out_has,
    const struct webrtc_AbsoluteCaptureTime** out_value) {
  assert(self != nullptr);
  auto info = reinterpret_cast<const webrtc::RtpPacketInfo*>(self);
  // 借用ポインタを返すため、元の optional を指す参照のまま保持する。
  const auto& value = info->absolute_capture_time();
  webrtc_c::OptionalGetAs(value, out_has, out_value, [&]() {
    return reinterpret_cast<const struct webrtc_AbsoluteCaptureTime*>(
        &value.value());
  });
}

WEBRTC_EXPORT void webrtc_RtpPacketInfo_set_absolute_capture_time(
    struct webrtc_RtpPacketInfo* self,
    int has,
    const struct webrtc_AbsoluteCaptureTime* value) {
  assert(self != nullptr);
  auto info = reinterpret_cast<webrtc::RtpPacketInfo*>(self);
  auto capture_time =
      reinterpret_cast<const webrtc::AbsoluteCaptureTime*>(value);
  std::optional<webrtc::AbsoluteCaptureTime> absolute_capture_time;
  webrtc_c::OptionalSet(absolute_capture_time, has, capture_time);
  info->set_absolute_capture_time(absolute_capture_time);
}

WEBRTC_EXPORT void webrtc_RtpPacketInfo_local_capture_clock_offset(
    const struct webrtc_RtpPacketInfo* self,
    int* out_has,
    int64_t* out_value) {
  assert(self != nullptr);
  auto info = reinterpret_cast<const webrtc::RtpPacketInfo*>(self);
  const auto& value = info->local_capture_clock_offset();
  webrtc_c::OptionalGetAs(value, out_has, out_value,
                          [&]() { return value->us(); });
}

WEBRTC_EXPORT void webrtc_RtpPacketInfo_set_local_capture_clock_offset(
    struct webrtc_RtpPacketInfo* self,
    int has,
    const int64_t* value) {
  assert(self != nullptr);
  auto info = reinterpret_cast<webrtc::RtpPacketInfo*>(self);
  std::optional<webrtc::TimeDelta> offset;
  webrtc_c::OptionalSetAs(offset, has, value,
                          [&]() { return webrtc::TimeDelta::Micros(*value); });
  info->set_local_capture_clock_offset(offset);
}

}  // extern "C"

// -------------------------
// std::vector<webrtc::RtpPacketInfo>
// -------------------------

extern "C" {
WEBRTC_DEFINE_VECTOR(webrtc_RtpPacketInfo, webrtc::RtpPacketInfo);
}
