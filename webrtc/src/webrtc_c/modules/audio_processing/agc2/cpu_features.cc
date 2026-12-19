#include "cpu_features.h"

#include <cassert>
#include <memory>

// WebRTC
#include <modules/audio_processing/agc2/cpu_features.h>

#include "../../../common.h"

extern "C" {
WEBRTC_EXPORT void webrtc_AvailableCpuFeatures_delete(
    struct webrtc_AvailableCpuFeatures* self) {
  assert(self != nullptr);
  delete reinterpret_cast<webrtc::AvailableCpuFeatures*>(self);
}

WEBRTC_EXPORT int webrtc_AvailableCpuFeatures_get_sse2(
    const struct webrtc_AvailableCpuFeatures* self) {
  assert(self != nullptr);
  auto features = reinterpret_cast<const webrtc::AvailableCpuFeatures*>(self);
  return features->sse2 ? 1 : 0;
}

WEBRTC_EXPORT int webrtc_AvailableCpuFeatures_get_avx2(
    const struct webrtc_AvailableCpuFeatures* self) {
  assert(self != nullptr);
  auto features = reinterpret_cast<const webrtc::AvailableCpuFeatures*>(self);
  return features->avx2 ? 1 : 0;
}

WEBRTC_EXPORT int webrtc_AvailableCpuFeatures_get_neon(
    const struct webrtc_AvailableCpuFeatures* self) {
  assert(self != nullptr);
  auto features = reinterpret_cast<const webrtc::AvailableCpuFeatures*>(self);
  return features->neon ? 1 : 0;
}

WEBRTC_EXPORT struct webrtc_AvailableCpuFeatures*
webrtc_GetAvailableCpuFeatures() {
  auto features = std::make_unique<webrtc::AvailableCpuFeatures>(
      webrtc::GetAvailableCpuFeatures());
  return reinterpret_cast<struct webrtc_AvailableCpuFeatures*>(
      features.release());
}

WEBRTC_EXPORT struct webrtc_AvailableCpuFeatures*
webrtc_NoAvailableCpuFeatures() {
  auto features = std::make_unique<webrtc::AvailableCpuFeatures>(
      webrtc::NoAvailableCpuFeatures());
  return reinterpret_cast<struct webrtc_AvailableCpuFeatures*>(
      features.release());
}
}
