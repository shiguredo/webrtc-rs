#include "rtp_headers.h"

#include <assert.h>
#include <cstdint>
#include <optional>

// WebRTC
#include <api/rtp_headers.h>

#include "../common.h"
#include "../std.h"
#include "../std.impl.h"

extern "C" {

WEBRTC_EXPORT struct webrtc_AbsoluteCaptureTime*
webrtc_AbsoluteCaptureTime_new() {
  auto value = new webrtc::AbsoluteCaptureTime();
  return reinterpret_cast<struct webrtc_AbsoluteCaptureTime*>(value);
}

WEBRTC_EXPORT void webrtc_AbsoluteCaptureTime_delete(
    struct webrtc_AbsoluteCaptureTime* self) {
  assert(self != nullptr);
  auto value = reinterpret_cast<webrtc::AbsoluteCaptureTime*>(self);
  delete value;
}

WEBRTC_EXPORT uint64_t
webrtc_AbsoluteCaptureTime_get_absolute_capture_timestamp(
    const struct webrtc_AbsoluteCaptureTime* self) {
  assert(self != nullptr);
  auto value = reinterpret_cast<const webrtc::AbsoluteCaptureTime*>(self);
  return value->absolute_capture_timestamp;
}

WEBRTC_EXPORT void webrtc_AbsoluteCaptureTime_set_absolute_capture_timestamp(
    struct webrtc_AbsoluteCaptureTime* self,
    uint64_t absolute_capture_timestamp) {
  assert(self != nullptr);
  auto value = reinterpret_cast<webrtc::AbsoluteCaptureTime*>(self);
  value->absolute_capture_timestamp = absolute_capture_timestamp;
}

WEBRTC_EXPORT void
webrtc_AbsoluteCaptureTime_get_estimated_capture_clock_offset(
    const struct webrtc_AbsoluteCaptureTime* self,
    int* out_has,
    int64_t* out_value) {
  assert(self != nullptr);
  auto value = reinterpret_cast<const webrtc::AbsoluteCaptureTime*>(self);
  webrtc_c::OptionalGet(value->estimated_capture_clock_offset, out_has,
                        out_value);
}

WEBRTC_EXPORT void
webrtc_AbsoluteCaptureTime_set_estimated_capture_clock_offset(
    struct webrtc_AbsoluteCaptureTime* self,
    int has,
    const int64_t* value) {
  assert(self != nullptr);
  auto capture_time = reinterpret_cast<webrtc::AbsoluteCaptureTime*>(self);
  webrtc_c::OptionalSet(capture_time->estimated_capture_clock_offset, has,
                        value);
}

}  // extern "C"
